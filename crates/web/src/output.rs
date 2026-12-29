mod download;

pub(crate) use download::download;
pub use download::perform;
use serde::Serialize;
use std::fmt::Write;

const RUN_MS: f64 = 5_000.0;
const UPDATE_MS: f64 = 250.0;

#[derive(Default, Clone, Debug, Serialize)]
pub struct Perf {
    #[serde(skip)]
    active: Option<Capture>,
    last_complete: Option<Report>,
}

#[derive(Default, Clone, Debug)]
struct Capture {
    gpu: crate::gpu::Sink,
    previous_ms: Option<f64>,
    next_update_ms: f64,
    samples: Samples,
}

#[derive(Default, Clone, Debug, Serialize)]
struct Samples {
    elapsed_ms: f64,
    frame_ms: Vec<f64>,
    cpu_ms: Vec<f64>,
    gpu_ms: Vec<f64>,
    // Adaptive resolution or a recovered device may change the target mid-run.
    targets: Vec<Target>,
}

#[derive(Clone, Debug, Serialize)]
struct Target {
    first_sample: usize,
    backend: String,
    width: u32,
    height: u32,
}

#[derive(Clone, Debug, Serialize)]
struct Report {
    #[serde(flatten)]
    stats: Stats,
    samples: Samples,
}

#[derive(Clone, Debug, Serialize)]
struct Stats {
    frames: usize,
    fps: f64,
    frame_ms: Percentiles,
    cpu_ms: Percentiles,
    gpu_ms: Option<Percentiles>,
}

#[derive(Clone, Debug, Serialize)]
struct Percentiles {
    p50: f64,
    p95: f64,
    p99: f64,
}

impl Percentiles {
    // Nearest rank, including for short runs. Keep the source in frame order.
    fn sorted(values: &mut [f64]) -> Self {
        values.sort_unstable_by(f64::total_cmp);
        let rank = |p: usize| values[(values.len() * p).div_ceil(100) - 1];
        Self {
            p50: rank(50),
            p95: rank(95),
            p99: rank(99),
        }
    }
}

impl Samples {
    fn stats(&self) -> Stats {
        let frames = self.frame_ms.len();
        let mut scratch = self.frame_ms.clone();
        let frame_ms = Percentiles::sorted(&mut scratch);
        scratch.copy_from_slice(&self.cpu_ms);
        let cpu_ms = Percentiles::sorted(&mut scratch);
        let gpu_ms = (!self.gpu_ms.is_empty()).then(|| {
            scratch.clear();
            scratch.extend_from_slice(&self.gpu_ms);
            Percentiles::sorted(&mut scratch)
        });
        Stats {
            frames,
            fps: frames as f64 * 1000.0 / self.elapsed_ms,
            frame_ms,
            cpu_ms,
            gpu_ms,
        }
    }

    fn metrics(&self, stats: &Stats) -> String {
        let mut html = String::with_capacity(1100);
        let mut row = |name: std::fmt::Arguments<'_>, value: std::fmt::Arguments<'_>| {
            let _ = write!(
                html,
                "<div class=\"row\"><span>{name}</span><output>{value}</output></div>"
            );
        };
        if let Some(target) = self.targets.last() {
            // Backend names come from the runtime, never the browser's adapter description.
            let backend = target.backend.replace('&', "&amp;").replace('<', "&lt;");
            row(format_args!("Backend"), format_args!("{backend}"));
            row(
                format_args!("Canvas"),
                format_args!("{} × {} px", target.width, target.height),
            );
            if self.targets.len() > 1 {
                row(
                    format_args!("Target changes"),
                    format_args!("{}", self.targets.len() - 1),
                );
            }
        }
        row(
            format_args!("Frame intervals"),
            format_args!("{} in {:.2} s", stats.frames, self.elapsed_ms / 1000.0),
        );
        row(
            format_args!("Mean rate"),
            format_args!("{:.1} FPS", stats.fps),
        );
        if stats.gpu_ms.is_none() {
            row(format_args!("GPU timing"), format_args!("Unavailable"));
        } else {
            row(
                format_args!("GPU samples"),
                format_args!("{}", self.gpu_ms.len()),
            );
        }
        for (name, p) in [("Frame", &stats.frame_ms), ("CPU", &stats.cpu_ms)]
            .into_iter()
            .chain(stats.gpu_ms.as_ref().map(|p| ("GPU", p)))
        {
            for (rank, ms) in [(50, p.p50), (95, p.p95), (99, p.p99)] {
                row(format_args!("{name} p{rank}"), format_args!("{ms:.2} ms"));
            }
        }
        if self
            .targets
            .iter()
            .any(|target| target.backend == "WASM CPU")
        {
            html.push_str("<p class=\"hint\">CPU frames are progressive updates. One full image may span multiple updates.</p>");
        }
        if self.targets.len() > 1 {
            html.push_str("<p class=\"hint\">Latest target shown. JSON lists every change.</p>");
        }
        html
    }
}

impl Perf {
    pub fn start(&mut self) {
        self.active = Some(Capture::default());
    }

    pub(crate) fn gpu_sink(&self) -> Option<&crate::gpu::Sink> {
        self.active.as_ref().map(|capture| &capture.gpu)
    }

    pub fn running(&self) -> bool {
        self.active.is_some()
    }

    /// The next successful draw establishes a fresh time origin after a hidden
    /// tab, renderer loss or any other gap in the animation loop.
    pub fn suspend(&mut self) {
        if let Some(capture) = &mut self.active {
            capture.previous_ms = None;
        }
    }

    pub fn record(&mut self, now_ms: f64, cpu_ms: f64, w: u32, h: u32, backend: &str) {
        let Some(capture) = self.active.as_mut() else {
            return;
        };
        if !now_ms.is_finite() || !cpu_ms.is_finite() || cpu_ms < 0.0 || w == 0 || h == 0 {
            capture.previous_ms = None;
            return;
        }
        let Some(previous) = capture.previous_ms.replace(now_ms) else {
            return;
        };
        let dt = now_ms - previous;
        if dt <= 0.0 {
            return;
        }
        let samples = &mut capture.samples;
        if samples
            .targets
            .last()
            .is_none_or(|t| t.width != w || t.height != h || t.backend != backend)
        {
            samples.targets.push(Target {
                first_sample: samples.frame_ms.len(),
                backend: backend.to_owned(),
                width: w,
                height: h,
            });
        }
        samples.elapsed_ms += dt;
        samples.frame_ms.push(dt);
        samples.cpu_ms.push(cpu_ms);
        if let Some(ms) = capture.gpu.take() {
            samples.gpu_ms.push(ms);
        }

        if samples.elapsed_ms >= RUN_MS {
            let stats = samples.stats();
            self.last_complete = Some(Report {
                stats,
                samples: std::mem::take(samples),
            });
            self.active = None;
        } else if samples.elapsed_ms >= capture.next_update_ms {
            capture.next_update_ms = samples.elapsed_ms + UPDATE_MS;
            if let Some(metrics) = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|document| document.get_element_by_id("benchmark-live"))
            {
                metrics.set_inner_html(&samples.metrics(&samples.stats()));
            }
        }
    }

    pub fn html(&self) -> String {
        let mut html = String::from(
            "<section class=\"section\"><h2>Flight benchmark</h2>\
            <p class=\"hint\">Measure five seconds of camera motion. Keep this tab visible.</p>",
        );
        if let Some(capture) = &self.active {
            html.push_str("<button type=\"button\" class=\"button primary\" data-action=\"benchmark\" disabled>Measuring…</button>\
                </section><section class=\"section\"><h2>Live timing</h2><div id=\"benchmark-live\">");
            let samples = &capture.samples;
            if samples.frame_ms.is_empty() {
                html.push_str("<p class=\"hint\">Waiting for the first frame interval.</p>");
            } else {
                html.push_str(&samples.metrics(&samples.stats()));
            }
            html.push_str("</div>");
        } else {
            html.push_str("<button type=\"button\" class=\"button primary\" data-action=\"benchmark\">Run benchmark</button>");
            if let Some(report) = &self.last_complete {
                html.push_str("</section><section class=\"section\"><h2>Last run</h2>");
                html.push_str(&report.samples.metrics(&report.stats));
                html.push_str("<button type=\"button\" class=\"button\" data-action=\"json\">Export results as JSON</button>");
            }
        }
        html.push_str("<p class=\"hint\">Frame measures browser intervals. CPU covers the draw call. GPU samples span the ray map through final display shading when the browser provides timestamps. The slowest 1% of frames reach or exceed p99.</p></section>");
        html
    }
}
