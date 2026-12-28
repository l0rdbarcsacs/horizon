use crate::{notice, state::State};
use exr::prelude::{Encoding, Image, SpecificChannels, WritableImage};
use horizon_optics::{light, params, transfer, Params, Vec2, Vec3};
use horizon_physics::{flash, horizon, isco, photon_radius, tg};
use js_sys::{Array, Promise, Uint8Array};
use serde::Serialize;
use std::{
    cell::Cell,
    fmt::Write as _,
    io::{Cursor, Write as _},
};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, HtmlCanvasElement, Url, Window};

const NO_WINDOW: &str = "Browser window unavailable.";
const NO_MEMORY: &str = "Not enough memory to export. Reduce the canvas size and try again.";
const PNG_ERROR: &str = "Could not encode the PNG image.";
const CLIPBOARD_ERROR: &str = "Clipboard blocked. Allow clipboard access and try again.";
const TILE: usize = 128;

thread_local! {
    static RENDERING: Cell<bool> = const { Cell::new(false) };
}

pub fn perform(action: &str, s: &State, canvas: &HtmlCanvasElement) -> Result<String, String> {
    let w = canvas.width();
    let h = canvas.height();
    match action {
        "share" => share(s),
        "csv" => {
            let csv = trajectory(s)?;
            download("horizon-ray.csv", "text/csv;charset=utf-8", csv.as_bytes())?;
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
        "png" | "exr" => {
            if w == 0 || h == 0 {
                return Err("Wait for the first frame before exporting.".into());
            }
            if w > 16_384 || h > 16_384 || w * h > 4096 * 2160 {
                return Err(
                    "Canvas exceeds the browser export limit. Reduce its size or use the CLI."
                        .into(),
                );
            }
            if RENDERING.replace(true) {
                return Err("An image is still rendering. Wait for its download.".into());
            }
            // Freeze the complete optical frame before the next animation tick. A
            // WebGPU swap chain cannot be read reliably after presentation.
            let p = params(
                &s.cam,
                w,
                h,
                s.time,
                s.exposure,
                s.disk,
                s.scientific,
                s.quality,
            );
            let linear = action == "exr";
            let format = if linear { "OpenEXR" } else { "PNG" };
            spawn_local(async move {
                let result = if linear {
                    exr_bytes(&p, w, h)
                        .await
                        .and_then(|bytes| download("horizon.exr", "image/x-exr", &bytes))
                } else {
                    png_bytes(&p, w, h)
                        .await
                        .and_then(|bytes| download("horizon.png", "image/png", &bytes))
                };
                RENDERING.set(false);
                match result {
                    Ok(()) => notice(&format!("{format} download requested.")),
                    Err(error) => notice(error),
                }
            });
            Ok(format!("Rendering {format} at {w} × {h} px…"))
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

fn share(s: &State) -> Result<String, String> {
    let clipboard = web_sys::window().ok_or(NO_WINDOW)?.navigator().clipboard();
    if clipboard.is_undefined() || clipboard.is_null() {
        return Err("Clipboard unavailable. Export JSON to get the scene link.".into());
    }
    // Start the write inside the user gesture. Success depends on permission
    // and is only reported after the browser resolves the promise.
    let pending = clipboard.write_text(&scene_url(s)?);
    spawn_local(async move {
        notice(if JsFuture::from(pending).await.is_ok() {
            "Scene link copied."
        } else {
            CLIPBOARD_ERROR
        });
    });
    Ok("Copying scene link…".into())
}

fn manifest(
    s: &State,
    width: u32,
    height: u32,
    backend: Option<&str>,
) -> Result<Vec<u8>, &'static str> {
    #[derive(Serialize)]
    struct FlashReport {
        a: flash::Arrival,
        b: flash::Arrival,
        g: f64,
        observer_delay_tg: f64,
        observer_delay_seconds: f64,
    }

    #[derive(Serialize)]
    struct Manifest<'a> {
        schema: &'static str,
        engine_version: &'static str,
        scene_url: String,
        backend: Option<&'a str>,
        width: u32,
        height: u32,
        constants: serde_json::Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        flash: Option<FlashReport>,
        #[serde(flatten)]
        state: &'a State,
    }

    let c = 299_792_458.0;
    let tg_seconds = tg(s.mass);
    // Serialize State by reference: the full trace, disk hits, and last
    // completed benchmark can be considerably larger than the camera state.
    serde_json::to_vec_pretty(&Manifest {
        schema: "horizon.scene.v1",
        engine_version: env!("CARGO_PKG_VERSION"),
        scene_url: scene_url(s)?,
        backend,
        width,
        height,
        constants: serde_json::json!({
            "coordinates": "Boyer-Lindquist",
            "mass_unit": "solar mass",
            "angle_unit": "radian",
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
            "screen_uv": "u=(2*x/width-1)*width/height, v=1-2*y/height; origin top left",
            "ray": "Backward integration from t=0, local photon energy 1, future covariant momenta"
        }),
        flash: (s.mode == "experiments" && s.experiment == 1).then(|| {
            let flash::Flash { a, b, g, delay } = flash::solve();
            FlashReport {
                a,
                b,
                g,
                observer_delay_tg: delay,
                observer_delay_seconds: delay * tg_seconds,
            }
        }),
        state: s,
    })
    .map_err(|_| "Could not serialize the scene.")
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

fn download(name: &str, mime: &str, bytes: &[u8]) -> Result<(), &'static str> {
    let window = web_sys::window().ok_or(NO_WINDOW)?;
    let doc = window.document().ok_or(NO_WINDOW)?;
    let body = doc.body().ok_or(NO_WINDOW)?;
    let link = doc
        .create_element("a")
        .map_err(|_| NO_WINDOW)?
        .dyn_into::<HtmlAnchorElement>()
        .map_err(|_| NO_WINDOW)?;
    let options = BlobPropertyBag::new();
    options.set_type(mime);
    let parts = Array::of1(&Uint8Array::from(bytes));
    let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)
        .map_err(|_| "Could not create the download file.")?;
    let url =
        Url::create_object_url_with_blob(&blob).map_err(|_| "Browser downloads unavailable.")?;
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

/// Scanline tiles keep both formats in identical pixel order. A timer, unlike
/// a resolved promise, lets input and animation tasks run between slices.
async fn render_tiles(
    p: &Params,
    mut consume: impl FnMut(&[Vec3]) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    let window = web_sys::window().ok_or(NO_WINDOW)?;
    let clock = window.performance().ok_or("Browser timer unavailable.")?;
    let width = p.view.x as usize;
    let height = p.view.y as usize;
    // Match the full-resolution CPU canvas operation order: small changes in
    // f32 rounding near the critical curve can change the ray's fate.
    let aspect = p.view.x / p.view.y;
    let dx = 2.0 * p.view.x / (p.view.y * p.view.x);
    let dy = 2.0 / p.view.y;
    let mut tile = [Vec3::ZERO; TILE];
    let mut last_yield = clock.now();
    let mut last_notice = last_yield;
    for y in 0..height {
        let v = 1.0 - (y as f32 + p.fx.w) * dy - 0.5 * dy;
        for x in (0..width).step_by(TILE) {
            let size = TILE.min(width - x);
            for (offset, pixel) in tile[..size].iter_mut().enumerate() {
                let u = ((x + offset) as f32 + p.fx.z) * dx + (0.5 * dx - aspect);
                let uv = Vec2::new(u, v);
                let (hit, back) = transfer::transfer(p, uv);
                *pixel = light::radiance(p, uv, hit, back);
                if !pixel.is_finite() {
                    return Err("Non-finite radiance. Adjust the camera and retry.");
                }
            }
            consume(&tile[..size])?;
            let now = clock.now();
            if now - last_yield >= 8.0 {
                if now - last_notice >= 1_000.0 {
                    let percent = (y * width + x + size) * 100 / (width * height);
                    notice(&format!("Rendering image… {percent}%"));
                    last_notice = now;
                }
                timeout(&window, 0).await?;
                last_yield = clock.now();
            }
        }
    }
    Ok(())
}

async fn png_bytes(p: &Params, width: u32, height: u32) -> Result<Vec<u8>, &'static str> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(|_| PNG_ERROR)?;
    let mut stream = writer.stream_writer().map_err(|_| PNG_ERROR)?;
    let mut rgb = [[0_u8; 3]; TILE];
    render_tiles(p, |tile| {
        for (out, &hdr) in rgb.iter_mut().zip(tile) {
            *out = light::tonemap(p, hdr)
                .to_array()
                .map(|v| (v * 255.0 + 0.5) as u8);
        }
        stream
            .write_all(bytemuck::cast_slice(&rgb[..tile.len()]))
            .map_err(|_| PNG_ERROR)
    })
    .await?;
    stream.finish().map_err(|_| PNG_ERROR)?;
    writer.finish().map_err(|_| PNG_ERROR)?;
    Ok(bytes)
}

async fn exr_bytes(p: &Params, width: u32, height: u32) -> Result<Vec<u8>, &'static str> {
    let (w, h) = (width as usize, height as usize);
    let mut pixels = Vec::new();
    pixels.try_reserve_exact(w * h).map_err(|_| NO_MEMORY)?;
    render_tiles(p, |tile| {
        pixels.extend(tile.iter().map(|rgb| (rgb.x, rgb.y, rgb.z)));
        Ok(())
    })
    .await?;
    let channels =
        SpecificChannels::rgb(|pos: exr::math::Vec2<usize>| pixels[pos.y() * w + pos.x()]);
    // Float RGB before exposure, display mapping, or quantization. Avoid
    // synchronous compression and worker threads on the browser main thread.
    let image = Image::from_encoded_channels((w, h), Encoding::UNCOMPRESSED, channels);
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(12 * w * h + 16 * h + 1024)
        .map_err(|_| NO_MEMORY)?;
    image
        .write()
        .non_parallel()
        .to_buffered(Cursor::new(&mut bytes))
        .map_err(|_| "Could not encode the OpenEXR image.")?;
    Ok(bytes)
}
