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
const VIEWPORT: [u32; 2] = [1440, 900];

// Coarse red-channel means track the shape of the disk without pinning
// individual stars, animated emission or the renderer's sampling grid.
type Disk = [[u32; 16]; 12];

fn distance(a: &Disk, b: &Disk) -> u32 {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(a, b)| a.abs_diff(*b))
        .sum::<u32>()
        / (16 * 12)
}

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
        } else if event["type"] == "Font" || path.ends_with(".webp") {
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

    fn reading(&mut self, selector: &str, unit: &str) -> Result<f64> {
        // Read text nodes, not numbers from classes, attributes or SVG paths.
        fn collect(node: &Value, text: &mut String) {
            if node["nodeType"] == 3 {
                text.push_str(node["nodeValue"].as_str().unwrap_or_default());
            } else if let Some(children) = node["children"].as_array() {
                for child in children {
                    collect(child, text);
                }
            }
        }
        let node = self.find(selector)?;
        ensure!(node != 0, "missing {selector}");
        let result = self.call("DOM.describeNode", json!({"nodeId": node, "depth": -1}))?;
        let mut text = String::new();
        collect(&result["node"], &mut text);
        let value = text.trim_start_matches(|c: char| !c.is_ascii_digit());
        let end = value
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(value.len());
        ensure!(
            value[end..].trim_start().starts_with(unit),
            "expected {unit} in {selector}: {text}"
        );
        value[..end]
            .parse()
            .with_context(|| format!("invalid {selector}: {text}"))
    }

    fn box_model(&mut self, selector: &str, scroll: bool) -> Result<[f64; 4]> {
        let node = self.find(selector)?;
        ensure!(node != 0, "missing {selector}");
        if scroll {
            self.call("DOM.scrollIntoViewIfNeeded", json!({"nodeId": node}))?;
        }
        let mut model = self
            .call("DOM.getBoxModel", json!({"nodeId": node}))
            .with_context(|| format!("cannot locate visible {selector}"))?;
        let quad: [f64; 8] = serde_json::from_value(model["model"]["content"].take())?;
        Ok([quad[0], quad[1], quad[4], quad[5]])
    }

    fn bounds(&mut self, selector: &str) -> Result<[f64; 4]> {
        self.box_model(selector, true)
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

    fn key(&mut self, code: &str, virtual_key: u8) -> Result<()> {
        let letter = code.strip_prefix("Key").map(str::to_ascii_lowercase);
        let key = letter.as_deref().unwrap_or(code);
        for event in ["rawKeyDown", "keyUp"] {
            self.call(
                "Input.dispatchKeyEvent",
                json!({"type": event, "key": key, "code": code,
                "windowsVirtualKeyCode": virtual_key, "nativeVirtualKeyCode": virtual_key}),
            )?;
        }
        Ok(())
    }

    fn tab_to(&mut self, selector: &str) -> Result<()> {
        let focused = format!("{selector}:focus");
        for _ in 0..48 {
            if self.find(&focused)? != 0 {
                return Ok(());
            }
            self.key("Tab", 9)?;
        }
        bail!("{selector} not keyboard reachable")
    }

    fn renderer(&mut self) -> Result<()> {
        self.until("renderer HUD matches the active canvas backend", |tab| {
            let hud = tab.markup("#engine")?.to_ascii_lowercase();
            for backend in ["webgpu", "webgl", "cpu"] {
                if hud.contains(backend) {
                    let selector = format!("canvas#sky[data-engine={backend}][width][height]");
                    return Ok(tab.find(&selector)? != 0);
                }
            }
            Ok(false)
        })
    }

    fn mode(&mut self, mode: &str) -> Result<()> {
        self.click(&format!("[data-action=mode][data-value={mode}]"))?;
        self.wait_for(&format!("body[data-mode={mode}]"))
    }

    fn expect_panel(&mut self, open: bool) -> Result<()> {
        self.wait_for(&format!("#panel-toggle[aria-expanded='{open}']"))?;
        if open {
            self.wait_for("body.panel-open")?;
            self.bounds("#panel")?;
        } else {
            self.wait_for("body:not(.panel-open)")?;
            self.until("collapsed controls leave no empty sidebar", |tab| {
                let [left, _, right, _] = tab.box_model("#sky", false)?;
                Ok(right - left >= f64::from(VIEWPORT[0]) * 0.95)
            })?;
        }
        Ok(())
    }

    fn panel(&mut self, open: bool) -> Result<()> {
        if self.find(&format!("#panel-toggle[aria-expanded='{open}']"))? == 0 {
            self.click("#panel-toggle")?;
        }
        self.expect_panel(open)
    }

    fn capture(&mut self, params: Value) -> Result<(Vec<u8>, png::OutputInfo, Vec<u8>)> {
        let shot = self.call("Page.captureScreenshot", params)?;
        let bytes = STANDARD.decode(shot["data"].as_str().context("missing screenshot")?)?;
        let mut reader = png::Decoder::new(bytes.as_slice()).read_info()?;
        let mut pixels = vec![0; reader.output_buffer_size()];
        let frame = reader.next_frame(&mut pixels)?;
        ensure!(
            matches!(frame.color_type, png::ColorType::Rgb | png::ColorType::Rgba),
            "unexpected screenshot format"
        );
        Ok((bytes, frame, pixels))
    }

    fn screenshot(
        &mut self,
        label: &str,
        save: bool,
        accept: impl Fn(&Disk, bool) -> bool,
    ) -> Result<Disk> {
        self.renderer()?;
        let [x, y, right, bottom] = self.bounds("canvas#sky")?;
        ensure!(
            right - x > 400.0 && bottom - y > 300.0,
            "sky viewport too small"
        );
        // Only compare the interior of the sky, never HUD, dialog or panel text.
        let cell_w = ((right - x) * 0.68 / 16.0) as usize;
        let cell_h = ((bottom - y) * 0.60 / 12.0) as usize;
        let (width, height) = (16 * cell_w, 12 * cell_h);
        let mut left = ((x + right - width as f64) / 2.0) as usize;
        let mut top = ((y + bottom - height as f64) / 2.0) as usize;
        let mut params = json!({"format": "png", "fromSurface": true});
        if !save {
            params["clip"] =
                json!({"x": left, "y": top, "width": width, "height": height, "scale": 1});
            (left, top) = (0, 0);
        }
        let mut disk = [[0; 16]; 12];
        // A scene can change in the panel before the first GPU frame or CPU
        // preview arrives. Wait for pixels, not a fixed delay or frame count.
        self.until(label, |tab| {
            let (bytes, frame, pixels) = tab.capture(params.clone())?;
            ensure!(
                left + width <= frame.width as usize && top + height <= frame.height as usize,
                "unexpected screenshot bounds"
            );
            let stride = frame.color_type.samples();
            let (mut dark, mut lit) = (0usize, 0usize);
            disk = [[0; 16]; 12];
            for row in 0..height {
                let start = ((top + row) * frame.width as usize + left) * stride;
                let band = &mut disk[row / cell_h];
                for col in 0..width {
                    let i = start + col * stride;
                    let [r, g, b] = [pixels[i], pixels[i + 1], pixels[i + 2]];
                    dark += usize::from(r.max(g).max(b) < 45);
                    lit += usize::from(r > 110 && g > 45 && r >= b);
                    band[col / cell_w] += u32::from(r);
                }
            }
            let total = width * height;
            let illuminated = dark > total / 20 && lit > total / 500;
            for mean in disk.iter_mut().flatten() {
                *mean /= (cell_w * cell_h) as u32;
            }
            if !accept(&disk, illuminated) {
                return Ok(false);
            }
            if save {
                fs::write(SHOT, &bytes)?;
            }
            Ok(true)
        })?;
        Ok(disk)
    }

    fn scene(&mut self, value: &str, metric: &str) -> Result<()> {
        self.click("[data-action=views]")?;
        self.wait_for("#views-dialog[open]")?;
        self.click(&format!(
            "#views-dialog [data-action=scene][data-value={value}]"
        ))?;
        self.wait_for("#views-dialog:not([open])")?;
        self.panel(true)?;
        self.wait_for(
            "body[data-mode=flight] #panel select[data-key=quality] option[value='2']:checked",
        )?;
        let reading = self.markup("#panel #hz-metric")?;
        ensure!(
            reading.contains(metric),
            "{value}: expected {metric}, got {reading}"
        );
        // Compare all three rendered scenes at the same aspect ratio.
        self.panel(false)
    }

    fn lab_keyboard(&mut self) -> Result<()> {
        self.wait_for("#overlay .crosshair")?;
        self.tab_to("#panel")?;
        let path = self.markup("#hz-path")?;
        self.key("ArrowDown", 40)?;
        self.wait_for(
            "body.paused[data-mode=lab] #panel:focus #hz-trace:not([hidden]) #dial-sample",
        )?;
        self.tab_to("#dial-sample")?;
        self.key("Home", 36)?;
        self.until("Home selects the first ray sample", |tab| {
            Ok(tab.reading("#hz-sample", "/")? == 1.0)
        })?;

        // Leave the native range before using panel shortcuts.
        self.tab_to("#hz-trace button:enabled")?;
        self.key("Escape", 27)?;
        self.expect_panel(false)?;
        self.wait_for("#panel-toggle:focus")?;
        self.key("KeyC", 67)?;
        self.expect_panel(true)?;

        self.tab_to("#panel select[data-key=quality]")?;
        self.key("Home", 36)?;
        self.wait_for("#panel select[data-key=quality]:focus option[value='0']:checked")?;
        self.wait_for("body.paused[data-mode=lab] #hz-trace:not([hidden]) #dial-sample")?;
        self.wait_for("#overlay .crosshair")?;
        ensure!(
            self.markup("#hz-path")? == path,
            "Lab navigation changed the photon"
        );
        ensure!(
            self.reading("#hz-sample", "/")? == 1.0,
            "quality reset the ray sample"
        );

        self.key("End", 35)?;
        self.wait_for("#panel select[data-key=quality]:focus option[value='2']:checked")?;
        // The value attribute is only the range's default. Exercise its live value.
        self.tab_to("#dial-sample")?;
        self.key("ArrowRight", 39)?;
        self.until("rebuilt slider advances from sample 1 to 2", |tab| {
            Ok(tab.reading("#hz-sample", "/")? == 2.0)
        })
    }

    fn focus_view(&mut self) -> Result<()> {
        let normal = self.bounds("#sky")?;
        self.click("#stage [data-action=focus]")?;
        self.wait_for("body.focus-view")?;
        self.until("immersive sky expands", |tab| {
            let [x, y, right, bottom] = tab.bounds("#sky")?;
            Ok(right - x >= normal[2] - normal[0] - 1.0 && bottom - y > normal[3] - normal[1])
        })?;
        self.key("Escape", 27)?;
        self.wait_for("body:not(.focus-view)")?;
        self.expect_panel(false)?;
        self.until("Escape restores the sky viewport", |tab| {
            Ok(tab
                .bounds("#sky")?
                .iter()
                .zip(normal)
                .all(|(a, b)| (a - b).abs() < 1.0))
        })
    }

    fn volume(&mut self) -> Result<()> {
        if self.find("body.paused")? == 0 {
            self.click("#play")?;
            self.wait_for("body.paused")?;
        }
        self.panel(true)?;
        self.wait_for("#panel select[data-key=disk] option[value='3']:checked")?;
        self.bounds("#panel input[data-key=thickness]")?;
        let volume = self.screenshot("plasma visible with controls open", false, |_, lit| lit)?;
        let brightness = |disk: &Disk| disk.iter().flatten().sum::<u32>();
        let baseline = brightness(&volume);
        self.click("#panel input[data-key=opacity]")?;
        self.key("Home", 36)?;
        self.screenshot("zero opacity removes plasma emission", false, |disk, _| {
            brightness(disk) * 2 < baseline
        })?;
        self.key("End", 35)?;
        self.screenshot("raising opacity restores plasma", false, |disk, lit| {
            lit && brightness(disk) * 2 >= baseline
        })?;
        self.panel(false)
    }

    fn free_flight(&mut self) -> Result<()> {
        self.click("#stage [data-key=free][data-value='1']")?;
        self.wait_for("body.free-flight.paused")?;
        self.tab_to("#sky")?;
        let clock = self.markup("#clock")?;
        // A held key must drive real camera updates even with time stopped.
        for (key, instrument) in [("w", "#readout"), ("q", "#attitude")] {
            let before = self.markup(instrument)?;
            let code = format!("Key{}", key.to_ascii_uppercase());
            self.call(
                "Input.dispatchKeyEvent",
                json!({"type":"rawKeyDown", "key":key, "code":code}),
            )?;
            self.until(&format!("free flight {key} changes {instrument}"), |tab| {
                Ok(tab.markup(instrument)? != before)
            })?;
            self.call(
                "Input.dispatchKeyEvent",
                json!({"type":"keyUp", "key":key, "code":code}),
            )?;
        }
        ensure!(
            self.markup("#clock")? == clock,
            "navigation advanced paused time"
        );
        self.click("#stage [data-key=free][data-value='0']")?;
        self.wait_for("body:not(.free-flight)")?;
        self.click("#reset")
    }

    fn drag_then_tap(&mut self, arrival: f64) -> Result<()> {
        // Chrome can suppress the first click after a fast touch drag if the
        // browser, rather than the map, owns the gesture.
        self.call(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":true}),
        )?;
        let [x, y, right, bottom] = self.bounds("#sky")?;
        let [l, t, r, b] = self.bounds("#echo-jump-a")?;
        let before = self.markup("#echo-track-a")?;
        let mid = (x + right) / 2.;
        let row = (y + bottom) / 2.;
        for (kind, x, y) in [
            ("touchStart", mid, row),
            ("touchMove", mid + 40., row + 10.),
            ("touchMove", mid + 90., row + 20.),
            ("touchEnd", 0., 0.),
            ("touchStart", (l + r) / 2., (t + b) / 2.),
            ("touchEnd", 0., 0.),
        ] {
            let points = if kind == "touchEnd" {
                json!([])
            } else {
                json!([{"x":x,"y":y,"id":1}])
            };
            self.call(
                "Input.dispatchTouchEvent",
                json!({"type":kind, "touchPoints":points}),
            )?;
        }
        self.until(
            "touch drag rotates the map and the next tap seeks to A",
            |tab| {
                Ok(tab.markup("#echo-track-a")? != before
                    && (tab.reading("#proper", "s")? - arrival).abs() < 0.01)
            },
        )?;
        self.call(
            "Emulation.setTouchEmulationEnabled",
            json!({"enabled":false}),
        )?;
        Ok(())
    }

    fn echoes(&mut self) -> Result<()> {
        self.mode("echoes")?;
        self.expect_panel(false)?;
        self.wait_for("body.paused #echo-delay:not(:empty)")?;
        self.until("initial 33.72 s detector delay is visible", |tab| {
            if (tab.reading("#echo-delay", "s")? - 33.72).abs() > 0.005 {
                return Ok(false);
            }
            // Check the painted readout without scrolling it into view.
            let [x, y, right, bottom] = tab.box_model("#echo-delay", false)?;
            ensure!(
                x >= 0.0
                    && y >= 0.0
                    && right <= f64::from(VIEWPORT[0])
                    && bottom <= f64::from(VIEWPORT[1])
                    && right > x
                    && bottom > y,
                "echo delay is clipped or empty"
            );
            let (_, frame, pixels) = tab.capture(json!({"format":"png", "fromSurface":true,
                 "clip":{"x":x, "y":y, "width":right-x, "height":bottom-y, "scale":1}}))?;
            Ok(pixels
                .chunks_exact(frame.color_type.samples())
                .filter(|p| p[0] > 130)
                .count()
                > 10)
        })?;
        self.until("paused at emission", |tab| {
            Ok(tab.reading("#clock", "t_g")? == 0.0)
        })?;
        self.click("#echo-stage [data-action=emit]")?;
        self.wait_for("body:not(.paused)")?;
        self.until("flash starts in flight", |tab| {
            Ok(tab.reading("#clock", "t_g")? > 0.0)
        })?;
        self.click("#timeline")?;
        self.wait_for("body.paused")?;
        self.until("two paths separate in flight", |tab| {
            let [ax, ay, _, _] = tab.box_model("#echo-a", false)?;
            let [bx, by, _, _] = tab.box_model("#echo-b", false)?;
            Ok((ax - bx).hypot(ay - by) > 20.0)
        })?;
        let mid = self.reading("#proper", "s")?;
        self.click("#echo-stage [data-key=time][aria-label*='Arrival A' i]")?;
        self.until("first arrival advances detector time", |tab| {
            Ok(tab.reading("#proper", "s")? > mid)
        })?;
        let a = self.reading("#proper", "s")?;
        let map = self.screenshot("echo map", false, |_, _| true)?;
        self.click("#echo-stage [data-key=echo_view][data-value='1']")?;
        self.screenshot("observer sky replaces the path map", false, |sky, _| {
            distance(sky, &map) > 0
        })?;
        self.click("#echo-stage [data-key=time][aria-label*='Arrival B' i]")?;
        // Both detector readings are rounded independently to hundredths.
        self.until("arrival separation matches proper delay", |tab| {
            Ok((tab.reading("#proper", "s")? - a - 33.72).abs() < 0.015)
        })?;
        self.click("#echo-stage [data-key=echo_view][data-value='0']")?;
        self.wait_for("#echo-map")?;
        self.drag_then_tap(a)?;
        self.panel(true)?;
        self.click("#panel input[data-key=separation]")?;
        self.key("Home", 36)?;
        self.until(
            "less aligned source increases delay and resets emission",
            |tab| {
                Ok(tab.reading("#echo-delay", "s")? > 33.72
                    && tab.reading("#clock", "t_g")? == 0.0
                    && tab.find("body.paused")? != 0)
            },
        )
    }

    fn interferometer(&mut self) -> Result<()> {
        self.mode("observatory")?;
        self.expect_panel(true)?;
        self.wait_for("#radio-ready .radio-maps")?;
        self.click("#panel [data-key=radio_target][data-value=m87]")?;
        self.wait_for("#radio-ready .radio-eht")?;
        ensure!(
            self.markup(".radio-stats")?.contains("M87*"),
            "M87 observation not selected"
        );
        self.click("#panel [data-key=radio_target][data-value=sgra]")?;
        self.until("Sgr A* replaces M87 comparison", |tab| {
            Ok(tab.find("#radio-ready .radio-maps")? != 0
                && tab.find(".radio-eht")? == 0
                && tab.markup(".radio-stats")?.contains("Sgr A*"))
        })?;
        self.click("#radio-stage .radio-primary")?;
        self.wait_for("body[data-mode=oracle] #oracle-run:enabled")?;
        self.click("#oracle-run")?;
        self.wait_for("#oracle-result table")?;
        for (i, low, high) in [(1, 3.5, 4.5), (2, 0.24, 0.66), (3, 49., 65.)] {
            let selector = format!("#oracle-result tbody tr:nth-child({i}) td");
            let value = self.reading(&selector, "")?;
            ensure!(
                (low..=high).contains(&value),
                "unexpected posterior for row {i}: {value}"
            );
        }
        self.click("#radio-stage [data-value=sky]")?;
        self.wait_for("body[data-mode=sky] #panel #hz-metric")?;
        self.renderer()
    }

    fn benchmark(&mut self) -> Result<()> {
        self.mode("benchmark")?;
        self.expect_panel(true)?;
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
            json!({"width": VIEWPORT[0], "height": VIEWPORT[1],
            "deviceScaleFactor": 1, "mobile": false}),
        )?;
        let nav = self.call("Page.navigate", json!({"url": base}))?;
        ensure!(nav.get("errorText").is_none(), "navigation failed: {nav}");
        self.until("HTTP 200 HTML, CSS, JS and application/wasm", |tab| {
            let doc = tab.call("DOM.getDocument", json!({"depth": 0}))?;
            tab.document = doc["root"]["nodeId"].as_u64().context("no document")?;
            Ok(tab.html && tab.style && tab.script && tab.wasm.is_some())
        })?;
        self.wait_for("body[data-mode=flight]")?;
        self.expect_panel(false)?;
        self.renderer()?;
        if self.find("body.paused")? != 0 {
            self.click("[data-action=play]")?;
            self.wait_for("body:not(.paused)")?;
        }
        let clock = self.markup("#clock")?;
        self.until("simulation clock advancing", |tab| {
            Ok(tab.markup("#clock")? != clock)
        })?;
        let initial = self.screenshot("illuminated disk and shadow", true, |_, lit| lit)?;
        self.click("[data-action=play]")?;
        self.wait_for("body.paused")?;
        self.click("[data-action=play]")?;
        self.wait_for("body:not(.paused)")?;
        self.mode("flight")?;
        self.panel(true)?;
        self.tab_to("#panel select[data-key=quality]")?;
        self.key("End", 35)?;
        self.wait_for("#panel select[data-key=quality]:focus option[value='2']:checked")?;
        self.scene("kerr", "Kerr")?;
        let kerr = self.screenshot("Kerr changes the rendered disk", false, |disk, lit| {
            lit && distance(disk, &initial) > 5
        })?;
        self.click("#sky")?;
        self.wait_for("body.paused[data-mode=lab]")?;
        self.expect_panel(true)?;
        // For a*=0.96, the outer horizon is 1 + sqrt(1 - a*²) = 1.28 r_g.
        let horizon = self.markup("#panel #hz-horizon")?;
        ensure!(
            horizon.contains("1.280"),
            "wrong Kerr horizon in Lab: {horizon}"
        );
        self.lab_keyboard()?;
        self.scene("classic", "Schwarzschild")?;
        self.screenshot("classic restores the initial disk", false, |disk, lit| {
            lit && distance(disk, &initial) < distance(disk, &kerr)
        })?;
        self.focus_view()?;
        self.volume()?;
        self.free_flight()?;
        self.mode("cinema")?;
        self.expect_panel(false)?;
        self.interferometer()?;
        self.echoes()?;
        self.mode("experiments")?;
        self.expect_panel(true)?;
        self.wait_for("select[data-key=experiment] option[value='1']:checked")?;
        self.wait_for("#panel #hz-status")?;
        // Tab through actual focus order, then use native select navigation.
        self.tab_to("select[data-key=experiment]")?;
        self.key("End", 35)?;
        self.wait_for("select[data-key=experiment]:focus option[value='15']:checked")?;
        self.wait_for("#panel #hz-source")?;
        self.click("[data-action=share]")?;
        self.until("share confirmation or manual link", |tab| {
            Ok(tab.find("#share-dialog[open] #share-link[readonly]")? != 0
                || tab.markup("#notice")?.contains("Scene link copied"))
        })?;
        if self.find("#share-dialog[open]")? != 0 {
            self.click("#share-dialog [data-action=close]")?;
            self.wait_for("#share-dialog:not([open])")?;
        }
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
        if let Some(headers) = probe["resource"]["headers"].as_object() {
            for (name, value) in headers {
                if name.eq_ignore_ascii_case("cache-control") {
                    ensure!(
                        !value.as_str().unwrap_or_default().contains("immutable"),
                        "{missing} must not cache a missing release asset as immutable"
                    );
                }
            }
        }
        Ok(())
    }
}
