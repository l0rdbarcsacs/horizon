use horizon_radio::{array, imaging, model::Atlas, oracle, Observation, Settings, Source, Target};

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
