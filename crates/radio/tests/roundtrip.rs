use horizon_radio::{
    array, imaging,
    model::{render, Atlas},
    oracle, Image, Observation, Settings, Source, Target,
};

// The evidence crosses a serialization boundary: neither camera nor generator
// seed is available to the inverse problem. The source is off the model grid.
#[test]
fn calibrated_visibilities_recover_an_unseen_camera() {
    let settings = Settings {
        source: Source {
            mass_solar: 4.22e6,
            spin: 0.39,
            inclination_deg: 53.5,
        },
        sigma: 0.02,
        seed: 5678,
        ..Settings::default()
    };
    let (_, measured) = array::observe(&settings).unwrap();
    let data = serde_json::to_vec(&measured).unwrap();
    let observation: Observation = serde_json::from_slice(&data).unwrap();
    let atlas = Atlas::new(include_bytes!("../data/kerr.bin")).unwrap();
    let posterior = oracle::fit(&observation, &atlas, 91, 256).unwrap();
    let fit = posterior.best;
    let truth = settings.source;
    assert!(
        (fit.mass_solar / truth.mass_solar - 1.).abs() < 0.12,
        "{fit:?}"
    );
    assert!((fit.spin - truth.spin).abs() < 0.18, "{fit:?}");
    assert!(
        (fit.inclination_deg - truth.inclination_deg).abs() < 8.,
        "{fit:?}"
    );
    assert!(
        (0.15..2.).contains(&posterior.reduced_chi2),
        "{}",
        posterior.reduced_chi2
    );
    let residual = imaging::residual_map(&observation, &posterior.residuals);
    let image = imaging::reconstruct(&observation, 80).unwrap();
    let peak = |map: &[f64]| map.iter().map(|x| x.abs()).fold(0., f64::max);
    assert!(peak(&residual.pixels) < 0.2 * peak(&image.dirty.pixels));
}

// Historical case 0099: starting from the coarse grid alone leaves the
// high-spin chains poorly mixed even after 1024 retained draws per chain.
#[test]
fn four_chains_mix_for_off_grid_high_spin_m87() {
    const DRAWS: usize = 1024;
    let settings = Settings {
        target: Target::M87,
        source: Source {
            mass_solar: 6.2e9,
            spin: 0.81,
            inclination_deg: 53.5,
        },
        frequency_ghz: 230.,
        hours: 8.,
        stations: 255,
        sigma: 0.02,
        seed: 52,
    };
    let (_, measured) = array::observe(&settings).unwrap();
    let data = serde_json::to_vec(&measured).unwrap();
    let observation: Observation = serde_json::from_slice(&data).unwrap();
    let atlas = Atlas::new(include_bytes!("../data/kerr.bin")).unwrap();
    let posterior = oracle::fit(&observation, &atlas, 2027, DRAWS).unwrap();

    assert_eq!(posterior.samples.len(), 4 * DRAWS);
    assert!(
        posterior.converged && posterior.r_hat.iter().all(|&r| r <= 1.05),
        "R-hat {:?}, acceptance {}",
        posterior.r_hat,
        posterior.acceptance
    );

    // Require recovery and a resolved spread, not coverage of this noise draw.
    let truth = settings.source;
    let mass = truth.mass_solar;
    for (name, interval, expected, tolerance, widths) in [
        (
            "mass",
            posterior.mass_solar,
            mass,
            0.05 * mass,
            0.01 * mass..0.06 * mass,
        ),
        ("spin", posterior.spin, truth.spin, 0.03, 0.005..0.05),
        (
            "inclination",
            posterior.inclination_deg,
            truth.inclination_deg,
            1.5,
            0.2..2.,
        ),
    ] {
        assert!(
            (interval.median - expected).abs() < tolerance,
            "{name}: {interval:?}, expected {expected} ± {tolerance}"
        );
        assert!(
            widths.contains(&(interval.high - interval.low)),
            "{name}: {interval:?}, expected P84 - P16 in {widths:?}"
        );
    }
}

#[test]
fn fourier_atlas_matches_direct_rays_at_both_distances() {
    let atlas = Atlas::new(include_bytes!("../data/kerr.bin")).unwrap();
    for target in [Target::Sgra, Target::M87] {
        let settings = Settings {
            target,
            source: Source {
                mass_solar: target.mass_scale() * 1.21,
                spin: -0.3,
                inclination_deg: 50.,
            },
            frequency_ghz: 345.,
            ..Settings::default()
        };
        let (image, observation) = array::observe(&settings).unwrap();
        for row in &observation.samples {
            let [a, b] = array::visibility(&image, row.u, row.v);
            let [c, d] = atlas.predict(target, settings.source, row.u, row.v);
            let delta = (a - c).hypot(b - d);
            assert!(
                delta < oracle::MODEL_SIGMA,
                "{row:?}: {delta} Jy at {}",
                target.name()
            );
        }
    }
}

fn check_noiseless_track(
    atlas: &Atlas<'_>,
    track: &Observation,
    source: Source,
    image: &Image,
    rms_limit: f64,
) {
    let target = track.target;
    let error_sq = |u: f64, v: f64| {
        let [re, im] = array::visibility(image, u, v);
        let [x, y] = atlas.predict(target, source, u, v);
        let [rx, ry] = atlas.predict(target, source, -u, -v);
        let defect = (x - rx).hypot(y + ry);
        assert!(
            defect < 1e-12,
            "{target:?} {source:?} ({u}, {v}) Gλ: conjugation error {defect} Jy"
        );
        (re - x).powi(2) + (im - y).powi(2)
    };

    // Neither the noisy quadratures nor a second copy of each baseline enter the RMS.
    let power: f64 = track.samples.iter().map(|s| error_sq(s.u, s.v)).sum();
    let rms = (power / (2 * track.samples.len()) as f64).sqrt();
    assert!(
        rms < rms_limit,
        "{target:?} {source:?}: RMS {rms} Jy per quadrature, expected < {rms_limit}"
    );

    // Probe the unit flux and band edge separately, without diluting the track error.
    for (u, v, limit) in [
        (0., 0., 1e-4),
        (15., 0., 0.01),
        (0., 15., 0.01),
        (-9., 12., 0.01),
    ] {
        let delta = error_sq(u, v).sqrt();
        assert!(
            delta < limit,
            "{target:?} {source:?} ({u}, {v}) Gλ: |ΔV| {delta} Jy, expected < {limit}"
        );
    }
}

#[test]
fn off_grid_spin_resolves_curvature_in_noiseless_visibilities() {
    const INTERIOR_RMS: f64 = 0.002;
    let atlas = Atlas::new(include_bytes!("../data/kerr.bin")).unwrap();
    for (target, mass_solar) in [(Target::Sgra, 4.22e6), (Target::M87, 6.2e9)] {
        // An inclination node isolates the spin interpolation from angular error.
        // Observe once per target: the projected baselines do not depend on the disk.
        let source = Source {
            mass_solar,
            spin: 0.39,
            inclination_deg: 51.,
        };
        let (image, track) = array::observe(&Settings {
            target,
            source,
            frequency_ghz: 230.,
            ..Settings::default()
        })
        .unwrap();
        track.validate().unwrap();
        check_noiseless_track(&atlas, &track, source, &image, INTERIOR_RMS);

        let scale = target.mass_scale();
        for (mass_solar, spin, inclination_deg, limit) in [
            (mass_solar, 0.45, 51., 0.001),
            (mass_solar, -0.38, 37.5, INTERIOR_RMS),
            (mass_solar, 0.39, 53.5, INTERIOR_RMS),
            (mass_solar, 0.585, 62.4, INTERIOR_RMS),
            (mass_solar, 0.6075, 63.2, INTERIOR_RMS),
            // At the prior corners, even nodal images can have larger Fourier errors.
            (0.7 * scale, -0.9, 15., 0.005),
            (1.3 * scale, 0.9, 85., 0.005),
        ] {
            let source = Source {
                mass_solar,
                spin,
                inclination_deg,
            };
            check_noiseless_track(&atlas, &track, source, &render(target, source), limit);
        }
    }
}

#[test]
fn atlas_is_continuous_across_spin_and_inclination_seams() {
    let atlas = Atlas::new(include_bytes!("../data/kerr.bin")).unwrap();
    for target in [Target::Sgra, Target::M87] {
        let predict = |spin, inclination_deg| {
            let source = Source {
                mass_solar: target.mass_scale(),
                spin,
                inclination_deg,
            };
            atlas.predict(target, source, -4.25, 3.5)
        };
        // Approach each knot from both sides; the slopes need not agree.
        for (spin, angle) in [
            (-0.75, 37.5),
            (0.45, 53.5),
            (0.6, 62.4),
            (0.6, 63.),
            (0.585, 63.),
            (0.675, 63.2),
            (0.825, 83.5),
        ] {
            let [re, im] = predict(spin, angle);
            for (a, i) in [
                (spin - 1e-9, angle),
                (spin + 1e-9, angle),
                (spin, angle - 1e-7),
                (spin, angle + 1e-7),
            ] {
                let [x, y] = predict(a, i);
                let jump = (re - x).hypot(im - y);
                assert!(
                    jump < 1e-7,
                    "{target:?} ({spin}, {angle}°) to ({a}, {i}°): jump {jump} Jy"
                );
            }
        }
    }
}
