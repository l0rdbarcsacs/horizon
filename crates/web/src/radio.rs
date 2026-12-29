//! The array and Oracle share one observation, including across mode changes.
//! Neither the simulation controls nor a reconstructed image enter the likelihood.
use crate::{notice, output::download, plots, state::State};
use horizon_radio::{
    array, eht, imaging, model::Atlas, oracle, Image, Interval, Observation, Posterior,
    Reconstruction, Settings, Source, Target,
};
use std::{cell::RefCell, fmt::Write, rc::Rc};
use wasm_bindgen::{closure::Closure, JsCast, UnwrapThrowExt};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Element, File, HtmlInputElement};

const ATLAS: &[u8] = include_bytes!("../../radio/data/kerr.bin");
// Independent of the simulator's noise stream, also for imported data.
const SAMPLER_SEED: u32 = 2027;

#[derive(Clone, Copy, PartialEq)]
struct View {
    settings: Settings,
    oracle: bool,
    clean: usize,
    draws: usize,
}

impl From<&State> for View {
    fn from(s: &State) -> Self {
        Self {
            settings: s.radio,
            oracle: s.mode == "oracle",
            clean: s.clean,
            draws: s.draws,
        }
    }
}

struct Fit {
    draws: usize,
    posterior: Posterior,
    residual: Image,
}

struct Dataset {
    // With external data this is only the snapshot of the controls at import.
    settings: Settings,
    obs: Rc<Observation>,
    injection: Option<Image>,
    imaging: Option<(usize, Reconstruction)>,
    fit: Option<Fit>,
}

impl Dataset {
    fn new(settings: Settings, obs: Observation, injection: Option<Image>) -> Self {
        Self {
            settings,
            obs: Rc::new(obs),
            injection,
            imaging: None,
            fit: None,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
enum Job {
    #[default]
    Idle,
    Read,
    Observe,
    Reconstruct,
    Compare,
    Fit,
    Residual,
}

#[derive(Default)]
struct Lab {
    view: Option<View>,
    data: Option<Dataset>,
    // The public baselines do not depend on the simulated array or noise.
    comparison: Option<(Source, Vec<eht::Bin>)>,
    generation: u64,
    job: Job,
    frame_pending: bool,
    paint_first: bool,
    // Between the sampler and back-projection. Dropped on invalidation.
    sampled: Option<Posterior>,
}

thread_local! {
    static LAB: RefCell<Lab> = RefCell::new(Lab::default());
    static FRAME: Closure<dyn Fn(f64)> = Closure::new(|_| LAB.with_borrow_mut(Lab::frame));
}

fn node(id: &str) -> Element {
    web_sys::window()
        .unwrap_throw()
        .document()
        .unwrap_throw()
        .get_element_by_id(id)
        .unwrap_or_else(|| panic!("Missing #{id}"))
}

fn flag(element: &Element, name: &str, on: bool) {
    if on {
        element.set_attribute(name, "").unwrap_throw();
    } else {
        element.remove_attribute(name).unwrap_throw();
    }
}

pub(crate) fn imported() -> bool {
    LAB.with_borrow(Lab::imported)
}

pub(crate) fn leave() {
    LAB.with_borrow_mut(|lab| {
        lab.cancel();
        lab.view = None;
    });
}

pub(crate) fn update(s: &State) {
    let view = View::from(s);
    LAB.with_borrow_mut(|lab| {
        if lab.view == Some(view) {
            return;
        }
        let old = lab.view;
        lab.cancel();
        lab.view = Some(view);
        if old.is_none_or(|prev| prev.oracle != view.oracle) {
            mount(view.oracle);
        } else {
            sync_ranges(view);
        }
        if lab
            .data
            .as_ref()
            .is_some_and(|data| data.settings != view.settings)
        {
            lab.data = None;
        }
        if let Some(data) = &mut lab.data {
            data.fit = data.fit.take().filter(|fit| fit.draws == view.draws);
        }
        lab.refresh();
    });
}

impl Lab {
    fn imported(&self) -> bool {
        self.data
            .as_ref()
            .is_some_and(|data| data.injection.is_none())
    }

    fn cancel(&mut self) {
        self.generation += 1;
        self.job = Job::Idle;
        self.sampled = None;
    }

    fn refresh(&mut self) {
        let external = self.imported();
        for id in ["radio-source", "radio-array", "radio-stations"] {
            flag(&node(id), "hidden", external);
        }
        flag(&node("radio-external"), "hidden", !external);
        flag(&node("radio-error"), "hidden", true);
        node("radio-body").set_text_content(None);
        self.advance();
    }

    fn advance(&mut self) {
        let view = self.view.unwrap();
        let Some(data) = &self.data else {
            self.start(Job::Observe, "Simulating complex visibilities…");
            return;
        };
        if !view.oracle && data.imaging.as_ref().is_none_or(|(n, _)| *n != view.clean) {
            self.start(
                Job::Reconstruct,
                "Imaging the baselines and restoring the CLEAN map…",
            );
        } else if !view.oracle
            && data.injection.is_some()
            && data.obs.target == Target::M87
            && self
                .comparison
                .as_ref()
                .is_none_or(|(source, _)| *source != view.settings.source)
        {
            self.start(
                Job::Compare,
                "Comparing M87* with the public EHT amplitudes…",
            );
        } else {
            self.finish();
        }
    }

    fn busy(&self, message: &str) {
        let busy = self.job != Job::Idle;
        node("radio-status").set_text_content(Some(message));
        node("radio-body")
            .set_attribute("aria-busy", if busy { "true" } else { "false" })
            .unwrap_throw();
        if self.view.unwrap().oracle {
            let button = node("oracle-run");
            let fitting = matches!(self.job, Job::Fit | Job::Residual);
            flag(
                &button,
                "disabled",
                (busy && !fitting) || self.data.is_none(),
            );
            button.set_text_content(Some(if fitting {
                "Cancel fit"
            } else if self.data.as_ref().is_some_and(|data| data.fit.is_some()) {
                "View fit"
            } else {
                "Fit model"
            }));
        }
    }

    fn start(&mut self, job: Job, message: &str) {
        self.job = job;
        self.busy(message);
        self.paint_first = true;
        if job != Job::Read && !self.frame_pending {
            self.request();
        }
    }

    fn request(&mut self) {
        self.frame_pending = true;
        FRAME.with(|cb| {
            web_sys::window()
                .unwrap_throw()
                .request_animation_frame(cb.as_ref().unchecked_ref())
                .unwrap_throw();
        });
    }

    // A single queued callback always uses the latest view. Wait through a
    // paint before each synchronous kernel, coalescing continuous slider input.
    fn frame(&mut self) {
        self.frame_pending = false;
        if matches!(self.job, Job::Idle | Job::Read) {
            return;
        }
        if self.paint_first {
            self.paint_first = false;
            self.request();
            return;
        }
        if self.job == Job::Fit {
            let obs = Rc::clone(&self.data.as_ref().unwrap().obs);
            spawn_local(fit(obs, self.view.unwrap().draws, self.generation));
            return;
        }
        match self.compute() {
            Ok(()) => self.advance(),
            Err(message) => {
                self.finish();
                show_error(&message);
            }
        }
    }

    fn compute(&mut self) -> Result<(), String> {
        let view = self.view.unwrap();
        if self.job == Job::Observe {
            let (image, obs) = array::observe(&view.settings)?;
            self.data = Some(Dataset::new(view.settings, obs, Some(image)));
            return Ok(());
        }
        let data = self.data.as_mut().unwrap();
        match self.job {
            Job::Reconstruct => {
                data.imaging = None;
                data.imaging = Some((view.clean, imaging::reconstruct(&data.obs, view.clean)?));
            }
            Job::Compare => {
                let source = view.settings.source;
                self.comparison = Some((source, eht::comparison(source)));
            }
            Job::Residual => {
                let posterior = self.sampled.take().unwrap();
                let residual = imaging::residual_map(&data.obs, &posterior.residuals);
                data.fit = Some(Fit {
                    draws: view.draws,
                    posterior,
                    residual,
                });
            }
            Job::Idle | Job::Read | Job::Observe | Job::Fit => unreachable!(),
        }
        Ok(())
    }

    fn finish(&mut self) {
        self.job = Job::Idle;
        self.busy("");
        if let Some(data) = &self.data {
            let comparison = self
                .comparison
                .as_ref()
                .filter(|(source, _)| {
                    data.injection.is_some()
                        && data.obs.target == Target::M87
                        && *source == data.settings.source
                })
                .map(|(_, bins)| bins.as_slice());
            node("radio-body").set_inner_html(&results(data, self.view.unwrap(), comparison));
        } else {
            node("radio-body").set_inner_html("<div class='radio-exports'><button type='button' data-action='set' data-key='radio_reset' data-value='1'>Reset array</button></div>");
        }
    }
}

// Keep the observation alive across paints without holding the Lab borrow.
// A change of target, imported file, mode or explicit cancellation retires it.
async fn fit(obs: Rc<Observation>, draws: usize, generation: u64) {
    let result = async {
        let atlas = Atlas::new(ATLAS)?;
        let window = web_sys::window().unwrap_throw();
        let clock = window.performance().unwrap_throw();
        let mut deadline = clock.now() + 7.;
        let mut announced = 0;
        oracle::fit_cooperative(&obs, &atlas, SAMPLER_SEED, draws, async |done, total| {
            if clock.now() < deadline {
                return Ok(());
            }
            let percent = done * 10 / total * 10;
            if percent > announced {
                announced = percent;
                node("radio-status")
                    .set_text_content(Some(&format!("Sampling four chains · {percent}%")));
            }
            let paint = js_sys::Promise::new(&mut |resolve, _| {
                window.request_animation_frame(&resolve).unwrap_throw();
            });
            JsFuture::from(paint).await.unwrap_throw();
            if LAB.with_borrow(|lab| lab.generation != generation) {
                return Err("Fit cancelled".into());
            }
            deadline = clock.now() + 7.;
            Ok(())
        })
        .await
    }
    .await;
    LAB.with_borrow_mut(|lab| {
        if generation != lab.generation {
            return;
        }
        match result {
            Ok(posterior) => {
                lab.sampled = Some(posterior);
                lab.start(Job::Residual, "Projecting visibility residuals…");
            }
            Err(message) => {
                lab.finish();
                show_error(&message);
            }
        }
    });
}

fn show_error(message: &str) {
    let error = node("radio-error");
    error.set_text_content(Some(message));
    flag(&error, "hidden", false);
    notice(message);
}

pub(crate) fn load(file: File, s: &State) {
    update(s);
    node("radio-file")
        .unchecked_into::<HtmlInputElement>()
        .set_value("");
    let generation = LAB.with_borrow_mut(|lab| {
        lab.cancel();
        flag(&node("radio-error"), "hidden", true);
        lab.start(Job::Read, "Reading local visibility data…");
        lab.generation
    });
    spawn_local(async move {
        let text = if file.size() > 1_048_576. {
            Err("Choose an observation JSON file no larger than 1 MiB".to_owned())
        } else {
            JsFuture::from(file.text())
                .await
                .ok()
                .and_then(|value| value.as_string())
                .ok_or_else(|| {
                    "Could not read this file. Choose a local observation JSON file".to_owned()
                })
        };
        LAB.with_borrow_mut(|lab| {
            if generation != lab.generation {
                return;
            }
            match text.and_then(|text| parse(&text)) {
                Ok(obs) => {
                    lab.data = Some(Dataset::new(lab.view.unwrap().settings, obs, None));
                    lab.refresh();
                }
                Err(message) => {
                    // An invalid replacement never destroys a usable observation.
                    lab.advance();
                    show_error(&message);
                }
            }
        });
    });
}

fn parse(text: &str) -> Result<Observation, String> {
    let obs: Observation = serde_json::from_str(text).map_err(|e| {
        format!(
            "Invalid observation at line {}, column {}. Choose a horizon.visibility.v1 JSON file",
            e.line(),
            e.column()
        )
    })?;
    obs.validate()?;
    Ok(obs)
}

pub(crate) fn action(name: &str, s: &State) {
    update(s);
    LAB.with_borrow_mut(|lab| {
        if name == "radio-reset" {
            lab.cancel();
            lab.data = None;
            lab.refresh();
            return;
        }
        if name == "radio-fit" && matches!(lab.job, Job::Fit | Job::Residual) {
            lab.cancel();
            lab.busy("");
            return;
        }
        if lab.job != Job::Idle {
            notice("Wait for the current calculation to finish.");
            return;
        }
        let Some(data) = &lab.data else {
            notice("Select a working array or load an observation first.");
            return;
        };
        if name == "radio-fit" {
            if data.fit.is_some() {
                node("oracle-result").scroll_into_view();
            } else {
                flag(&node("radio-error"), "hidden", true);
                lab.start(Job::Fit, "Sampling four independent chains…");
            }
        } else if let Err(message) = export(name, data) {
            notice(message);
        }
    });
}

fn export(name: &str, data: &Dataset) -> Result<(), &'static str> {
    match name {
        "radio-observation" => {
            let json =
                serde_json::to_vec(data.obs.as_ref()).map_err(|_| "Cannot encode observation")?;
            download("horizon-observation.json", "application/json", &json)
        }
        "radio-csv" => download(
            "horizon-visibilities.csv",
            "text/csv",
            array::csv(&data.obs).as_bytes(),
        ),
        "radio-image" => {
            let (_, map) = data
                .imaging
                .as_ref()
                .ok_or("Reconstruct the observation first")?;
            download(
                "horizon-restored.png",
                "image/png",
                &plots::png(&map.restored, false),
            )
        }
        "radio-posterior" | "radio-chain" | "radio-residual" => {
            let fit = data.fit.as_ref().ok_or("Fit the model first")?;
            match name {
                "radio-posterior" => {
                    let json = serde_json::to_vec(&fit.posterior)
                        .map_err(|_| "Cannot encode posterior")?;
                    download("horizon-posterior.json", "application/json", &json)
                }
                "radio-chain" => {
                    let mut csv = String::from("chain,draw,mass_solar,spin,inclination_deg\n");
                    for (i, sample) in fit.posterior.samples.iter().enumerate() {
                        writeln!(
                            csv,
                            "{},{},{},{},{}",
                            i / fit.draws + 1,
                            i % fit.draws + 1,
                            sample.mass_solar,
                            sample.spin,
                            sample.inclination_deg
                        )
                        .unwrap();
                    }
                    download("horizon-samples.csv", "text/csv", csv.as_bytes())
                }
                _ => download(
                    "horizon-residual.png",
                    "image/png",
                    &plots::png(&fit.residual, true),
                ),
            }
        }
        _ => Err("Unknown radio export"),
    }
}

fn mount(oracle: bool) {
    let title = if oracle { "Oracle" } else { "Observatory" };
    let primary = if oracle {
        "<button type='button' class='radio-primary' id='oracle-run' data-action='radio-fit' disabled>Fit model</button>"
    } else {
        "<button type='button' class='radio-primary' data-action='mode' data-value='oracle'>Open Oracle</button>"
    };
    let stage = node("radio-stage");
    stage.set_inner_html(&format!(
        "<header class='radio-head'><h2>{title}</h2><nav class='radio-tabs' aria-label='Observatory views'>\
         <button type='button' data-action='mode' data-value='observatory' aria-pressed='{}'>Array</button>\
         <button type='button' data-action='mode' data-value='oracle' aria-pressed='{oracle}'>Oracle</button>\
         <button type='button' data-action='mode' data-value='sky' aria-pressed='false'>Live sky</button>\
         </nav>{primary}</header><div id='radio-status' role='status'></div>\
         <div id='radio-error' class='radio-error' role='alert' hidden></div><div id='radio-body'></div>", !oracle
    ));
    stage.set_scroll_top(0);
}

fn results(data: &Dataset, view: View, comparison: Option<&[eht::Bin]>) -> String {
    let obs = &data.obs;
    let origin = if data.injection.is_some() {
        "Simulated"
    } else {
        "Imported"
    };
    let longest = obs
        .samples
        .iter()
        .map(|v| v.u.hypot(v.v))
        .fold(0., f64::max);
    let frequency = format!("{:.4}", obs.frequency_ghz);
    let mut html = format!(
        "<div id='radio-ready'><dl class='radio-stats'>\
         <div><dt>{origin} target</dt><dd>{}</dd></div>\
         <div><dt>Frequency</dt><dd>{} GHz</dd></div>\
         <div><dt>Visibilities</dt><dd>{}</dd></div>\
         <div><dt>Max baseline</dt><dd>{longest:.2} Gλ</dd></div></dl>",
        obs.target.name(),
        frequency.trim_end_matches('0').trim_end_matches('.'),
        obs.samples.len()
    );
    if view.oracle {
        if let Some(fit) = &data.fit {
            posterior(&mut html, data, fit);
        } else {
            write!(html, "<p class='radio-note'>Fit mass, spin and inclination to calibrated complex visibilities. \
                Four chains retain {} draws each. The likelihood uses neither an injected source nor a CLEAN map.</p>", view.draws).unwrap();
            measurements(&mut html, obs);
        }
        let scale = obs.target.mass_scale();
        write!(html, "<p class='radio-note'>Kerr disk, 1 Jy compact flux at {} pc. Prior bounds: {}–{} M⊙, \
            spin −0.9 to +0.9, inclination 15°–85°. Uncertainties include a model interpolation floor.</p>",
            obs.target.distance_pc(), compact_mass(scale * 0.7, obs.target), compact_mass(scale * 1.3, obs.target)).unwrap();
    } else {
        if let Some((_, recon)) = &data.imaging {
            maps(&mut html, data.injection.as_ref(), recon);
        }
        measurements(&mut html, obs);
        if let Some(bins) = comparison {
            figure(
                &mut html,
                "radio-plot radio-eht",
                "M87* · EHT comparison",
                "229.0707 GHz",
                &plots::comparison(bins),
            );
            html.push_str("<p class='radio-note'><a href='https://github.com/eventhorizontelescope/2019-D01-01' target='_blank' rel='noopener noreferrer'>EHT-HOPS data · 11 April 2017 (PDDL)</a>. \
                Network-calibrated Stokes I amplitudes and the simulated model are each normalized to their short-baseline mean. \
                This comparison is independent of the simulated observation and never enters Oracle.</p>");
        }
    }
    html.push_str(
        "<div class='radio-exports' role='group' aria-label='Downloads'>\
        <button type='button' data-action='radio-observation'>Observation JSON</button>\
        <button type='button' data-action='radio-csv'>Visibilities CSV</button>",
    );
    if view.oracle && data.fit.is_some() {
        html.push_str(
            "<button type='button' data-action='radio-posterior'>Posterior JSON</button>\
            <button type='button' data-action='radio-chain'>Samples CSV</button>\
            <button type='button' data-action='radio-residual'>Residual PNG</button>",
        );
    } else if !view.oracle && data.imaging.is_some() {
        html.push_str("<button type='button' data-action='radio-image'>Restored PNG</button>");
    }
    html.push_str("</div></div>");
    html
}

fn figure(html: &mut String, class: &str, title: &str, unit: &str, svg: &str) {
    write!(html, "<figure class='{class}'><figcaption>{title}<small>{unit}</small></figcaption>{svg}</figure>").unwrap();
}

fn maps(html: &mut String, source: Option<&Image>, recon: &Reconstruction) {
    html.push_str("<div class='radio-maps'>");
    if let Some(image) = source {
        figure(
            html,
            "radio-map",
            "Injected source",
            "Jy/pixel",
            &plots::map(image, false),
        );
    }
    figure(
        html,
        "radio-map",
        "Restored",
        "Jy/beam",
        &plots::map(&recon.restored, false),
    );
    figure(
        html,
        "radio-map",
        "Dirty map",
        "Jy/beam",
        &plots::map(&recon.dirty, true),
    );
    figure(
        html,
        "radio-map",
        "Dirty beam",
        "Unit peak",
        &plots::map(&recon.beam, true),
    );
    if source.is_none() {
        figure(
            html,
            "radio-map",
            "CLEAN residual",
            "Jy/beam",
            &plots::map(&recon.residual, true),
        );
    }
    write!(html, "</div><p class='radio-note'>Natural weighting · {} Högbom CLEAN steps · {:.1} µas restoring beam FWHM. \
        Maps use individual scales. Restored brightness shows positive flux.</p>", recon.iterations, recon.resolution_uas).unwrap();
}

fn measurements(html: &mut String, obs: &Observation) {
    html.push_str("<div class='radio-plots'>");
    figure(html, "radio-plot", "UV coverage", "Gλ", &plots::uv(obs));
    figure(
        html,
        "radio-plot",
        "Correlated flux",
        "Jy",
        &plots::amplitudes(obs, None),
    );
    html.push_str("</div>");
}

fn mass_units(target: Target) -> (f64, &'static str) {
    match target {
        Target::Sgra => (1e6, "10⁶"),
        Target::M87 => (1e9, "10⁹"),
    }
}

fn compact_mass(value: f64, target: Target) -> String {
    let (scale, unit) = mass_units(target);
    format!("{:.3} × {unit}", value / scale)
}

fn interval(
    html: &mut String,
    label: &str,
    value: Interval,
    scale: f64,
    digits: usize,
    r_hat: f64,
) {
    write!(html, "<tr><th scope='row'>{label}</th><td>{:.digits$}</td><td>{:.digits$} to {:.digits$}</td><td>{r_hat:.3}</td></tr>",
        value.median / scale, value.low / scale, value.high / scale).unwrap();
}

fn posterior(html: &mut String, data: &Dataset, fit: &Fit) {
    let p = &fit.posterior;
    let (scale, unit) = mass_units(data.obs.target);
    write!(
        html,
        "<div id='oracle-result'><div class='radio-fit'>\
        <figure class='radio-plot' tabindex='0' aria-label='Joint posterior plots'>\
        <figcaption>Joint posterior</figcaption>{}</figure>\
        <div class='radio-summary'><h2>Posterior intervals</h2>",
        plots::corner(p)
    )
    .unwrap();
    if !p.converged {
        html.push_str("<p class='radio-warning' role='alert'>Weak constraints or incomplete convergence. Treat these intervals as provisional. Try more draws or wider baseline coverage.</p>");
    }
    html.push_str("<table aria-label='Posterior credible intervals and convergence'><thead><tr>\
        <th scope='col'>Parameter</th><th scope='col'>Median</th><th scope='col'>16–84%</th><th scope='col'>R̂</th></tr></thead><tbody>");
    interval(html, "Mass", p.mass_solar, scale, 3, p.r_hat[0]);
    interval(html, "Spin", p.spin, 1., 3, p.r_hat[1]);
    interval(html, "Tilt (°)", p.inclination_deg, 1., 1, p.r_hat[2]);
    write!(html, "</tbody></table><p class='radio-note'>Mass in {unit} M⊙. Tilt is the disk inclination. \
        R̂ near 1 indicates agreement between chains.</p>\
        <p class='radio-note'>Reduced χ² {:.3} · {:.1}% acceptance · 4 chains × {} draws · seed {SAMPLER_SEED}</p>",
        p.reduced_chi2, p.acceptance * 100., fit.draws).unwrap();
    if data.injection.is_some() {
        let truth = data.settings.source;
        write!(html, "<p class='radio-note'>Injected for comparison only: {} M⊙, spin {:.3}, inclination {:.1}°.</p>",
            compact_mass(truth.mass_solar, data.obs.target), truth.spin, truth.inclination_deg).unwrap();
    }
    html.push_str("</div></div><div class='radio-plots'>");
    figure(
        html,
        "radio-map",
        "Data − model",
        "Jy/beam",
        &plots::map(&fit.residual, true),
    );
    figure(
        html,
        "radio-plot",
        "Correlated flux",
        "Jy",
        &plots::amplitudes(&data.obs, Some(&p.predicted)),
    );
    html.push_str("</div></div>");
}

struct Range {
    key: &'static str,
    label: &'static str,
    limits: [f64; 3],
    value: f64,
    readout: String,
}

fn ranges(view: View) -> [Range; 6] {
    let r = view.settings;
    let m = r.target.mass_scale();
    [
        Range {
            key: "radio_mass",
            label: "Mass",
            limits: [0.7 * m, 1.3 * m, m / 200.],
            value: r.source.mass_solar,
            readout: format!("{} M⊙", compact_mass(r.source.mass_solar, r.target)),
        },
        Range {
            key: "radio_spin",
            label: "Spin",
            limits: [-0.9, 0.9, 0.01],
            value: r.source.spin,
            readout: format!("{:+.2}", r.source.spin),
        },
        Range {
            key: "radio_angle",
            label: "Inclination",
            limits: [15., 85., 0.5],
            value: r.source.inclination_deg,
            readout: format!("{:.1}°", r.source.inclination_deg),
        },
        Range {
            key: "radio_hours",
            label: "Duration",
            limits: [1., 12., 0.5],
            value: r.hours,
            readout: format!("{:.1} h", r.hours),
        },
        Range {
            key: "radio_sigma",
            label: "Noise per component",
            limits: [0.001, 0.2, 0.001],
            value: r.sigma,
            readout: format!("{:.0} mJy", r.sigma * 1000.),
        },
        Range {
            key: "radio_clean",
            label: "CLEAN steps",
            limits: [0., 500., 1.],
            value: view.clean as f64,
            readout: view.clean.to_string(),
        },
    ]
}

impl Range {
    fn write(&self, html: &mut String) {
        let Self {
            key,
            label,
            limits: [min, max, step],
            value,
            readout,
        } = self;
        write!(html, "<label class='radio-range' for='dial-{key}'><span>{label}</span>\
            <output id='hz-{key}' for='dial-{key}' aria-live='off'>{readout}</output>\
            <input type='range' id='dial-{key}' data-key='{key}' aria-label='{label}' aria-valuetext='{readout}' \
            min='{min}' max='{max}' step='{step}' value='{value}'></label>").unwrap();
    }
}

fn sync_ranges(view: View) {
    for range in ranges(view) {
        if view.oracle && range.key == "radio_clean" {
            continue;
        }
        let input = node(&format!("dial-{}", range.key)).unchecked_into::<HtmlInputElement>();
        if input.get_attribute("aria-valuetext").as_deref() != Some(range.readout.as_str()) {
            node(&format!("hz-{}", range.key)).set_text_content(Some(&range.readout));
            input
                .set_attribute("aria-valuetext", &range.readout)
                .unwrap_throw();
            if input.value_as_number() != range.value {
                input.set_value_as_number(range.value);
            }
        }
    }
}

fn choice(html: &mut String, key: &str, value: &str, label: &str, selected: bool) {
    write!(html, "<button type='button' data-action='set' data-key='{key}' data-value='{value}' aria-pressed='{selected}'>{label}</button>").unwrap();
}

pub(crate) fn panel(s: &State) -> String {
    let view = View::from(s);
    let r = view.settings;
    let [mass, spin, angle, hours, sigma, clean] = ranges(view);
    let mut html = String::from("<div class='radio-controls'>");
    if view.oracle {
        html.push_str("<section><h3>Sampler</h3><div class='radio-choices' role='group' aria-label='Draws per chain'>");
        for n in [128, 384, 1024] {
            let label = n.to_string();
            choice(&mut html, "radio_draws", &label, &label, view.draws == n);
        }
        html.push_str("</div><p class='radio-note'>Draws per chain after warmup.</p></section>");
    } else {
        html.push_str("<section><h3>Reconstruction</h3>");
        clean.write(&mut html);
        html.push_str("</section>");
    }
    let (simulation, external) = if imported() {
        (" hidden", "")
    } else {
        ("", " hidden")
    };
    write!(
        html,
        "<section id='radio-external'{external}><h3>Local observation</h3>\
        <p class='radio-note'>The file stays in this tab. Export its JSON to keep a copy.</p>\
        <button type='button' data-action='radio-reset'>Return to simulation</button></section>\
        <section id='radio-source'{simulation}><h3>Simulated source</h3>\
        <div class='radio-choices' role='group' aria-label='Target preset'>"
    )
    .unwrap();
    choice(
        &mut html,
        "radio_target",
        "sgra",
        Target::Sgra.name(),
        r.target == Target::Sgra,
    );
    choice(
        &mut html,
        "radio_target",
        "m87",
        Target::M87.name(),
        r.target == Target::M87,
    );
    html.push_str("</div>");
    mass.write(&mut html);
    spin.write(&mut html);
    angle.write(&mut html);
    write!(
        html,
        "</section><section id='radio-array'{simulation}><h3>Observation</h3>\
        <div class='radio-choices' role='group' aria-label='Frequency'>"
    )
    .unwrap();
    for frequency in [86, 230, 345] {
        choice(
            &mut html,
            "radio_frequency",
            &frequency.to_string(),
            &format!("{frequency} GHz"),
            r.frequency_ghz == f64::from(frequency),
        );
    }
    html.push_str("</div>");
    hours.write(&mut html);
    sigma.write(&mut html);
    write!(html, "<label class='radio-field'>Noise seed<input type='number' inputmode='numeric' data-key='radio_seed' \
        min='0' max='{}' step='1' value='{}'></label></section>\
        <section id='radio-stations'{simulation}><h3>Stations</h3>\
        <div class='radio-stations' role='group' aria-label='Active stations'>", u32::MAX, r.seed).unwrap();
    for (i, name) in array::STATIONS.iter().enumerate() {
        choice(
            &mut html,
            "radio_station",
            &i.to_string(),
            name,
            r.stations & (1 << i) != 0,
        );
    }
    html.push_str("</div><button type='button' data-action='set' data-key='radio_reset' data-value='1'>Reset array</button></section>\
        <section><h3>Import visibilities</h3><label class='radio-file'>Observation JSON\
        <input id='radio-file' type='file' accept='.json,application/json' aria-describedby='radio-file-help'></label>\
        <p class='radio-note' id='radio-file-help'>Up to 1 MiB. Use calibrated real and imaginary fluxes in the Horizon observation format.</p></section></div>");
    html
}
