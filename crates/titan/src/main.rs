//! TITAN: native Vulkan viewer and synchronized offscreen throughput measurement.
mod gpu;
mod input;

use std::{
    fs::File,
    io::{self, BufWriter, Write},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use clap::{Parser, ValueEnum};
use gpu::Renderer;
use horizon_optics::{params, Params};
use horizon_physics::Camera;
use input::{Action, Controls};
use serde_json::json;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

type Result<T, E = Box<dyn std::error::Error>> = std::result::Result<T, E>;
type Size = PhysicalSize<u32>;

#[derive(Clone, Copy, ValueEnum)]
#[repr(u32)]
enum Disk {
    Off = 0,
    Opaque = 1,
    Thin = 2,
    /// Finite-height plasma; scientific mode uses the opaque surface instead.
    Volume = 3,
}

#[derive(Parser)]
#[command(version, about = "HORIZON • TITAN native Vulkan viewer", after_help = input::HELP)]
struct Cli {
    /// Measure offscreen throughput, print JSON and exit. No window system required.
    #[arg(long)]
    headless: bool,
    #[arg(long, default_value_t = 1280, value_parser = clap::value_parser!(u32).range(1..=8192))]
    width: u32,
    #[arg(long, default_value_t = 720, value_parser = clap::value_parser!(u32).range(1..=8192))]
    height: u32,
    /// Exit after N frames (default: 120 headless, unlimited in a window).
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    frames: Option<u32>,
    /// Untimed headless frames, completed before measurement begins [default: 8].
    #[arg(long, requires = "headless")]
    warmup: Option<u32>,
    /// Synchronize presentation to display refresh instead of preferring low latency.
    #[arg(long, action = clap::ArgAction::Set, num_args = 0..=1, default_missing_value = "true", default_value_t = false, conflicts_with = "headless")]
    vsync: bool,
    /// Save the last frame as an sRGB PNG, outside the timing interval.
    #[arg(short, long)]
    output: Option<PathBuf>,
    /// Start from a browser scene JSON, including lens, material and quality.
    #[arg(long, conflicts_with_all = ["spin","radius","inclination","azimuth","fov","yaw","pitch","roll","velocity","radial","time","disk","opacity","thickness","exposure","scientific","quality"])]
    scene: Option<PathBuf>,
    /// Integration budget: 0 fast, 1 normal, 2 high.
    #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u32).range(0..=2))]
    quality: u32,
    /// Dimensionless spin, -0.998 to +0.998.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    spin: f64,
    /// Observer radius in GM/c², at least 0.05 above the horizon.
    #[arg(long, default_value_t = Camera::default().radius)]
    radius: f64,
    /// Polar angle from +Z, 1 to 179 degrees.
    #[arg(long, default_value_t = Camera::default().inclination.to_degrees())]
    inclination: f64,
    /// Azimuth about the spin axis, in degrees.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    azimuth: f64,
    /// Vertical field of view, 1 to 170 degrees.
    #[arg(long, default_value_t = Camera::default().fov.to_degrees())]
    fov: f64,
    /// Degrees right of the inward sightline.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    yaw: f64,
    /// Degrees above the inward sightline, -89 to 89.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    pitch: f64,
    /// Rotation of the image basis, in degrees.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    roll: f64,
    /// Azimuthal speed relative to the ZAMO, in units of c.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    velocity: f64,
    /// Outward radial speed relative to the ZAMO, in units of c.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    radial: f64,
    /// Total yaw change in degrees across a finite sequence, or degrees/s in live mode.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    sweep: f64,
    /// Initial coordinate time in GM/c³. Finite sequences advance one unit per frame.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true)]
    time: f64,
    /// Freeze material time, without disabling navigation or finite camera sweeps.
    #[arg(long)]
    paused: bool,
    #[arg(long, value_enum, default_value = "volume")]
    disk: Disk,
    /// Volume extinction multiplier, 0 to 4.
    #[arg(long, default_value_t = 1.0)]
    opacity: f32,
    /// Volume scale height H/r, 0.01 to 0.18.
    #[arg(long, default_value_t = 0.065)]
    thickness: f32,
    #[arg(long, default_value_t = 1.0)]
    exposure: f32,
    /// Use scientific surface flux instead of cinematic coloration.
    #[arg(long)]
    scientific: bool,
}

impl Cli {
    fn initial_camera(&mut self) -> Result<Camera> {
        let Some(path) = &self.scene else {
            return self.camera();
        };
        if let Some(out) = &self.output {
            if out.try_exists()? && out.canonicalize()? == path.canonicalize()? {
                return Err("Output must not overwrite the scene".into());
            }
        }
        let shot = horizon_scene::Shot::load(path)?;
        self.disk = [Disk::Off, Disk::Opaque, Disk::Thin, Disk::Volume][shot.disk as usize];
        self.spin = shot.cam.spin;
        self.inclination = shot.cam.inclination.to_degrees();
        self.time = shot.time;
        self.quality = shot.quality;
        self.opacity = shot.opacity;
        self.thickness = shot.thickness;
        self.exposure = shot.exposure;
        self.scientific = shot.scientific;
        Ok(shot.cam)
    }

    fn camera(&self) -> Result<Camera> {
        if !(-0.998..=0.998).contains(&self.spin) {
            return Err("--spin must be in [-0.998, 0.998]".into());
        }
        let range = input::radius_range(self.spin);
        if !range.contains(&self.radius) {
            return Err(format!("--radius must be in [{}, {}]", range.start(), range.end()).into());
        }
        if !(1.0..=179.0).contains(&self.inclination)
            || !(1.0..=170.0).contains(&self.fov)
            || !(-89.0..=89.0).contains(&self.pitch)
        {
            return Err(
                "Expected --inclination 1..179, --fov 1..170 and --pitch -89..89 degrees".into(),
            );
        }
        if ![self.yaw, self.roll, self.azimuth, self.sweep, self.time]
            .iter()
            .all(|&x| (x as f32).is_finite())
        {
            return Err("Angles and coordinate time must be finite at f32 precision".into());
        }
        if !self.exposure.is_finite() || self.exposure <= 0.0 {
            return Err("--exposure must be positive and finite".into());
        }
        if !(0.0..=4.0).contains(&self.opacity) || !(0.01..=0.18).contains(&self.thickness) {
            return Err("Expected --opacity 0..4 and --thickness 0.01..0.18".into());
        }
        let camera = Camera {
            spin: self.spin,
            radius: self.radius,
            inclination: self.inclination.to_radians(),
            azimuth: (self.azimuth % 360.0).to_radians(),
            fov: self.fov.to_radians(),
            yaw: (self.yaw % 360.0).to_radians(),
            pitch: self.pitch.to_radians(),
            roll: (self.roll % 360.0).to_radians(),
            velocity: self.velocity,
            radial: self.radial,
        };
        let (v, r) = (self.velocity as f32, self.radial as f32);
        if !camera.is_valid() || 1.0 - v * v - r * r <= 0.0 {
            return Err("The combined observer speed must be below c at f32 precision".into());
        }
        Ok(camera)
    }

    fn frame(&self, mut camera: Camera, size: Size, elapsed: f64, progress: f64) -> Params {
        camera.yaw += ((self.sweep * progress) % 360.0).to_radians();
        let mut p = params(
            &camera,
            size.width,
            size.height,
            self.time + elapsed,
            self.exposure,
            self.disk as u32,
            self.scientific,
            self.quality,
        );
        p.lens.z = self.opacity;
        p.lens.w = self.thickness;
        p
    }

    fn report(
        &self,
        gpu: &Renderer,
        size: Size,
        frames: u32,
        warmup: u32,
        elapsed: Duration,
    ) -> Result<()> {
        let seconds = elapsed.as_secs_f64();
        if seconds == 0.0 {
            return Err("Measurement interval below clock resolution".into());
        }
        writeln!(
            io::stdout().lock(),
            "{}",
            json!({
                "backend": "Vulkan", "adapter": gpu.adapter(), "headless": self.headless,
                "width": size.width, "height": size.height, "quality": self.quality,
                "warmup": warmup, "frames": frames, "elapsed_ms": seconds * 1000.0,
                "ms_per_frame": seconds * 1000.0 / f64::from(frames),
                "fps": f64::from(frames) / seconds,
                "spin": self.spin, "inclination_deg": self.inclination, "sweep_deg": self.sweep,
                "initial_time_tg": self.time, "paused": self.paused, "scientific": self.scientific,
                "disk": self.disk.to_possible_value().unwrap().get_name(),
                "vsync_requested": self.vsync,
            })
        )?;
        Ok(())
    }

    fn headless(&self, camera: Camera) -> Result<()> {
        let size = Size::new(self.width, self.height);
        let mut gpu = pollster::block_on(Renderer::new(None, self.width, self.height))?;
        let frames = self.frames.unwrap_or(120);
        let warmup = self.warmup.unwrap_or(8);
        // draw() limits the queue to two frames. Drain only at timing boundaries
        // and restart the sequence so warmup cannot shift the saved scene.
        let mut render = |count: u32| -> Result<()> {
            for index in 0..count {
                let i = index % frames;
                let elapsed = if self.paused { 0.0 } else { f64::from(i) };
                gpu.draw(&self.frame(camera, size, elapsed, fraction(i, frames)))?;
            }
            gpu.wait()
        };
        render(warmup)?;
        let start = Instant::now();
        render(frames)?;
        let elapsed = start.elapsed();
        if let Some(path) = &self.output {
            save_png(&gpu, size, path)?;
        }
        self.report(&gpu, size, frames, warmup, elapsed)
    }
}

fn fraction(index: u32, total: u32) -> f64 {
    f64::from(index) / f64::from((total - 1).max(1))
}

fn save_png(gpu: &Renderer, size: Size, path: &Path) -> Result<()> {
    let pixels = gpu.pixels()?;
    let mut file = BufWriter::new(File::create(path)?);
    let mut encoder = png::Encoder::new(&mut file, size.width, size.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    writer.finish()?;
    file.flush()?;
    eprintln!("Saved {}", path.display());
    Ok(())
}

struct Viewer {
    gpu: Renderer,
    window: Arc<Window>,
    size: Size,
    configured: Size,
    hidden: bool,
    controls: Controls,
    capture: bool,
    drawn: bool,
    frames: u64,
    started: Option<Instant>,
    last_tick: Instant,
    last_progress: Instant,
    title_start: Instant,
    title_frames: u64,
}

impl Viewer {
    fn open(events: &ActiveEventLoop, args: &Cli, camera: Camera) -> Result<Self> {
        let window = Arc::new(
            events.create_window(
                Window::default_attributes()
                    .with_title("HORIZON • TITAN")
                    .with_inner_size(Size::new(args.width, args.height)),
            )?,
        );
        let size = window.inner_size();
        let configured = Size::new(size.width.max(1), size.height.max(1));
        let mut gpu = pollster::block_on(Renderer::new(
            Some(window.clone()),
            configured.width,
            configured.height,
        ))?;
        gpu.set_vsync(args.vsync)?;
        eprintln!("TITAN • Vulkan • {}\n{}", gpu.adapter(), input::HELP);
        window.request_redraw();
        let now = Instant::now();
        Ok(Self {
            gpu,
            window,
            size,
            configured,
            hidden: false,
            controls: Controls::new(camera, args.paused),
            capture: false,
            drawn: false,
            frames: 0,
            started: None,
            last_tick: now,
            last_progress: now,
            title_start: now,
            title_frames: 0,
        })
    }

    fn handle(&mut self, events: &ActiveEventLoop, args: &Cli, event: WindowEvent) -> Result<()> {
        match event {
            WindowEvent::CloseRequested | WindowEvent::Destroyed => events.exit(),
            WindowEvent::Resized(size) => {
                self.size = size;
                self.window.request_redraw();
            }
            WindowEvent::Occluded(hidden) => {
                self.hidden = hidden;
                if !hidden {
                    self.last_tick = Instant::now();
                    self.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested
                if !self.hidden && self.size.width > 0 && self.size.height > 0 =>
            {
                self.draw(events, args)?;
            }
            _ => match self.controls.event(&event, self.size.height) {
                Action::Quit => events.exit(),
                Action::Idle => {}
                Action::Redraw => self.window.request_redraw(),
                Action::Capture => {
                    self.capture = true;
                    self.window.request_redraw();
                }
            },
        }
        Ok(())
    }

    fn draw(&mut self, events: &ActiveEventLoop, args: &Cli) -> Result<()> {
        // Coalesce resize bursts; never configure a zero-sized surface or
        // discard the last image just because a minimized window was closed.
        if self.configured != self.size {
            self.gpu.resize(self.size.width, self.size.height)?;
            self.configured = self.size;
            self.drawn = false;
        }
        let now = Instant::now();
        self.started.get_or_insert(now);
        let dt = now.duration_since(self.last_tick).as_secs_f64().min(0.1);
        self.last_tick = now;
        self.controls.advance(dt);
        if args.frames.is_none() && !self.controls.paused {
            self.controls.elapsed += dt;
        }
        let progress = args.frames.map_or(self.controls.elapsed, |count| {
            fraction(self.frames as u32, count)
        });
        let p = args.frame(
            self.controls.camera,
            self.size,
            self.controls.elapsed,
            progress,
        );
        if let Err(error) = self.gpu.draw(&p) {
            if matches!(
                error.downcast_ref::<wgpu::SurfaceError>(),
                Some(wgpu::SurfaceError::Timeout)
            ) {
                self.window.request_redraw();
                return Ok(());
            }
            return Err(error);
        }
        self.drawn = true;
        self.frames += 1;
        self.last_progress = Instant::now();
        if args.frames.is_some() && !self.controls.paused {
            self.controls.elapsed += 1.0;
        }
        if self.capture {
            self.capture = false;
            let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
            let path = PathBuf::from(format!("horizon-titan-{timestamp}.png"));
            if let Err(error) = save_png(&self.gpu, self.size, &path) {
                eprintln!("Screenshot failed: {error}");
            }
        }
        if args.frames.map(u64::from) == Some(self.frames) {
            events.exit();
            return Ok(());
        }
        let interval = self.title_start.elapsed().as_secs_f64();
        let idle = self.controls.paused && !self.controls.moving() && args.frames.is_none();
        if self.frames == 1 || interval >= 0.5 || idle {
            let mode = if self.controls.free { "Free" } else { "Orbit" };
            let status = if self.controls.paused {
                "Paused".to_owned()
            } else if interval >= 0.5 {
                format!(
                    "{:.1} FPS",
                    (self.frames - self.title_frames) as f64 / interval
                )
            } else {
                "Live".to_owned()
            };
            self.window.set_title(&format!(
                "HORIZON • TITAN | {} × {} | {mode} | {status} | F flight · Space pause · P PNG",
                self.size.width, self.size.height
            ));
            self.title_start = Instant::now();
            self.title_frames = self.frames;
        }
        if !idle {
            self.window.request_redraw();
        }
        Ok(())
    }

    fn finish(self, args: &Cli) -> Result<()> {
        self.gpu.wait()?;
        let elapsed = self.started.map(|start| start.elapsed());
        if let Some(total) = args.frames {
            if self.frames != u64::from(total) {
                return Err(
                    format!("Window closed after {} of {total} frames", self.frames).into(),
                );
            }
        }
        if let Some(path) = &args.output {
            if !self.drawn {
                return Err("No rendered frame available to save".into());
            }
            save_png(&self.gpu, self.configured, path)?;
        }
        if let (Some(total), Some(duration)) = (args.frames, elapsed) {
            args.report(&self.gpu, self.configured, total, 0, duration)?;
        }
        Ok(())
    }
}

struct App {
    args: Cli,
    camera: Camera,
    viewer: Option<Viewer>,
    result: Result<()>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.viewer.is_some() || events.exiting() {
            return;
        }
        match Viewer::open(events, &self.args, self.camera) {
            Ok(viewer) => self.viewer = Some(viewer),
            Err(error) => {
                self.result = Err(error);
                events.exit();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(viewer) = self.viewer.as_mut() else {
            return;
        };
        if events.exiting() || viewer.window.id() != id {
            return;
        }
        if let Err(error) = viewer.handle(events, &self.args, event) {
            self.result = Err(error);
            events.exit();
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        // A compositor may suppress redraws indefinitely on a hidden workspace.
        // Fail a finite run explicitly rather than claiming or awaiting frames.
        if self.args.frames.is_none() || events.exiting() {
            return;
        }
        let Some(viewer) = &self.viewer else { return };
        let deadline = viewer.last_progress + Duration::from_secs(15);
        if Instant::now() >= deadline {
            self.result = Err(
                "No window frame presented for 15 seconds; use --headless for offscreen runs"
                    .into(),
            );
            events.exit();
        } else {
            events.set_control_flow(ControlFlow::WaitUntil(deadline));
        }
    }
}

fn main() -> Result<()> {
    let mut args = Cli::parse();
    let camera = args.initial_camera()?;
    if args.headless {
        return args.headless(camera);
    }
    let mut app = App {
        args,
        camera,
        viewer: None,
        result: Ok(()),
    };
    EventLoop::new()?.run_app(&mut app)?;
    app.result?;
    app.viewer
        .ok_or("Window was not initialized")?
        .finish(&app.args)
}
