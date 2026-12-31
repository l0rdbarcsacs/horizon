use crate::{notice, state::State};
use exr::{
    compression::Compression,
    meta::{
        attribute::{ChannelDescription, LineOrder, SampleType},
        header::Header,
        magic_number, BlockDescription, MetaData,
    },
};
use horizon_optics::{light, transfer, Params, Vec2, Vec3};
use horizon_physics::{flash, horizon, isco, lapse, photon_radius, tg};
use js_sys::{Array, Function, Promise, Reflect, Uint8Array};
use serde::Serialize;
use std::{
    cell::Cell,
    fmt::Write as _,
    io::{self, Write as _},
};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    Blob, BlobPropertyBag, Document, Element, HtmlAnchorElement, HtmlCanvasElement,
    HtmlDialogElement, HtmlElement, HtmlInputElement, HtmlSelectElement, Url, Window,
};

const NO_WINDOW: &str = "Browser window unavailable.";
const NO_MEMORY: &str = "Not enough memory to export. Choose a smaller image or use the CLI.";
const PNG_ERROR: &str = "Could not encode the PNG image.";
const EXR_ERROR: &str = "Could not encode the OpenEXR image.";
const SHARE_ERROR: &str = "Could not show the scene link. Allow clipboard access and try again.";
const PROGRESS_ERROR: &str = "Render controls unavailable. Reload the page and try again.";
const MAX_PIXELS: u32 = 4096 * 2160;

#[derive(Clone, Copy, PartialEq, Eq)]
enum RenderState {
    Idle,
    Running,
    Cancelling,
}

thread_local! {
    static RENDER: Cell<RenderState> = const { Cell::new(RenderState::Idle) };
}

pub(crate) fn cancel_render() {
    // The active task keeps the slot until its encoder and partial Blob parts
    // have dropped. A quick restart cannot clear another task's cancellation.
    if RENDER.get() == RenderState::Running {
        RENDER.set(RenderState::Cancelling);
    }
}

fn check_cancellation() -> Result<(), &'static str> {
    if RENDER.get() == RenderState::Cancelling {
        return Err("Image render cancelled.");
    }
    Ok(())
}

fn element<T: JsCast>(doc: &Document, id: &str) -> Option<T> {
    doc.get_element_by_id(id)?.dyn_into().ok()
}

fn focus_button(doc: &Document, selector: &str) {
    if let Ok(Some(button)) = doc.query_selector(selector) {
        let _ = button.unchecked_ref::<HtmlElement>().focus();
    }
}

struct RenderProgress {
    panel: HtmlElement,
    meter: Element,
    label: Element,
    summary: String,
}

impl RenderProgress {
    fn start(doc: &Document, summary: String) -> Result<Self, &'static str> {
        let progress = Self {
            panel: element(doc, "render-progress").ok_or(PROGRESS_ERROR)?,
            meter: doc
                .get_element_by_id("render-meter")
                .ok_or(PROGRESS_ERROR)?,
            label: doc
                .get_element_by_id("render-label")
                .ok_or(PROGRESS_ERROR)?,
            summary,
        };
        progress.update(0)?;
        RENDER.set(RenderState::Running);
        progress.panel.set_hidden(false);
        Ok(progress)
    }

    fn update(&self, percent: usize) -> Result<(), &'static str> {
        let value = percent.to_string();
        self.meter
            .set_attribute("value", &value)
            .map_err(|_| PROGRESS_ERROR)?;
        self.label
            .set_text_content(Some(&format!("{} · {value}%", self.summary)));
        Ok(())
    }
}

impl Drop for RenderProgress {
    fn drop(&mut self) {
        let restore_focus = self.panel.matches(":focus-within").unwrap_or(false);
        self.panel.set_hidden(true);
        RENDER.set(RenderState::Idle);
        if restore_focus {
            if let Some(doc) = self.panel.owner_document() {
                focus_button(&doc, "[data-action=export]");
            }
        }
    }
}

pub fn perform(action: &str, s: &State, canvas: &HtmlCanvasElement) -> Result<String, String> {
    let w = canvas.width();
    let h = canvas.height();
    match action {
        "share" => share(s),
        "csv" => {
            let (name, csv) = if s.mode == "echoes" {
                ("horizon-echoes.csv", echo_trajectories(s)?)
            } else {
                ("horizon-ray.csv", trajectory(s)?)
            };
            download(name, "text/csv;charset=utf-8", csv.as_bytes())?;
            Ok("CSV download requested.".into())
        }
        "json" => {
            let backend = canvas
                .get_attribute("data-engine")
                .filter(|name| matches!(name.as_str(), "webgpu" | "webgl" | "cpu" | "unavailable"));
            let json = manifest(s, w, h, backend.as_deref())?;
            download("horizon-scene.json", "application/json", &json)?;
            Ok("JSON download requested.".into())
        }
        // The optical frame contains neither the projected paths nor the sky pulses.
        "png" if s.mode == "echoes" && s.echo_view == 0 => {
            let map = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|doc| doc.get_element_by_id("echo-map"))
                .ok_or("Wait for the coordinate map before exporting.")?;
            download(
                "horizon-echoes.svg",
                "image/svg+xml;charset=utf-8",
                map.outer_html().as_bytes(),
            )?;
            Ok("SVG download requested.".into())
        }
        "png" | "exr" if s.mode == "echoes" => {
            Err("Use the coordinate map for SVG, or export both paths as CSV or JSON.".into())
        }
        "png" | "exr" => {
            if w == 0 || h == 0 {
                return Err("Wait for the first frame before exporting.".into());
            }
            match RENDER.get() {
                RenderState::Idle => {}
                RenderState::Running => {
                    return Err("An image is rendering. Cancel it or wait for the download.".into());
                }
                RenderState::Cancelling => return Err("Cancelling the previous render…".into()),
            }
            // Freeze optics, output grid and sampling before the next animation tick.
            let frame = Frame::capture(s)?;
            let linear = action == "exr";
            let format = if linear { "OpenEXR" } else { "PNG" };
            let summary = format!(
                "{format} · {} × {} px · {} spp{}",
                frame.p.view.x,
                frame.p.view.y,
                frame.samples(),
                if frame.limited { " · size capped" } else { "" }
            );
            let doc = canvas.owner_document().ok_or(NO_WINDOW)?;
            let progress = RenderProgress::start(&doc, summary)?;
            spawn_local(async move {
                let result = frame.export(linear, &progress).await;
                drop(progress);
                match result {
                    Ok(()) => notice(&format!("{format} download requested.")),
                    Err(error) => notice(error),
                }
            });
            Ok(format!("{format} render started."))
        }
        _ => Err("Unknown export format.".into()),
    }
}

fn scene_url(s: &State) -> Result<String, &'static str> {
    // State::url uses Location.origin (no credentials), pathname and a fresh
    // scene query. Only public release hosts and simulator routes may leave
    // the browser; never share a development hostname or a private path.
    let generated = s.url();
    let (base, query) = generated
        .split_once('?')
        .ok_or("Could not create the scene link.")?;
    let release = base
        .strip_prefix("https://")
        .and_then(|s| s.split_once('/'));
    if matches!(
        release,
        Some((host, "" | "index.html" | "lab" | "lab/"))
            if host == "horizon.cerberus.cl" || host.ends_with(".workers.dev")
    ) {
        return Ok(generated);
    }
    Ok(format!("https://horizon.cerberus.cl/?{query}"))
}

fn write_clipboard(window: &Window, url: &str) -> Option<Promise> {
    // The typed write_text binding cannot catch a synchronous exception.
    // Restricted browsers can omit the method or throw before returning a promise.
    let clipboard = Reflect::get(&window.navigator(), &"clipboard".into()).ok()?;
    if !clipboard.is_object() {
        return None;
    }
    let write = Reflect::get(&clipboard, &"writeText".into())
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    write.call1(&clipboard, &url.into()).ok()?.dyn_into().ok()
}

fn manual_share(doc: &Document, url: &str) -> Result<(), &'static str> {
    let dialog = element::<HtmlDialogElement>(doc, "share-dialog").ok_or(SHARE_ERROR)?;
    let link = element::<HtmlInputElement>(doc, "share-link").ok_or(SHARE_ERROR)?;
    link.set_value(url);
    if !dialog.open() {
        // Native close and Escape restore this target even on browsers where
        // pointer activation does not give the invoking button focus.
        focus_button(doc, "[data-action=share]");
        dialog.show_modal().map_err(|_| SHARE_ERROR)?;
    }
    link.focus().map_err(|_| SHARE_ERROR)?;
    // Keep the active end at the origin, not the tail of the scene query.
    // The browser clamps the selection end to the input's UTF-16 length.
    link.set_selection_range_with_direction(0, u32::MAX, "backward")
        .map_err(|_| SHARE_ERROR)?;
    link.set_scroll_left(0);
    Ok(())
}

fn share(s: &State) -> Result<String, String> {
    const COPYING: &str = "Copying scene link…";
    const COPIED: &str = "Scene link copied.";

    let window = web_sys::window().ok_or(NO_WINDOW)?;
    let doc = window.document().ok_or(NO_WINDOW)?;
    // Freeze the public link once. Permission prompts may outlive the view.
    let url = scene_url(s)?;
    // The controller publishes every return value. Keep unrelated feedback
    // (e.g. an active render) when the dialog supplies its own instructions.
    let status = doc.get_element_by_id("notice");
    let message = status
        .as_ref()
        .and_then(|node| node.text_content())
        .filter(|text| !matches!(text.as_str(), COPYING | COPIED))
        .unwrap_or_default();
    let Some(pending) = write_clipboard(&window, &url) else {
        manual_share(&doc, &url)?;
        return Ok(message);
    };
    spawn_local(async move {
        if JsFuture::from(pending).await.is_ok() {
            notice(COPIED);
        } else if let Err(error) = manual_share(&doc, &url) {
            notice(error);
        } else if let Some(node) = status {
            // A render may have finished while clipboard permission was pending.
            if node.text_content().as_deref() == Some(COPYING) {
                node.set_text_content(None);
            }
        }
    });
    Ok(if message.is_empty() {
        COPYING.into()
    } else {
        message
    })
}

fn manifest(
    s: &State,
    width: u32,
    height: u32,
    backend: Option<&str>,
) -> Result<Vec<u8>, &'static str> {
    #[derive(Serialize)]
    struct EchoPaths {
        coordinates: &'static str,
        time: &'static str,
        separation_deg: f64,
        coordinate_delay_tg: f64,
        detector_clock_rate: f64,
        detector_arrival_a_seconds: f64,
        detector_arrival_b_seconds: f64,
        a: Vec<flash::PathPoint>,
        b: Vec<flash::PathPoint>,
    }

    #[derive(Serialize)]
    struct FlashReport {
        a: flash::Arrival,
        b: flash::Arrival,
        g: f64,
        observer_delay_tg: f64,
        observer_delay_seconds: f64,
        #[serde(skip_serializing_if = "Option::is_none")]
        paths: Option<EchoPaths>,
    }

    #[derive(Serialize)]
    struct Manifest<'a> {
        schema: &'static str,
        engine_version: &'static str,
        scene_url: String,
        backend: Option<&'a str>,
        width: u32,
        height: u32,
        effective_disk: u32,
        constants: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        flash: Option<FlashReport>,
        #[serde(flatten)]
        state: &'a State,
    }

    let c = 299_792_458.0;
    let tg_seconds = tg(s.mass);
    let solution = match s.mode.as_str() {
        "echoes" => Some(s.flash()),
        "experiments" if s.experiment == 1 => Some(flash::solve()),
        _ => None,
    };
    // Serialize State by reference: the full trace, disk hits, and last
    // completed benchmark can be considerably larger than the camera state.
    serde_json::to_vec_pretty(&Manifest {
        schema: "horizon.scene.v1",
        engine_version: env!("CARGO_PKG_VERSION"),
        scene_url: scene_url(s)?,
        backend,
        width,
        height,
        // Preserve the requested disk in State even when scientific rendering
        // substitutes the opaque plane for the cinematic volume.
        effective_disk: s.optics(width, height).disk.w as u32,
        constants: serde_json::json!({
            "coordinates": "Boyer-Lindquist",
            "mass_unit": "solar mass",
            "angle_unit": "radian",
            "map_angle_unit": "degree (separation, rotation, tilt)",
            "length_unit": "GM/c^2",
            "time_unit": "GM/c^3",
            "speed_unit": "c",
            "c_m_s": c,
            "tg_seconds": tg_seconds,
            "rg_meters": c * tg_seconds,
            "horizon_rg": horizon(s.cam.spin),
            "isco_rg": isco(s.cam.spin),
            "equatorial_photon_radius_positive_phi_rg": photon_radius(s.cam.spin),
            "disk_outer_rg": 90,
            "disk_modes": ["off", "opaque", "thin", "volume"],
            "volume_controls": "opacity: density multiplier; thickness: scale height / radius",
            "screen_uv": "u=(2*x/width-1)*width/height, v=1-2*y/height; origin top left",
            "ray": "Backward integration from t=0, local photon energy 1, future covariant momenta"
        }),
        flash: solution.map(|flash::Flash { a, b, g, delay }| FlashReport {
            a,
            b,
            g,
            observer_delay_tg: delay,
            observer_delay_seconds: delay * tg_seconds,
            paths: (s.mode == "echoes").then(|| {
                let detector_clock_rate = lapse(&s.cam);
                let [path_a, path_b] = flash::paths(s.separation);
                EchoPaths {
                    coordinates: "Schwarzschild equatorial x=r cos(phi), y=r sin(phi) in GM/c^2",
                    time: "Forward coordinate time in GM/c^3 from emission; detector clock zero at t=0",
                    separation_deg: s.separation,
                    coordinate_delay_tg: b.travel - a.travel,
                    detector_clock_rate,
                    detector_arrival_a_seconds: a.travel * detector_clock_rate * tg_seconds,
                    detector_arrival_b_seconds: b.travel * detector_clock_rate * tg_seconds,
                    a: path_a,
                    b: path_b,
                }
            }),
        }),
        state: s,
    })
    .map_err(|_| "Could not serialize the scene.")
}

fn echo_trajectories(s: &State) -> Result<String, &'static str> {
    let mut csv = String::from(
        "path,x_rg,y_rg,coordinate_time_tg,coordinate_time_seconds,detector_clock_seconds\r\n",
    );
    let tg_seconds = tg(s.mass);
    let detector_clock_rate = lapse(&s.cam);
    for (branch, points) in ["A", "B"].into_iter().zip(flash::paths(s.separation)) {
        for point in points {
            write!(
                csv,
                "{branch},{},{},{},{},{}\r\n",
                point.x,
                point.y,
                point.time,
                point.time * tg_seconds,
                point.time * detector_clock_rate * tg_seconds,
            )
            .map_err(|_| "Could not serialize the flash trajectories.")?;
        }
    }
    Ok(csv)
}

fn trajectory(s: &State) -> Result<String, &'static str> {
    let ray = s
        .trace
        .as_ref()
        .filter(|trace| !trace.points.is_empty())
        .ok_or("Use Inspect to select a photon before exporting its trajectory.")?;
    let mut csv = String::from("affine,t,r,theta,phi,pr,ptheta,energy,lz,carter\r\n");
    for point in &ray.points {
        write!(
            csv,
            "{},{},{},{},{},{},{},{},{},{}\r\n",
            point.affine,
            point.t,
            point.r,
            point.theta,
            point.phi,
            point.pr,
            point.ptheta,
            ray.energy,
            ray.lz,
            ray.carter,
        )
        .map_err(|_| "Could not serialize the photon trajectory.")?;
    }
    Ok(csv)
}

pub(crate) fn download(name: &str, mime: &str, bytes: &[u8]) -> Result<(), &'static str> {
    let options = BlobPropertyBag::new();
    options.set_type(mime);
    let parts = Array::of1(&Uint8Array::from(bytes));
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)
        .map_err(|_| "Could not create the download file.")?;
    download_blob(name, &blob)
}

fn download_blob(name: &str, blob: &Blob) -> Result<(), &'static str> {
    let window = web_sys::window().ok_or(NO_WINDOW)?;
    let doc = window.document().ok_or(NO_WINDOW)?;
    let body = doc.body().ok_or(NO_WINDOW)?;
    let link = doc
        .create_element("a")
        .map_err(|_| NO_WINDOW)?
        .dyn_into::<HtmlAnchorElement>()
        .map_err(|_| NO_WINDOW)?;
    let url =
        Url::create_object_url_with_blob(blob).map_err(|_| "Browser downloads unavailable.")?;
    link.set_download(name);
    link.set_href(&url);
    link.set_hidden(true);
    let result = body
        .append_child(&link)
        .map_err(|_| "Could not prepare the download.")
        .map(|_| {
            link.click();
            link.remove();
        });
    // A delayed revocation lets the browser acquire the blob after click().
    spawn_local(async move {
        let _ = timeout(&window, 10_000).await;
        let _ = Url::revoke_object_url(&url);
    });
    result
}

async fn timeout(window: &Window, ms: i32) -> Result<(), &'static str> {
    let promise = Promise::new(&mut |resolve, reject| {
        if let Err(error) =
            window.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
        {
            let _ = reject.call1(&JsValue::UNDEFINED, &error);
        }
    });
    JsFuture::from(promise)
        .await
        .map(|_| ())
        .map_err(|_| "Browser scheduling failed. Retry the export.")
}

struct Frame {
    p: Params,
    offsets: &'static [f32],
    limited: bool,
}

impl Frame {
    fn capture(s: &State) -> Result<Self, &'static str> {
        let window = web_sys::window().ok_or(NO_WINDOW)?;
        let doc = window.document().ok_or(NO_WINDOW)?;
        let select = |id: &str| element::<HtmlSelectElement>(&doc, id).map(|el| el.value());
        let stage = doc.get_element_by_id("stage").ok_or(NO_WINDOW)?;
        let (width, height) = (stage.client_width(), stage.client_height());
        if width <= 0 || height <= 0 {
            return Err("Wait for the simulation to be visible before exporting.");
        }

        // The stage, not the adaptive backing texture, defines the field of view.
        // Work in long/short edges so the same pixel budget applies in portrait.
        let long = f64::from(width.max(height));
        let ratio = f64::from(width.min(height)) / long;
        let requested = match select("export-size").as_deref() {
            Some("hd") => 1920.0,
            Some("4k") => 3840.0,
            _ => (long * window.device_pixel_ratio()).round().max(1.0),
        };
        let limit = (f64::from(MAX_PIXELS) / ratio).sqrt().floor().min(16_384.0);
        let long = requested.min(limit) as u32;
        // Rounding the short side up must not exceed the allocation cap.
        let short = ((f64::from(long) * ratio).round() as u32).clamp(1, MAX_PIXELS / long);
        let (w, h) = if width >= height {
            (long, short)
        } else {
            (short, long)
        };
        let offsets: &'static [f32] = match select("export-samples").as_deref() {
            Some("4") => &[-0.25, 0.25],
            Some("9") => &[-1.0 / 3.0, 0.0, 1.0 / 3.0],
            _ => &[0.0],
        };
        Ok(Self {
            p: s.optics(w, h),
            offsets,
            limited: requested > limit,
        })
    }

    fn samples(&self) -> usize {
        self.offsets.len() * self.offsets.len()
    }

    async fn export(&self, linear: bool, progress: &RenderProgress) -> Result<(), &'static str> {
        check_cancellation()?;
        let mut out = ImageWriter::new()?;
        let (name, mime) = if linear {
            self.exr(&mut out, progress).await?;
            ("horizon.exr", "image/x-exr")
        } else {
            self.png(&mut out, progress).await?;
            ("horizon.png", "image/png")
        };
        out.flush().map_err(|_| NO_MEMORY)?;
        let options = BlobPropertyBag::new();
        options.set_type(mime);
        let blob = Blob::new_with_blob_sequence_and_options(&out.parts, &options)
            .map_err(|_| NO_MEMORY)?;
        download_blob(name, &blob)
    }

    async fn render_rows(
        &self,
        progress: &RenderProgress,
        mut consume: impl FnMut(usize, &[Vec3]) -> Result<(), &'static str>,
    ) -> Result<(), &'static str> {
        let window = web_sys::window().ok_or(NO_WINDOW)?;
        let clock = window.performance().ok_or("Browser timer unavailable.")?;
        let p = &self.p;
        let (width, height) = (p.view.x as usize, p.view.y as usize);
        // Keep the CPU canvas operation order at 1 spp. Rounding near the
        // critical curve can change the fate of a ray.
        let aspect = p.view.x / p.view.y;
        let dx = 2.0 * p.view.x / (p.view.y * p.view.x);
        let dy = 2.0 / p.view.y;
        let samples = self.samples();
        let batch = 32 / samples;
        let mut row = Vec::new();
        row.try_reserve_exact(width).map_err(|_| NO_MEMORY)?;
        let mut last_yield = clock.now();
        let mut last_update = last_yield;
        let mut displayed = 0;
        for y in 0..height {
            row.clear();
            for start in (0..width).step_by(batch) {
                let end = (start + batch).min(width);
                for x in start..end {
                    // One ray at the center of each equal-area stratum. Only
                    // the ray moves: the material footprint uses output pixels.
                    let mut sum = Vec3::ZERO;
                    for &jy in self.offsets {
                        let v = 1.0 - (y as f32 + jy) * dy - 0.5 * dy;
                        for &jx in self.offsets {
                            let u = (x as f32 + jx) * dx + (0.5 * dx - aspect);
                            let uv = Vec2::new(u, v);
                            let (hit, back) = transfer::transfer(p, uv);
                            sum += light::radiance(p, uv, hit, back);
                        }
                    }
                    if !sum.is_finite() {
                        return Err("Non-finite radiance. Adjust the camera and retry.");
                    }
                    row.push(sum / samples as f32);
                }
                if end == width {
                    consume(y, &row)?;
                }
                // Check time by rays, not pixels: 9 spp must stay interactive too.
                let now = clock.now();
                if now - last_yield >= 6.0 {
                    if now - last_update >= 200.0 {
                        let percent = (y * width + end) * 100 / (width * height);
                        if percent != displayed {
                            progress.update(percent)?;
                            displayed = percent;
                        }
                        last_update = now;
                    }
                    timeout(&window, 0).await?;
                    // This is the only suspension point, including on the last
                    // batch. Never resume encoding or download after Cancel.
                    check_cancellation()?;
                    last_yield = clock.now();
                }
            }
        }
        Ok(())
    }

    async fn png(
        &self,
        out: &mut ImageWriter,
        progress: &RenderProgress,
    ) -> Result<(), &'static str> {
        let p = &self.p;
        let mut encoder = png::Encoder::new(out, p.view.x as u32, p.view.y as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().map_err(|_| PNG_ERROR)?;
        let mut stream = writer.stream_writer().map_err(|_| PNG_ERROR)?;
        let mut rgb = Vec::new();
        rgb.try_reserve_exact(p.view.x as usize)
            .map_err(|_| NO_MEMORY)?;
        self.render_rows(progress, |_, row| {
            rgb.clear();
            rgb.extend(row.iter().map(|&hdr| {
                light::tonemap(p, hdr)
                    .to_array()
                    .map(|v| (v * 255.0 + 0.5) as u8)
            }));
            stream
                .write_all(bytemuck::cast_slice(&rgb))
                .map_err(|_| PNG_ERROR)
        })
        .await?;
        stream.finish().map_err(|_| PNG_ERROR)?;
        writer.finish().map_err(|_| PNG_ERROR)
    }

    async fn exr(
        &self,
        out: &mut ImageWriter,
        progress: &RenderProgress,
    ) -> Result<(), &'static str> {
        let (w, h) = (self.p.view.x as usize, self.p.view.y as usize);
        // Uncompressed EXR has one fixed-size chunk per row. Precompute the
        // offsets so neither seeking nor a second full-frame encoding pass is needed.
        let channels = ["B", "G", "R"]
            .into_iter()
            .map(|name| ChannelDescription::named(name, SampleType::F32))
            .collect();
        let header = Header::new("Horizon".into(), (w, h), channels).with_encoding(
            Compression::Uncompressed,
            BlockDescription::ScanLines,
            LineOrder::Increasing,
        );
        let requirements =
            MetaData::validate(std::slice::from_ref(&header), true).map_err(|_| EXR_ERROR)?;
        let mut prefix = Vec::new();
        magic_number::write(&mut prefix).map_err(|_| EXR_ERROR)?;
        requirements.write(&mut prefix).map_err(|_| EXR_ERROR)?;
        header.write(&mut prefix).map_err(|_| EXR_ERROR)?;
        let first = prefix.len() + 8 * h;
        let row_bytes = 12 * w;
        out.write_all(&prefix).map_err(|_| EXR_ERROR)?;
        for y in 0..h {
            let offset = first + y * (8 + row_bytes);
            out.write_all(&(offset as u64).to_le_bytes())
                .map_err(|_| EXR_ERROR)?;
        }

        // Planar channels in header order, before exposure or display mapping.
        let mut scanline = Vec::new();
        scanline
            .try_reserve_exact(8 + row_bytes)
            .map_err(|_| NO_MEMORY)?;
        self.render_rows(progress, |y, row| {
            scanline.clear();
            scanline.extend_from_slice(&(y as i32).to_le_bytes());
            scanline.extend_from_slice(&(row_bytes as i32).to_le_bytes());
            for channel in [2, 1, 0] {
                for rgb in row {
                    scanline.extend_from_slice(&rgb[channel].to_le_bytes());
                }
            }
            out.write_all(&scanline).map_err(|_| EXR_ERROR)
        })
        .await
    }
}

// Materialize immutable Blob parts during the cooperative render instead of
// copying a 100 MB float image across the Wasm boundary at download time.
struct ImageWriter {
    buffer: Vec<u8>,
    parts: Array,
}

impl ImageWriter {
    fn new() -> Result<Self, &'static str> {
        let mut buffer = Vec::new();
        buffer
            .try_reserve_exact(256 * 1024)
            .map_err(|_| NO_MEMORY)?;
        Ok(Self {
            buffer,
            parts: Array::new(),
        })
    }
}

impl io::Write for ImageWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let size = bytes.len().min(self.buffer.capacity() - self.buffer.len());
        self.buffer.extend_from_slice(&bytes[..size]);
        if self.buffer.len() == self.buffer.capacity() {
            self.flush()?;
        }
        Ok(size)
    }

    fn flush(&mut self) -> io::Result<()> {
        if !self.buffer.is_empty() {
            let bytes = Uint8Array::from(self.buffer.as_slice());
            let part = Blob::new_with_u8_array_sequence(&Array::of1(&bytes))
                .map_err(|_| io::Error::other(NO_MEMORY))?;
            self.parts.push(&part);
            self.buffer.clear();
        }
        Ok(())
    }
}
