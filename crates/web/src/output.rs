mod download;

pub use download::perform;
pub(crate) use download::{cancel_render, download};
use serde::Serialize;
use std::fmt::{self, Write};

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
    scratch: Vec<f64>,
    shown_targets: usize,
    shown_gpu_samples: usize,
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
    fn stats(&self, scratch: &mut Vec<f64>) -> Stats {
        let mut percentiles = |values: &[f64]| {
            scratch.clear();
            scratch.extend_from_slice(values);
            Percentiles::sorted(scratch)
        };
        let frames = self.frame_ms.len();
        Stats {
            frames,
            fps: frames as f64 * 1000.0 / self.elapsed_ms,
            frame_ms: percentiles(&self.frame_ms),
            cpu_ms: percentiles(&self.cpu_ms),
            gpu_ms: (!self.gpu_ms.is_empty()).then(|| percentiles(&self.gpu_ms)),
        }
    }

    // Mount and refresh use the same snapshot, including when the panel is
    // reopened during a run. Timestamp queries can return less often than draws.
    fn live_rows(
        &self,
        stats: &Stats,
        targets_changed: bool,
        gpu_changed: bool,
        mut emit: impl FnMut(&str, &str, fmt::Arguments<'_>),
    ) {
        emit(
            "benchmark-count",
            "Frame intervals",
            format_args!("{} in {:.2} s", stats.frames, self.elapsed_ms / 1000.0),
        );
        emit(
            "benchmark-rate",
            "Mean rate",
            format_args!("{:.1} updates/s", stats.fps),
        );
        if targets_changed {
            let t = self.targets.last().unwrap();
            emit(
                "benchmark-backend",
                "Backend",
                format_args!("{}", t.backend),
            );
            emit(
                "benchmark-canvas",
                "Canvas",
                format_args!("{} × {} px", t.width, t.height),
            );
            emit(
                "benchmark-changes",
                "Target changes",
                format_args!("{}", self.targets.len() - 1),
            );
        }
        if gpu_changed {
            emit(
                "benchmark-gpu-count",
                "GPU samples",
                format_args!("{}", self.gpu_ms.len()),
            );
        }
        emit(
            "benchmark-frame",
            "Frame",
            format_args!("{}", stats.frame_ms),
        );
        emit("benchmark-cpu", "CPU", format_args!("{}", stats.cpu_ms));
        if gpu_changed {
            if let Some(p) = &stats.gpu_ms {
                emit("benchmark-gpu", "GPU", format_args!("{p}"));
            } else {
                emit("benchmark-gpu", "GPU", format_args!("—"));
            }
        }
    }

    fn write_live(&self, html: &mut String, stats: &Stats) {
        self.live_rows(stats, true, true, |id, label, value| {
            if id == "benchmark-frame" {
                html.push_str("<h3>p50 / p95 / p99 (ms)</h3>");
            }
            write!(
                html,
                "<div class='row'><span>{label}</span>\
                <output id='{id}' aria-live='off'>{value}</output></div>"
            )
            .unwrap();
        });
    }

    fn targets(&self, html: &mut String) {
        let Some(target) = self.targets.last() else {
            return;
        };
        // Names are fixed runtime labels, never adapter descriptions.
        let backend = target.backend.replace('&', "&amp;").replace('<', "&lt;");
        row(html, "Backend", format_args!("{backend}"));
        row(
            html,
            "Canvas",
            format_args!("{} × {} px", target.width, target.height),
        );
        if self.targets.len() > 1 {
            row(html, "Target changes", self.targets.len() - 1);
            html.push_str(
                "<details><summary>Target history</summary>\
                <p class='hint'>Each row starts at the indicated interval.</p>",
            );
            for t in &self.targets {
                let name = t.backend.replace('&', "&amp;").replace('<', "&lt;");
                row(
                    html,
                    format_args!("#{}", t.first_sample + 1),
                    format_args!("{name} · {} × {} px", t.width, t.height),
                );
            }
            html.push_str("</details>");
        }
    }
}

impl fmt::Display for Percentiles {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (prefix, ms) in [("", self.p50), (" / ", self.p95), (" / ", self.p99)] {
            if ms > 0.0 && ms < 0.005 {
                write!(f, "{prefix}{ms:.2e}")?;
            } else {
                write!(f, "{prefix}{ms:.2}")?;
            }
        }
        Ok(())
    }
}

fn row(html: &mut String, name: impl fmt::Display, value: impl fmt::Display) {
    write!(
        html,
        "<div class='row'><span>{name}</span><output>{value}</output></div>"
    )
    .unwrap();
}

impl Report {
    fn write(&self, html: &mut String) {
        let Self { samples, stats } = self;
        html.reserve(2300 + stats.frames * 14);
        row(
            html,
            "Frame intervals",
            format_args!("{} in {:.2} s", stats.frames, samples.elapsed_ms / 1000.0),
        );
        row(
            html,
            "Mean rate",
            format_args!("{} updates/s", crate::plots::measured(stats.fps, 1)),
        );
        self.chart(html);
        for (name, p) in [("Frame", &stats.frame_ms), ("CPU", &stats.cpu_ms)]
            .into_iter()
            .chain(stats.gpu_ms.as_ref().map(|p| ("GPU", p)))
        {
            for (rank, ms) in [(50, p.p50), (95, p.p95), (99, p.p99)] {
                row(
                    html,
                    format_args!("{name} p{rank}"),
                    format_args!("{} ms", crate::plots::measured(ms, 2)),
                );
            }
        }
        if stats.gpu_ms.is_some() {
            row(html, "GPU samples", samples.gpu_ms.len());
        } else {
            row(html, "GPU timing", "Unavailable");
        }
        samples.targets(html);
    }

    fn chart(&self, html: &mut String) {
        let samples = &self.samples;
        let seconds = samples.elapsed_ms / 1000.0;
        let peak = samples.frame_ms.iter().copied().fold(0.0, f64::max);
        let step = (peak / 4.0).floor() + 1.0;
        row(html, "Longest interval", format_args!("{peak:.2} ms"));
        write!(html, "<figure><figcaption class='hint'>Frame interval (ms) by elapsed time</figcaption>\
            <svg class='benchmark-chart plot' viewBox='0 0 288 132' role='img' \
            aria-label='All {} update intervals in order over {seconds:.2} seconds. Median {:.2} ms, longest {peak:.2} ms.'>\
            <g fill='var(--muted)' font-size='13' text-anchor='end'>",
            self.stats.frames, self.stats.frame_ms.p50).unwrap();
        for tick in 0..=4 {
            let y = 104 - tick * 23;
            write!(
                html,
                "<path d='M48 {y}H280' stroke='var(--control)'/>\
                <text x='41' y='{}'>{:.0}</text>",
                y + 4,
                f64::from(tick) * step
            )
            .unwrap();
        }
        write!(
            html,
            "<text x='48' y='125' text-anchor='start'>0 s</text>\
            <text x='164' y='125' text-anchor='middle'>{:.2} s</text>\
            <text x='280' y='125'>{seconds:.2} s</text></g>\
            <path fill='none' stroke='var(--accent)' stroke-width='1.6' d='",
            seconds / 2.0
        )
        .unwrap();

        // A horizontal segment spans the actual duration of its interval.
        // Absolute endpoints keep rounding error from accumulating across the run.
        let mut elapsed = 0.0;
        let x = |ms: f64| 48.0 + 232.0 * ms / samples.elapsed_ms;
        for (i, &ms) in samples.frame_ms.iter().enumerate() {
            let y = 104.0 - 23.0 * ms / step;
            elapsed += ms;
            let start = if i == 0 { "M48 " } else { "V" };
            write!(html, "{start}{y:.2}H{:.2}", x(elapsed)).unwrap();
        }
        html.push_str("'/>");
        if samples.targets.len() > 1 {
            html.push_str("<path stroke='var(--ink)' stroke-width='1.5' d='");
            let mut first = 0;
            let mut time = 0.0;
            for t in &samples.targets[1..] {
                time += samples.frame_ms[first..t.first_sample].iter().sum::<f64>();
                first = t.first_sample;
                write!(html, "M{:.2} 102v7", x(time)).unwrap();
            }
            html.push_str("'/>");
        }
        html.push_str("</svg></figure>");
        if samples.targets.len() > 1 {
            html.push_str("<p class='hint'>Ticks mark changes in canvas size or backend. The final target is listed below.</p>");
        }
    }
}

impl Capture {
    // Only touch the changing readouts. The progress element stays mounted,
    // and a backend without timestamps never incurs GPU formatting or DOM work.
    fn refresh(&mut self) {
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let Some(meter) = doc.get_element_by_id("benchmark-progress") else {
            return;
        };
        let samples = &self.samples;
        let _ = meter.set_attribute("value", &samples.elapsed_ms.to_string());
        let stats = samples.stats(&mut self.scratch);
        if self.shown_targets == 0 {
            let Some(readings) = doc.get_element_by_id("benchmark-readings") else {
                return;
            };
            let mut html = String::with_capacity(1100);
            samples.write_live(&mut html, &stats);
            readings.set_inner_html(&html);
        } else {
            samples.live_rows(
                &stats,
                self.shown_targets != samples.targets.len(),
                self.shown_gpu_samples != samples.gpu_ms.len(),
                |id, _, value| {
                    if let Some(node) = doc.get_element_by_id(id) {
                        node.set_text_content(Some(&value.to_string()));
                    }
                },
            );
        }
        self.shown_targets = samples.targets.len();
        self.shown_gpu_samples = samples.gpu_ms.len();
    }
}

impl Perf {
    pub fn start(&mut self) {
        self.active = Some(Capture::default());
    }

    pub(crate) fn cancel(&mut self) {
        self.active = None;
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
            let stats = samples.stats(&mut capture.scratch);
            self.last_complete = Some(Report {
                stats,
                samples: std::mem::take(samples),
            });
            self.active = None;
        } else if samples.elapsed_ms >= capture.next_update_ms {
            capture.next_update_ms = samples.elapsed_ms + UPDATE_MS;
            capture.refresh();
        }
    }

    pub fn html(&self) -> String {
        let mut html = String::from(
            "<section class='section'><h2>Flight benchmark</h2>\
            <p class='hint'>Measure five seconds of camera motion. Timing pauses when this tab is hidden.</p>",
        );
        if let Some(capture) = &self.active {
            write!(html, "<div class='group'>\
                <button type='button' class='button primary' data-action='benchmark' disabled>Measuring…</button>\
                <button type='button' class='button' data-action='play'>Cancel run</button></div>\
                </section><section class='section' id='benchmark-live'><h2>Live timing</h2>\
                <progress id='benchmark-progress' max='{RUN_MS}' value='{}' aria-label='Measured time in milliseconds'></progress>\
                <div id='benchmark-readings'>",
                capture.samples.elapsed_ms).unwrap();
            let samples = &capture.samples;
            if samples.frame_ms.is_empty() {
                html.push_str("<p class='hint'>Waiting for the first update interval.</p>");
            } else {
                samples.write_live(&mut html, &samples.stats(&mut Vec::new()));
            }
            html.push_str("</div>");
        } else {
            html.push_str("<button type='button' class='button primary' data-action='benchmark'>Run benchmark</button>");
            if let Some(report) = &self.last_complete {
                html.push_str("</section><section class='section'><h2>Last run</h2>");
                report.write(&mut html);
                html.push_str("<p class='hint'>JSON includes every measured interval in order, without smoothing or trimming.</p>\
                    <button type='button' class='button' data-action='json'>Export results as JSON</button>");
            }
        }
        html.push_str("<p class='hint'>Frame time is the interval between render updates. The rate counts GPU submissions or progressive CPU steps, not completed images.</p>\
            <p class='hint'>CPU measures the draw call. GPU timestamps, when available, span ray mapping through display shading. At least 99% of samples are at or below p99.</p></section>");
        html
    }
}
