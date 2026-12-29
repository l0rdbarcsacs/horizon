//! M87*, 2017-04-11 high band (229.0707 GHz), EHT Collaboration 2019-D01-01.
//! PDDL data: https://github.com/eventhorizontelescope/2019-D01-01
//! The phase origin and total flux of this release are NOT those of the
//! synthetic camera. Only compare normalized amplitudes, never fit phases.
use crate::{array, model, Source, Target};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Bin {
    pub baseline: f64,
    pub measured: f64,
    pub model: f64,
    pub count: usize,
}

/// Arithmetic means by baseline length, each series divided by its shortest
/// bin. Evaluate the model at each UV cell's centroid *before* radial binning
/// to preserve the measured array's anisotropic sampling of a tilted disk.
pub fn comparison(mut source: Source) -> Vec<Bin> {
    let target = Target::M87;
    if !(0.7..=1.3).contains(&(source.mass_solar / target.mass_scale())) {
        source.mass_solar = target.mass_scale();
    }
    let image = model::render(target, source);
    let mut bins = [Bin::default(); 34];
    for row in include_str!("../data/m87.csv").lines().skip(1) {
        let mut values = row.split(',');
        let index: usize = values.next().unwrap().parse().unwrap();
        let u: f64 = values.next().unwrap().parse().unwrap();
        let v: f64 = values.next().unwrap().parse().unwrap();
        let amplitude: f64 = values.next().unwrap().parse().unwrap();
        let count: usize = values.next().unwrap().parse().unwrap();
        let [re, im] = array::visibility(&image, u, v);
        let bin = &mut bins[index];
        bin.baseline += u.hypot(v) * count as f64;
        bin.measured += amplitude;
        bin.model += re.hypot(im) * count as f64;
        bin.count += count;
    }
    let short = bins[0];
    bins.into_iter()
        .filter(|b| b.count > 0)
        .map(|mut b| {
            let ratio = short.count as f64 / b.count as f64;
            b.baseline /= b.count as f64;
            b.measured *= ratio / short.measured;
            b.model *= ratio / short.model;
            b
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparison_keeps_the_measured_null_and_lobe_at_their_observed_baselines() {
        let bins = comparison(Source {
            mass_solar: 6.5e9,
            spin: 0.3,
            inclination_deg: 17.0,
        });
        assert_eq!(bins.iter().map(|bin| bin.count).sum::<usize>(), 8058);
        assert!(bins.windows(2).all(|p| p[1].baseline > p[0].baseline));
        assert!(bins.iter().all(|b| b.model.is_finite()));
        let mean = |start: f64| {
            let values = bins
                .iter()
                .filter(|b| (start..start + 0.5).contains(&b.baseline));
            let (total, weight) = values.fold((0., 0), |(s, n), b| {
                (s + b.measured * b.count as f64, n + b.count)
            });
            total / weight as f64
        };
        assert!((mean(3.5) - 0.0566).abs() < 0.001);
        assert!(mean(5.) > 1.6 * mean(3.5));
    }
}
