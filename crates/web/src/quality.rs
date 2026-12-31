//! Source pixel budgets, independent of the browser and GPU APIs.

#[derive(Clone, Copy)]
pub(crate) enum Device {
    Desktop,
    Touch,
    Software,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Viewport {
    pub width: u32,
    pub height: u32,
    pub dpr: f64,
    pub max_dimension: u32,
}

impl Viewport {
    fn area(self) -> f64 {
        f64::from(self.width) * f64::from(self.height)
    }

    fn target(self, density: f64, cap: f64) -> f64 {
        let longest = f64::from(self.width.max(self.height));
        let scale = self
            .dpr
            .max(density)
            .min(f64::from(self.max_dimension) / longest);
        (self.area() * scale * scale).min(cap)
    }

    fn fit(self, pixels: f64) -> (u32, u32) {
        let scale = (pixels / self.area()).sqrt();
        let size = |n| (f64::from(n) * scale).round().max(1.0) as u32;
        (size(self.width), size(self.height))
    }

    pub(crate) fn cpu_size(self, quality: usize) -> (u32, u32) {
        self.fit(self.target(1.0, [140_000., 340_000., 680_000.][quality]))
    }

    pub(crate) fn cpu_still_size(self, quality: usize) -> (u32, u32) {
        let density = [1.0, 1.25, 1.5][quality];
        let cap = [1_000_000., 1920. * 1080., 2560. * 1440.][quality];
        self.fit(self.target(density, cap))
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Probe,
    Motion,
    Playback,
    Paused,
}

// Learn an absolute throughput ceiling, not a multiplier on an already
// downscaled image. A smaller viewport can use all of its pixels immediately.
#[derive(Default)]
struct Budget {
    ceiling: Option<f64>,
    raise_after: f64,
}

#[derive(Default)]
struct Window {
    elapsed: f64,
    longest: f64,
    short_intervals: u32,
    samples: u32,
}

impl Window {
    fn record(&mut self, budget: &mut Budget, now: f64, dt: f64, pixels: f64) {
        // A cold pipeline or a new target can stall a single submission.
        // Exclude the worst interval from both the observation time and mean;
        // repeated slow submissions still count, however long they take.
        self.elapsed += dt;
        self.longest = self.longest.max(dt);
        self.short_intervals += u32::from(dt < 18.0);
        self.samples += 1;
        let elapsed = self.elapsed - self.longest;
        if elapsed < 550.0 || self.samples < 5 {
            return;
        }
        let mean = elapsed / f64::from(self.samples - 1);
        // A steady 30 Hz display alone is not evidence of overload. Demand
        // sustained headroom before probing upward, especially after a miss.
        let skipping_vsync = self.short_intervals >= 3 && mean > 19.0;
        if mean > 35.0 || skipping_vsync {
            let factor = if mean > 70.0 {
                0.5
            } else if mean > 23.0 {
                0.74
            } else {
                0.86
            };
            budget.ceiling = Some(pixels * factor);
            budget.raise_after = now + 5_000.0;
        } else if elapsed < 2_400.0 {
            return;
        } else if mean < 19.0 && now >= budget.raise_after {
            budget.ceiling = budget.ceiling.map(|limit| limit.max(pixels * 1.28));
        }
        *self = Self::default();
    }
}

const SETTLE_MS: f64 = 120.0;

pub(crate) struct Scaler {
    device: Device,
    phase: Option<Phase>,
    viewport: Option<Viewport>,
    resize_start: Option<f64>,
    measured: bool,
    pub last_ms: f64,
    changed_at: Option<f64>,
    pixels: f64,
    window: Window,
    motion: Budget,
    playback: Budget,
}

impl Scaler {
    pub(crate) fn new(device: Device) -> Self {
        Self {
            device,
            phase: None,
            viewport: None,
            resize_start: None,
            measured: false,
            last_ms: 0.0,
            changed_at: None,
            pixels: 0.0,
            window: Window::default(),
            motion: Budget::default(),
            playback: Budget::default(),
        }
    }

    pub(crate) fn refining(&self) -> bool {
        matches!(self.phase, Some(Phase::Motion | Phase::Probe))
    }

    // Only consecutive layout frames can share an old preview. Commit on
    // the first stable RAF, and periodically even during a continuous resize.
    pub(crate) fn coalescing(&self) -> bool {
        self.resize_start.is_some_and(|start| start < self.last_ms)
    }

    // The requested draw was cached, skipped or accumulating a static sky.
    // Its interval isn't representative of either motion or playback.
    pub(crate) fn unmeasured(&mut self) {
        self.measured = false;
    }

    // A paused motion preview is worth accumulating only if its exact
    // integer grid survives the transition. Compare the capped sizes, not DPR.
    pub(crate) fn settle_at(&self, quality: usize, size: (u32, u32)) -> Option<f64> {
        if !self.refining() {
            return None;
        }
        let deadline = self.changed_at? + SETTLE_MS;
        let view = self.viewport?;
        let still = view.fit(self.target(view, quality, Phase::Paused));
        (size != still).then_some(deadline)
    }

    pub(crate) fn size(
        &mut self,
        view: Viewport,
        quality: usize,
        now: f64,
        changed: bool,
        playing: bool,
    ) -> (u32, u32) {
        let dt = now - self.last_ms;
        let previous_view = self.viewport.replace(view).filter(|old| *old != view);
        let resized = previous_view.is_some();
        self.resize_start = previous_view.map(|old| {
            self.resize_start
                .filter(|&start| now - start < SETTLE_MS && old.max_dimension == view.max_dimension)
                .unwrap_or(now)
        });
        if resized {
            self.changed_at = None;
        }
        let changed = changed && !resized;
        let previous_change = self.measured && self.changed_at == Some(self.last_ms);
        let recent = self.changed_at.is_some_and(|t| now - t < SETTLE_MS);
        // One nudge, a preset or a layout change needn't reallocate two sets
        // of targets. Switch on sustained input, including slow consecutive
        // submissions. Leave a large paused High map immediately on motion.
        let moving = (changed
            && (recent
                || (previous_change && dt < 2_000.0)
                || self.pixels > 4_100_000.
                || matches!(self.device, Device::Software)))
            || (recent && self.phase == Some(Phase::Motion));
        let phase = if self.phase.is_none() && matches!(self.device, Device::Software) {
            Phase::Probe
        } else if moving {
            Phase::Motion
        } else if playing {
            Phase::Playback
        } else {
            Phase::Paused
        };

        // The RAF interval measures the PREVIOUS submission. Never charge a
        // cached relight, a resize/settle frame, or tab suspension to a pan.
        if !self.measured
            || resized
            || self.phase != Some(phase)
            || !(0.0..=2_000.0).contains(&dt)
            || (phase == Phase::Playback && changed)
        {
            self.window = Window::default();
        } else if phase == Phase::Motion && previous_change {
            self.window.record(&mut self.motion, now, dt, self.pixels);
        } else if phase == Phase::Playback && !previous_change {
            self.window.record(&mut self.playback, now, dt, self.pixels);
        }
        self.measured = !resized;
        self.phase = Some(phase);
        self.last_ms = now;
        if changed {
            self.changed_at = Some(now);
        }
        self.pixels = self.target(view, quality, phase);
        view.fit(self.pixels)
    }

    fn target(&self, view: Viewport, quality: usize, phase: Phase) -> f64 {
        let css = view.area();
        let (cap, floor): (f64, f64) = match (self.device, phase) {
            (_, Phase::Probe) => (16_000., 0.),
            (Device::Software, Phase::Motion) => ([32_000., 56_000., 84_000.][quality], 16_000.),
            (Device::Software, Phase::Playback) => (
                [80_000., 196_000., 320_000.][quality],
                (css * 0.4).min([48_000., 128_000., 180_000.][quality]),
            ),
            (Device::Software, Phase::Paused) => ([180_000., 420_000., 800_000.][quality], 0.),
            (Device::Touch, Phase::Motion) => (
                [420_000., 820_000., 1_250_000.][quality],
                (css * 0.5).min(220_000.),
            ),
            (Device::Touch, _) => (
                [800_000., 1_500_000., 2_250_000.][quality],
                css.min(400_000.),
            ),
            (Device::Desktop, Phase::Motion) => (
                [900_000., 1_800_000., 2_800_000.][quality],
                (css * 0.64).min(540_000.),
            ),
            (Device::Desktop, Phase::Paused) if quality == 2 => (3840.0 * 2160.0, 0.),
            (Device::Desktop, _) => (
                [1_500_000., 2_900_000., 4_100_000.][quality],
                (css * 0.81).min(950_000.),
            ),
        };
        let (density, ceiling) = match phase {
            Phase::Probe => (1.0, None),
            Phase::Motion => ([1.0, 1.1, 1.25][quality], self.motion.ceiling),
            Phase::Playback => ([1.0, 1.5, 1.75][quality], self.playback.ceiling),
            Phase::Paused => ([1.0, 1.5, 2.0][quality], None),
        };
        view.target(density, cap.min(ceiling.unwrap_or(cap).max(floor)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAGE: Viewport = Viewport {
        width: 1100,
        height: 780,
        dpr: 1.0,
        max_dimension: 8192,
    };

    #[test]
    fn isolated_nudges_keep_targets_and_playback_settles_at_full_density() {
        let mut s = Scaler::new(Device::Desktop);
        let steady = s.size(STAGE, 1, 0., false, true);
        assert_eq!(steady, (1650, 1170));
        assert_eq!(s.size(STAGE, 1, 16., true, true), steady);
        let moving = s.size(STAGE, 1, 32., true, true);
        assert!(moving.0 >= STAGE.width && moving.0 < steady.0);
        assert_eq!(s.size(STAGE, 1, 100., false, true), moving);
        assert_eq!(s.size(STAGE, 1, 153., false, true), steady);
        assert!(!s.refining());
    }

    #[test]
    fn slow_transfer_learns_without_poisoning_relights_or_pause() {
        let mut s = Scaler::new(Device::Desktop);
        let steady = s.size(STAGE, 1, 0., false, true);
        let mut slow = steady;
        for n in 1..=30 {
            slow = s.size(STAGE, 1, 50. * f64::from(n), true, true);
        }
        assert!(slow.0 < STAGE.width);
        assert_eq!(s.size(STAGE, 1, 1700., false, true), steady);
        s.size(STAGE, 1, 1800., true, true);
        assert_eq!(s.size(STAGE, 1, 1816., true, true), slow);
        assert_eq!(s.size(STAGE, 1, 2000., false, false), steady);
    }

    #[test]
    fn playback_pressure_recovers_without_throttling_the_camera() {
        let mut s = Scaler::new(Device::Desktop);
        let steady = s.size(STAGE, 1, 0., false, true);
        let mut reduced = steady;
        for n in 1..=30 {
            reduced = s.size(STAGE, 1, 50. * f64::from(n), false, true);
        }
        assert!(reduced.0 < steady.0);
        s.size(STAGE, 1, 1600., true, true);
        assert_eq!(s.size(STAGE, 1, 1616., true, true), (1210, 858));
        assert_eq!(s.size(STAGE, 1, 1800., false, false), steady);
        let mut restored = reduced;
        for n in 1..=900 {
            restored = s.size(STAGE, 1, 1800. + 16. * f64::from(n), false, true);
        }
        assert_eq!(restored, steady);
    }

    #[test]
    fn cold_submission_and_resize_stalls_do_not_reduce_playback_density() {
        let mut s = Scaler::new(Device::Desktop);
        let mut now = 0.;
        let wider = Viewport {
            width: 1250,
            ..STAGE
        };
        for (view, stall) in [(STAGE, 0), (wider, 2)] {
            let resized = now > 0.;
            let expected = (view.width * 3 / 2, view.height * 3 / 2);
            assert_eq!(s.size(view, 1, now, resized, true), expected);
            for n in 0..90 {
                // Compilation can block on a later submission, too.
                now += if n == stall { 1_500. } else { 1000. / 60. };
                assert_eq!(s.size(view, 1, now, false, true), expected);
            }
            now += 16.;
        }
    }

    #[test]
    fn continuous_layout_changes_never_train_the_camera_or_playback() {
        for dpr_only in [false, true] {
            let mut s = Scaler::new(Device::Desktop);
            s.size(STAGE, 1, 0., false, true);
            let mut view = STAGE;
            for n in 1..=30 {
                if dpr_only {
                    view.dpr = 1.5 + f64::from(n) / 100.;
                } else {
                    view.width += 1;
                }
                s.size(view, 1, f64::from(n) * 40., !dpr_only, true);
                if n == 2 {
                    assert!(s.coalescing());
                }
            }
            let mut fresh = Scaler::new(Device::Desktop);
            for (now, changed) in [(1400., false), (1416., true), (1432., true)] {
                assert_eq!(
                    s.size(view, 1, now, changed, true),
                    fresh.size(view, 1, now, changed, true)
                );
                assert!(!s.coalescing());
            }
        }
        // At exactly the same cadence real camera motion should back off.
        let mut pan = Scaler::new(Device::Desktop);
        pan.size(STAGE, 1, 0., false, true);
        for n in 1..=30 {
            pan.size(STAGE, 1, f64::from(n) * 40., true, true);
        }
        assert!(pan.size(STAGE, 1, 1240., true, true).0 < STAGE.width);
    }

    #[test]
    fn idle_ticks_dont_throttle_or_restore_relight_density() {
        let mut s = Scaler::new(Device::Desktop);
        let full = s.size(STAGE, 1, 0., false, true);
        for n in 1..=30 {
            s.unmeasured();
            assert_eq!(s.size(STAGE, 1, 40. * f64::from(n), false, true), full);
        }
        let mut reduced = full;
        for n in 31..=60 {
            reduced = s.size(STAGE, 1, 40. * f64::from(n), false, true);
        }
        assert!(reduced.0 < full.0);
        for n in 1..=480 {
            s.unmeasured();
            assert_eq!(
                s.size(STAGE, 1, 2400. + 16. * f64::from(n), false, true),
                reduced
            );
        }
    }

    #[test]
    fn defer_only_jitter_that_would_be_discarded_on_settle() {
        for quality in [0, 1] {
            let mut s = Scaler::new(Device::Desktop);
            let full = s.size(STAGE, quality, 0., false, false);
            s.size(STAGE, quality, 16., true, false);
            let moving = s.size(STAGE, quality, 32., true, false);
            let quiet = s.size(STAGE, quality, 48., false, false);
            assert_eq!(quiet, moving);
            assert_eq!(s.settle_at(quality, quiet), (quality == 1).then_some(152.));
            assert_eq!(s.size(STAGE, quality, 152., false, false), full);
            assert_eq!(s.settle_at(quality, full), None);
        }
    }

    #[test]
    fn cpu_stills_reach_display_density_without_unbounded_ray_counts() {
        let hd = Viewport {
            width: 1920,
            height: 1080,
            ..STAGE
        };
        assert_eq!(hd.cpu_still_size(1), (1920, 1080));
        assert!(hd.cpu_size(1).0 < hd.width);
        let retina = Viewport { dpr: 3., ..hd };
        for quality in 0..=2 {
            let (w, h) = retina.cpu_still_size(quality);
            assert!(w > retina.cpu_size(quality).0);
            assert!(w * h <= 2560 * 1440);
        }
    }

    #[test]
    fn repeated_missed_vsyncs_reduce_playback_but_not_still_resolution() {
        let mut s = Scaler::new(Device::Desktop);
        let full = s.size(STAGE, 1, 0., false, true);
        let mut playing = full;
        let mut now = 0.;
        for n in 1..=32 {
            now += if n % 3 == 0 { 1000. / 30. } else { 1000. / 60. };
            playing = s.size(STAGE, 1, now, false, true);
        }
        assert!(playing.0 < full.0);
        assert_eq!(s.size(STAGE, 1, now + 20., false, false), full);
    }

    #[test]
    fn fixed_refresh_and_background_gaps_do_not_ratchet_down() {
        let mut s = Scaler::new(Device::Desktop);
        let steady = s.size(STAGE, 1, 0., false, true);
        for n in 1..=240 {
            let now = f64::from(n) * (1000. / 30.) + if n >= 12 { 60_000. } else { 0. };
            assert_eq!(s.size(STAGE, 1, now, false, true), steady);
        }
    }

    #[test]
    fn dpr_device_limits_and_software_probe_are_real_source_sizes() {
        let mut desktop = Scaler::new(Device::Desktop);
        let view = Viewport {
            width: 1920,
            height: 1080,
            dpr: 3.,
            ..STAGE
        };
        assert_eq!(desktop.size(view, 2, 0., false, false), (3840, 2160));
        let narrow = Viewport {
            width: 320,
            height: 640,
            max_dimension: 1536,
            ..view
        };
        let mut touch = Scaler::new(Device::Touch);
        assert_eq!(touch.size(narrow, 1, 0., false, true), (768, 1536));
        let mut software = Scaler::new(Device::Software);
        let probe = software.size(view, 1, 0., false, false);
        assert!(software.refining());
        let paused = software.size(view, 1, 50., false, false);
        assert!(probe.0 < paused.0 && paused.0 < view.width);
        assert!(!software.refining());
        assert_eq!(
            Viewport {
                width: 1,
                height: 1,
                ..STAGE
            }
            .cpu_size(0),
            (1, 1)
        );
    }
}
