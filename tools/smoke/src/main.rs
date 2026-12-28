//! Black-box regression run against a served build in a disposable Chromium tab.
//! No script evaluation: read through DOM/Network and interact through Input only.
use anyhow::{bail, ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::{
    env, fs,
    net::{SocketAddr, TcpStream},
    thread,
    time::{Duration, Instant},
};
use tungstenite::{http::Uri, Message, WebSocket};

const TIMEOUT: Duration = Duration::from_secs(45);
const SHOT: &str = "horizon-smoke.png";

fn main() -> Result<()> {
    let [base, endpoint]: [String; 2] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| anyhow::anyhow!("usage: horizon-smoke BASE_URL http://127.0.0.1:9222"))?;
    let url: Uri = base.parse()?;
    ensure!(
        matches!(url.scheme_str(), Some("http" | "https")) && url.host().is_some(),
        "expected HTTP(S) base URL"
    );
    let addr: SocketAddr = endpoint
        .trim_end_matches('/')
        .strip_prefix("http://")
        .context("expected a local HTTP debugging endpoint")?
        .parse()?;
    ensure!(
        addr.ip().is_loopback(),
        "debugging endpoint must be loopback"
    );

    // Never attach to a pre-existing user tab or follow discovery redirects.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .proxy(None)
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(5)))
        .build()
        .into();
    let response = agent
        .put(format!("http://{addr}/json/new?about:blank"))
        .send_empty()
        .context("create tab on local Chromium endpoint")?
        .body_mut()
        .read_to_string()?;
    let target: Value = serde_json::from_str(&response)?;
    let id = target["id"]
        .as_str()
        .context("missing Chromium target ID")?;
    ensure!(
        !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-'),
        "invalid target ID"
    );
    let result = Tab::connect(addr, id).and_then(|mut tab| tab.exercise(&base));
    let close = agent.get(format!("http://{addr}/json/close/{id}")).call();
    result?;
    close.context("close smoke tab")?;
    println!("PASS {base} — screenshot: {SHOT}");
    Ok(())
}

struct Tab {
    socket: WebSocket<TcpStream>,
    sequence: u64,
    document: u64,
    html: bool,
    style: bool,
    script: bool,
    wasm: Option<String>,
}

impl Tab {
    fn connect(addr: SocketAddr, id: &str) -> Result<Self> {
        let stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))?;
        stream.set_read_timeout(Some(TIMEOUT))?;
        stream.set_write_timeout(Some(TIMEOUT))?;
        stream.set_nodelay(true)?;
        let (socket, _) = tungstenite::client(format!("ws://{addr}/devtools/page/{id}"), stream)?;
        Ok(Self {
            socket,
            sequence: 0,
            document: 0,
            html: false,
            style: false,
            script: false,
            wasm: None,
        })
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.sequence += 1;
        let request = json!({"id": self.sequence, "method": method, "params": params});
        self.socket.send(Message::text(request.to_string()))?;
        let start = Instant::now();
        loop {
            ensure!(start.elapsed() < TIMEOUT, "timeout: {method}");
            let message = self
                .socket
                .read()
                .with_context(|| format!("waiting for {method}"))?;
            let Message::Text(text) = message else {
                continue;
            };
            let mut reply: Value = serde_json::from_str(&text)?;
            if reply["id"] == self.sequence {
                if let Some(error) = reply.get("error") {
                    bail!("{method}: {error}");
                }
                return Ok(reply["result"].take());
            }
            match reply["method"].as_str() {
                Some("Runtime.exceptionThrown" | "Inspector.targetCrashed") => bail!("{reply}"),
                Some("Network.responseReceived") => self.response(&reply["params"])?,
                _ => {}
            }
        }
    }

    fn response(&mut self, event: &Value) -> Result<()> {
        let response = &event["response"];
        let url = response["url"].as_str().context("response without URL")?;
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Ok(());
        }
        let mime = response["mimeType"].as_str().unwrap_or_default();
        let status = response["status"].as_f64();
        let path = url.split(['?', '#']).next().unwrap_or_default();
        if path.ends_with(".wasm") {
            ensure!(
                status == Some(200.0) && mime == "application/wasm",
                "bad WASM response: {url} {status:?} {mime}"
            );
            self.wasm = Some(url.to_owned());
        } else if event["type"] == "Document" {
            ensure!(
                status == Some(200.0) && mime == "text/html",
                "bad document response: {url} {status:?} {mime}"
            );
            self.html = true;
        } else if path.ends_with(".js") || path.ends_with(".mjs") {
            ensure!(
                status == Some(200.0) && mime.ends_with("javascript"),
                "bad module response: {url} {status:?} {mime}"
            );
            self.script = true;
        } else if path.ends_with(".css") {
            ensure!(
                status == Some(200.0) && mime == "text/css",
                "bad stylesheet response: {url} {status:?} {mime}"
            );
            self.style = true;
        } else if event["type"] == "Font" {
            ensure!(
                status == Some(200.0) && mime != "text/html",
                "bad static response: {url} {status:?} {mime}"
            );
        }
        Ok(())
    }

    fn until(
        &mut self,
        label: &str,
        mut ready: impl FnMut(&mut Self) -> Result<bool>,
    ) -> Result<()> {
        let start = Instant::now();
        while !ready(self).with_context(|| label.to_owned())? {
            ensure!(start.elapsed() < TIMEOUT, "timeout: {label}");
            thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    }

    fn find(&mut self, selector: &str) -> Result<u64> {
        self.call(
            "DOM.querySelector",
            json!({"nodeId": self.document, "selector": selector}),
        )?["nodeId"]
            .as_u64()
            .context("missing selector result")
    }

    fn wait_for(&mut self, selector: &str) -> Result<()> {
        self.until(selector, |tab| Ok(tab.find(selector)? != 0))
    }

    fn markup(&mut self, selector: &str) -> Result<String> {
        let node = self.find(selector)?;
        ensure!(node != 0, "missing {selector}");
        let mut html = self.call("DOM.getOuterHTML", json!({"nodeId": node}))?;
        match html["outerHTML"].take() {
            Value::String(s) => Ok(s),
            _ => bail!("no markup for {selector}"),
        }
    }

    fn bounds(&mut self, selector: &str) -> Result<[f64; 4]> {
        let node = self.find(selector)?;
        ensure!(node != 0, "missing {selector}");
        self.call("DOM.scrollIntoViewIfNeeded", json!({"nodeId": node}))?;
        let mut model = self
            .call("DOM.getBoxModel", json!({"nodeId": node}))
            .with_context(|| format!("cannot locate visible {selector}"))?;
        let quad: [f64; 8] = serde_json::from_value(model["model"]["content"].take())?;
        Ok([quad[0], quad[1], quad[4], quad[5]])
    }

    fn click(&mut self, selector: &str) -> Result<()> {
        let [left, top, right, bottom] = self.bounds(selector)?;
        for (event, buttons) in [("mousePressed", 1), ("mouseReleased", 0)] {
            self.call(
                "Input.dispatchMouseEvent",
                json!({"type": event,
                "x": (left + right) / 2.0, "y": (top + bottom) / 2.0,
                "button": "left", "buttons": buttons, "clickCount": 1}),
            )?;
        }
        Ok(())
    }

    fn key(&mut self, key: &str, code: u8) -> Result<()> {
        for event in ["rawKeyDown", "keyUp"] {
            self.call(
                "Input.dispatchKeyEvent",
                json!({"type": event, "key": key,
                "code": key, "windowsVirtualKeyCode": code, "nativeVirtualKeyCode": code}),
            )?;
        }
        Ok(())
    }

    fn mode(&mut self, mode: &str) -> Result<()> {
        self.click(&format!("[data-action=mode][data-value={mode}]"))?;
        self.wait_for(&format!("body[data-mode={mode}]"))
    }

    fn screenshot(&mut self) -> Result<()> {
        let [x, y, right, bottom] = self.bounds("canvas#sky")?;
        ensure!(
            right - x > 400.0 && bottom - y > 300.0,
            "sky viewport too small"
        );
        let shot = self.call(
            "Page.captureScreenshot",
            json!({"format": "png", "fromSurface": true}),
        )?;
        let bytes = STANDARD.decode(shot["data"].as_str().context("missing screenshot")?)?;
        fs::write(SHOT, &bytes)?;
        let mut reader = png::Decoder::new(bytes.as_slice()).read_info()?;
        let mut pixels = vec![0; reader.output_buffer_size()];
        let frame = reader.next_frame(&mut pixels)?;
        ensure!(
            matches!(frame.color_type, png::ColorType::Rgb | png::ColorType::Rgba),
            "unexpected screenshot format"
        );
        let stride = frame.color_type.samples();
        // Ignore all instrument chrome. The initial scene must contain both shadow
        // and substantial illuminated disk, not just a bright status label on black.
        let dx = (right - x) * 0.16;
        let dy = (bottom - y) * 0.20;
        let (mut dark, mut lit, mut total) = (0usize, 0usize, 0usize);
        for row in (y + dy) as usize..((bottom - dy) as usize).min(frame.height as usize) {
            for col in (x + dx) as usize..((right - dx) as usize).min(frame.width as usize) {
                let i = (row * frame.width as usize + col) * stride;
                let [r, g, b] = [pixels[i], pixels[i + 1], pixels[i + 2]];
                dark += usize::from(r.max(g).max(b) < 45);
                lit += usize::from(r > 110 && g > 45 && r >= b);
                total += 1;
            }
        }
        ensure!(total > 0 && dark > total / 20 && lit > total / 500,
            "sky blank or uninitialized: {dark} dark and {lit} illuminated pixels of {total}; see {SHOT}");
        Ok(())
    }

    fn benchmark(&mut self) -> Result<()> {
        self.mode("benchmark")?;
        self.click("#panel [data-action=benchmark]")?;
        self.wait_for("#benchmark-live")?;
        self.wait_for("#panel [data-action=benchmark]:enabled")?;
        let report = self.markup("#panel")?;
        ensure!(report.contains("Last run"), "benchmark produced no result");
        let metric = |label: &str| -> Result<f64> {
            let value = report
                .split_once(label)
                .and_then(|(_, rest)| rest.split_once("<output>"))
                .and_then(|(_, text)| text.split_whitespace().next())
                .with_context(|| format!("missing benchmark metric {label}"))?
                .parse::<f64>()?;
            ensure!(
                value.is_finite() && value >= 0.0,
                "invalid {label}: {value}"
            );
            Ok(value)
        };
        let fps = metric("Mean rate")?;
        let p50 = metric("Frame p50")?;
        let p95 = metric("Frame p95")?;
        let p99 = metric("Frame p99")?;
        let cpu = metric("CPU p99")?;
        ensure!(
            fps > 0.0 && p50 > 0.0 && p50 <= p95 && p95 <= p99,
            "inconsistent benchmark: {report}"
        );
        println!("Benchmark: {fps} FPS; frame p50/p95/p99 {p50}/{p95}/{p99} ms; CPU p99 {cpu} ms");
        Ok(())
    }

    fn exercise(&mut self, base: &str) -> Result<()> {
        self.call("Network.enable", json!({}))?;
        self.call("Network.setCacheDisabled", json!({"cacheDisabled": true}))?;
        self.call("Runtime.enable", json!({}))?;
        self.call(
            "Emulation.setDeviceMetricsOverride",
            json!({"width": 1440, "height": 900,
            "deviceScaleFactor": 1, "mobile": false}),
        )?;
        let nav = self.call("Page.navigate", json!({"url": base}))?;
        ensure!(nav.get("errorText").is_none(), "navigation failed: {nav}");
        self.until("HTTP 200 HTML, CSS, JS and application/wasm", |tab| {
            let doc = tab.call("DOM.getDocument", json!({"depth": 0}))?;
            tab.document = doc["root"]["nodeId"].as_u64().context("no document")?;
            Ok(tab.html && tab.style && tab.script && tab.wasm.is_some())
        })?;
        self.wait_for("body[data-mode=flight] #panel [data-key]")?;
        self.wait_for("canvas#sky[data-engine][width][height]")?;
        self.until("active renderer", |tab| {
            let engine = tab.markup("#engine")?.to_ascii_lowercase();
            Ok(["webgpu", "webgl", "cpu"]
                .iter()
                .any(|name| engine.contains(name)))
        })?;
        let clock = self.markup("#clock")?;
        self.until("simulation clock advancing", |tab| {
            Ok(tab.markup("#clock")? != clock)
        })?;
        self.screenshot()?;
        self.click("[data-action=play]")?;
        self.wait_for("body.paused")?;
        self.click("[data-action=play]")?;
        self.wait_for("body:not(.paused)")?;
        self.click("#sky")?;
        self.wait_for("body.paused[data-mode=lab]")?;
        self.mode("cinema")?;
        self.mode("observatory")?;
        self.mode("experiments")?;
        self.wait_for("select[data-key=experiment] option[value='1']:checked")?;
        self.wait_for("#panel #hz-status")?;
        // Tab through actual focus order, then use native select navigation.
        for _ in 0..32 {
            self.key("Tab", 9)?;
            if self.find("select[data-key=experiment]:focus")? != 0 {
                break;
            }
        }
        ensure!(
            self.find("select[data-key=experiment]:focus")? != 0,
            "experiment selector not keyboard reachable"
        );
        self.key("End", 35)?;
        self.wait_for("select[data-key=experiment] option[value='15']:checked")?;
        self.wait_for("#panel #hz-source")?;
        self.click("[data-action=share]")?;
        self.until("share confirmation", |tab| {
            let notice = tab.markup("#notice")?;
            ensure!(
                !notice.contains("Clipboard blocked") && !notice.contains("Clipboard unavailable"),
                "{notice}"
            );
            Ok(notice.contains("Scene link copied"))
        })?;
        self.benchmark()?;
        self.mode("flight")?;

        // Stop classifying app traffic before the intentional missing-asset request.
        self.call("Network.disable", json!({}))?;
        let wasm = self.wasm.as_deref().context("missing WASM URL")?;
        let directory = wasm
            .split(['?', '#'])
            .next()
            .and_then(|path| path.rsplit_once('/'))
            .context("invalid WASM URL")?
            .0;
        let missing = format!("{directory}/__horizon_smoke_missing__.wasm");
        let probe = self.call(
            "Network.loadNetworkResource",
            json!({"frameId": nav["frameId"],
            "url": missing, "options": {"disableCache": true, "includeCredentials": false}}),
        )?;
        ensure!(
            probe["resource"]["httpStatusCode"].as_f64() == Some(404.0),
            "{missing} must return HTTP 404 (no SPA fallback): {probe}"
        );
        Ok(())
    }
}
