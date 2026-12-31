# [![HORIZON — A black hole laboratory in Rust](.github/readme/horizon.webp)](https://horizon.cerberus.cl/)

<p align="center">
  <a href="https://horizon.cerberus.cl/"><strong>Launch the simulator</strong></a> ·
  <a href="#run-locally">Run locally</a> ·
  <a href="#titan-native-vulkan">Native Vulkan</a> ·
  <a href="#observatory-and-oracle">Fit a black hole</a> ·
  <a href="#rust-end-to-end">Explore the Rust code</a>
</p>

**Where did the light in this pixel come from?** [Pick a ray on the bright arc](https://horizon.cerberus.cl/?mode=lab&spin=0.9&inclination=75&u=-0.4&v=0.1&quality=2). Follow it backward through the curved spacetime of a rotating black hole. Move a little closer to the shadow and a neighboring ray can wind around the hole again, cross the disk twice or never escape.

**Can you work backward from a telescope measurement?** Simulate a black hole of known mass, spin and inclination. Observe it with eight radio telescopes, hide those three numbers and see how closely the measurements pin them down.

**HORIZON is written end to end in Rust.** Even the [GPU shaders](gpu/shader/src/lib.rs) start as Rust. The same optics run in the browser through WebAssembly and WebGPU, on desktop through Vulkan, and offline on CPU cores. The Bayesian sampler runs locally too. No account, rendering server or Python environment required.

| [Polar orbit](https://horizon.cerberus.cl/?mode=flight&spin=0.6&radius=32&inclination=12&fov=61) | [Frame dragging](https://horizon.cerberus.cl/?mode=flight&spin=0.96&radius=18&inclination=65&fov=56) | [Edge on](https://horizon.cerberus.cl/?mode=flight&spin=0&radius=34&inclination=87&fov=34) |
|:---:|:---:|:---:|
| [![A nearly face-on disk at 12 degrees](static/pole.webp)](https://horizon.cerberus.cl/?mode=flight&spin=0.6&radius=32&inclination=12&fov=61) | [![The inner disk around a hole with spin 0.96](static/kerr.webp)](https://horizon.cerberus.cl/?mode=flight&spin=0.96&radius=18&inclination=65&fov=56) | [![Light from the far side of the disk bends above and below the shadow](static/rim.webp)](https://horizon.cerberus.cl/?mode=flight&spin=0&radius=34&inclination=87&fov=34) |

## Explore a scene

- **[Flight](https://horizon.cerberus.cl/)** — drag to orbit, scroll or pinch to zoom. Switch to **Free flight** to fly through the scene. In **Controls**, change the spin, plasma density and disk thickness. Pause on **High** quality to let the GPU refine the fine arcs.
- **[Lab](https://horizon.cerberus.cl/?mode=lab&spin=0.9&inclination=75&u=-0.4&v=0.1)** — select a pixel and scrub through its trajectory, or jump to the first sample, closest approach or last sample. Compare the conserved quantities, disk crossings and final fate. Export the samples as CSV. **Share** saves the ray and selected sample in the URL (`sample` counts from 1).
- **[Cinema](https://horizon.cerberus.cl/?mode=cinema)** — ride with an orbiting observer. Compare the observer's clock with coordinate time, hide the instruments and export a still or a camera snapshot.
- **[Experiments](https://horizon.cerberus.cl/?mode=experiments&experiment=1)** — use **Previous** and **Next** to step through 15 guided setups. [Reverse the spin](https://horizon.cerberus.cl/?mode=experiments&experiment=7), [fall from 12 gravitational radii](https://horizon.cerberus.cl/?mode=experiments&experiment=9) or [probe subpixel offsets near the shadow](https://horizon.cerberus.cl/?mode=experiments&experiment=14).
- **[Benchmark](https://horizon.cerberus.cl/?mode=benchmark)** — record five seconds of frame intervals, CPU submission times and available GPU timings. Export the last completed run as JSON, including the backend, actual resolutions and p50/p95/p99 measurements. Interrupting a new run keeps the previous result.

<details>
<summary><strong>Browser controls, touch gestures and image export</strong></summary>

| Action | Controls |
|---|---|
| Move in free flight | `W` / `S` forward and back, `A` / `D` strafe, `R` / `V` rise and descend, `Q` / `E` roll. On touch screens, hold the direction pads. |
| Look and zoom | Drag or use the arrows. Scroll, pinch or press `+` / `−` to zoom. |
| Inspect light | Click or tap the image, or press `Enter` with the view focused to trace the center ray. |
| Control the view | `Space` pauses or resumes, `C` toggles controls, `F` toggles focus and `Esc` restores the interface. |
| Revisit a scene | **Views** resets the camera and clock, keeping quality. **Share** copies a link or shows it for manual copying if clipboard access fails. **Export → JSON** saves the state for native rendering. |

Free flight moves the viewpoint. The orbit and free-fall observer models determine the physical velocities and clock rates.

**Export** traces a new image on the CPU at 1, 4 or 9 samples per pixel, averaging in linear light. Select **Cancel render** beside the progress bar to stop tracing. PNG applies exposure and the display transform. OpenEXR preserves scene-linear HDR values. Neither copies live bloom or GPU antialiasing.

**Display** uses the stage size times the device pixel ratio. **HD** and **4K** target 1,920 and 3,840 pixels on the longer edge. The aspect ratio is preserved, subject to a total budget of 4,096 × 2,160 pixels and a 16,384-pixel limit per edge.

</details>

## HZ-001: One flash, two arrivals

[Emit a flash in Echoes](https://horizon.cerberus.cl/?mode=echoes). Light from the same event reaches the detector from opposite sides of the black hole. The white path sweeps 170°, the amber path 190°. For a nonrotating hole of four million solar masses, the detector sees the second image **33.7198493827 seconds** after the first.

<a href="https://horizon.cerberus.cl/?mode=echoes">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset=".github/readme/echoes-still.webp">
    <img src=".github/readme/echoes.webp" alt="Echoes replay: a single flash leaves the emitter at 12 gravitational radii and reaches the detector at 6 gravitational radii along two curved paths, 33.720 seconds apart.">
  </picture>
</a>

The timeline shows coordinate time in gravitational units (`t_g = GM/c³`). In Echoes, two ticks mark the arrivals. Select **Arrival A** or **Arrival B** to jump to a tick. Read the delay in seconds on the detector’s own clock, not from the spacing of the ticks.

Try doubling the mass. The paths keep their shape, but the delay in seconds doubles. Switch from **3D map** to **Observer sky** to see where the two images appear. Export the diagram as SVG or both time-stamped paths as CSV or JSON.

<details>
<summary><strong>Check the delay against an independent 192-bit solution</strong></summary>

From a local checkout:

```sh
cargo run --locked --release -p horizon-cli -- flash --mass 4000000
```

The [flash solver](crates/physics/src/flash.rs) finds the turning point of each light path. The [reference calculation](crates/reference/src/lib.rs) uses Carlson symmetric elliptic integrals at 192-bit precision, independently of the numerical ray tracer. The command reports `observer_delay_seconds`, `absolute_error_tg` and `validated`. It exits unsuccessfully if the delay error exceeds 10⁻⁶ gravitational time units, the analytic bounds fail or the frequency ratio differs from √5/2 by more than 10⁻⁹.

The source and detector are static at 12 and 6 gravitational radii. Both paths lie in one equatorial plane. The observable is a difference in **proper time on one detector**, not the travel time of either ray. Echoes starts at emission; [the fixed HZ-001 exercise](https://horizon.cerberus.cl/?mode=experiments&experiment=1) starts at arrival A. In Echoes you can vary the source separation from 145° to 179.9°.

In exported JSON, multiply `time` (coordinate time) or `proper` (observer time) by `constants.tg_seconds` for seconds. HZ-001 also exports `flash.observer_delay_seconds`.

</details>

## OBSERVATORY and ORACLE

### What can eight telescopes see?

[Open this synthetic Sgr A* observation](https://horizon.cerberus.cl/?mode=observatory&radio_mass=4220000&radio_spin=0.39&radio_angle=53.5&radio_sigma=0.02&radio_seed=5678&radio_draws=1024). Over eight hours, Earth rotates the array through different views of the source. Each pair of telescopes measures a spatial frequency of the image, called a **complex visibility**. The gaps in the middle panel are information the array never collected.

[![Left to right: the simulated source, the spatial frequencies sampled by the array, and the restored CLEAN map](.github/readme/observatory.webp)](https://horizon.cerberus.cl/?mode=observatory&radio_mass=4220000&radio_spin=0.39&radio_angle=53.5&radio_sigma=0.02&radio_seed=5678&radio_draws=1024)

Disable **ALMA** and **APEX** in Chile. Watch which tracks disappear and how the dirty beam changes. Restore the stations and vary the frequency, noise or number of Högbom CLEAN iterations. The restoring beam sets the angular resolution, not the size of the downloaded PNG.

### Can you recover the hidden black hole?

[Open the same observation in ORACLE](https://horizon.cerberus.cl/?mode=oracle&radio_mass=4220000&radio_spin=0.39&radio_angle=53.5&radio_sigma=0.02&radio_seed=5678&radio_draws=1024) and select **Fit model**. The sampler receives **214 complex visibilities**. Neither the true mass, spin and inclination nor the reconstructed image enter the likelihood. Four chains explore the parameters against an atlas of 300 Kerr models.

[![ORACLE shows 4,096 posterior draws. The diagonal ridge reveals a correlation between mass and spin; the table reports medians, intervals and convergence diagnostics.](.github/readme/oracle.webp)](https://horizon.cerberus.cl/?mode=oracle&radio_mass=4220000&radio_spin=0.39&radio_angle=53.5&radio_sigma=0.02&radio_seed=5678&radio_draws=1024)

The diagonal ridge shows how a higher spin can compensate for a higher mass. Each interval bar spans the 16th to 84th percentiles of one parameter’s posterior, with a mark at the median. For this observation the median mass is **4.313 million solar masses**. The table shows the same fit from the CLI (noise seed `5678`, sampler seed `2027`, 1,024 draws per chain).

| Parameter | Simulated value | Posterior median | P16–P84 |
|---|---:|---:|---:|
| Mass (million solar masses) | 4.220 | 4.313 | 4.260–4.365 |
| Spin | 0.39 | 0.428 | 0.408–0.446 |
| Inclination | 53.5° | 53.065° | 52.625°–53.520° |

Using the unrounded bounds, only the inclination interval contains the simulated value in this run. Change the noise seed and repeat. Convergence does not guarantee that a particular interval contains the truth.

**Take the experiment with you.** Export **Observation JSON** and import it in **Controls** on another device, or pass it to the Rust CLI. The file contains the target, frequency and samples, without the simulation parameters or noise seed. Imported data stays local and is not included in shared links. **Controls** shows the active filename. If a replacement fails to load, the previous observation stays active. You can cancel a fit without losing the data and export samples, predictions and residuals.

<details>
<summary><strong>Reproduce the observation, reconstruction and local fit from the terminal</strong></summary>

After the [native build](#run-locally), run these commands from the repository root. The noise seed controls the measurement; the sampler seed controls the chains.

```sh
cli=target/release/horizon-cli

$cli observe --target sgra --mass 4220000 --spin 0.39 --inclination 53.5 \
  --frequency 230 --hours 8 --sigma 0.02 --seed 5678 \
  -o observed.json --csv measurements.csv --image source.png

$cli reconstruct -i observed.json --iterations 80 -o restored.png \
  --dirty dirty.png --beam beam.png --residual clean-residual.png

$cli infer -i observed.json --draws 1024 --seed 2027 -o posterior.json \
  --csv samples.csv --image fit-residual.png
```

`clean-residual.png` shows what remains after deconvolution. `fit-residual.png` projects the **observed minus predicted** visibilities back onto the sky. Those are different questions. The [round-trip test](crates/radio/tests/roundtrip.rs) also checks recovery for a source between atlas nodes, across a JSON serialization boundary.

</details>

<details>
<summary><strong>Array geometry, emission law, priors and uncertainty</strong></summary>

- **Array.** ALMA, APEX, SMT, LMT, JCMT, SMA, Pico Veleta and the South Pole Telescope. The [array simulator](crates/radio/src/array.rs) projects Earth-fixed station positions over 16 scans, requiring both ends of a baseline to see the target at 10° elevation or higher. Removing a station preserves the noise on the surviving baselines.
- **Source.** The [radio model](crates/radio/src/model.rs) ray-traces a stationary, optically thin equatorial disk, not the cinematic RGB image. The 64 × 64 field spans 36 gravitational radii and contains 1 Jy of compact flux. Distances are fixed at 8.2 kpc for Sgr A* and 16.8 Mpc for M87*.
- **Data.** The Fourier convention is `exp(−2πi(ux + vy))`, east right and north up. `horizon.visibility.v1` uses Gλ for `u,v` and Jy for `re,im,sigma`. Noise is independent Gaussian noise with RMS `sigma` per real and imaginary component. Supply only measured rows, not conjugate copies. Imaging uses natural weighting.
- **Atlas.** The 300 `HZKERR01` planes are unchanged (15 spins × 20 inclinations). The local fit uses cubic Lagrange interpolation across four neighboring spins and linear interpolation between two inclinations. The weights use the actual spin values, not their indices: the spacing drops from 0.15 to 0.075 at spin 0.6. Within each plane, ORACLE still uses cubic Lagrange interpolation on a 4 × 4 grid in `u,v`.
- **Initialization.** Starting from the best grid point, ORACLE deterministically refines the center with up to eight damped Gauss–Newton steps. It projects each trial point into the prior bounds and halves the step as needed, keeping only moves that lower χ². For this search, [Lean](formal/Horizon/Oracle.lean) shows that projection and midpoint backtracking preserve the bounds and that the selection rule cannot increase χ² over exact reals. It does not prove floating-point accuracy or global optimality.
- **Inference.** The same four Metropolis–Hastings chains start around the refined center, using the proposal precision computed there. They reject out-of-bounds proposals rather than projecting them and discard 192 warmup steps each. Priors are uniform in mass (70–130% of the reference mass), signed spin (−0.9 to +0.9) and cos(inclination) (15°–85°). An assumed 0.015 Jy interpolation uncertainty is added in quadrature per component. The reported estimates are marginal medians, not necessarily a joint maximum. Check the 16–84% intervals, split R̂, acceptance and residuals. The inference assumes fixed distance, flux, position angle, phase center and emission law.

</details>

<details>
<summary><strong>Optional GPU search with Burn</strong></summary>

The [Burn/WGPU tool](tools/oracle/src/search.rs) trains a small neural surrogate on 1,024 examples from this observation, checks 128 held-out examples and ranks 32,768 candidate starting points. The atlas evaluates the finalists against the unassisted starting point. The physical likelihood still determines Metropolis acceptance. This optional step requires a compatible GPU; ordinary inference does not.

```sh
cargo run --locked --manifest-path tools/oracle/Cargo.toml -- \
  -i observed.json --seed 2027 --draws 1024 -o accelerated.json
```

</details>

### Compare with the Event Horizon Telescope

[Switch to M87*](https://horizon.cerberus.cl/?mode=observatory&radio_target=m87) to compare the model with **8,058 public measurements** from April 11, 2017. The [comparison](crates/radio/src/eht.rs) evaluates the model at the center of each sampled UV cell and normalizes the two amplitude profiles separately at short baselines.

These are real EHT amplitudes, **not a measurement of M87* spin**. ORACLE does not treat their phases as calibrated inputs. In the following command, `public.csv` contains the comparison and `simulated-m87.json` contains only simulated visibilities.

```sh
target/release/horizon-cli observe --target m87 --eht public.csv -o simulated-m87.json
```

## Run locally

Start with [rustup](https://rustup.rs/) and a native linker. The repository pins Rust **1.100.1** and includes the generated shaders and scientific data. A normal build needs neither nightly Rust nor a catalog download.

```sh
git clone https://github.com/l0rdbarcsacs/horizon.git
cd horizon
cargo build --locked --release -p horizon-titan -p horizon-cli
```

For a CPU-only setup, build just `horizon-cli`. All examples below run from the repository root.

### TITAN: native Vulkan

Use a Vulkan-capable GPU and driver. The Linux viewer supports Wayland and X11. This requests a 4K window, the highest integration budget and a nearly extremal Kerr black hole:

```sh
target/release/horizon-titan --width 3840 --height 2160 --quality 2 \
  --disk volume --spin 0.998 --inclination 82 --fov 56
```

Drag or use the arrows to orbit, right-drag to look, scroll to zoom, use `W` / `S` to move in or out and `Z` / `X` to roll. `F` toggles free flight: drag to look, use `WASD` to move, `Q` / `E` to descend or rise and `Shift` to boost. `Space` pauses time, `R` resets, `P` saves a PNG and `Esc` quits.

<details>
<summary><strong>Render the cover with TITAN, without a window</strong></summary>

This renders the 7,680 × 3,072 source image behind the wordmark. The README uses a downsampled WebP with the title overlaid.

```sh
target/release/horizon-titan --headless --paused --frames 1 --warmup 0 \
  --width 7680 --height 3072 --quality 2 --disk volume --spin 0.35 \
  --inclination 77 --fov 53 --radius 25 --yaw -28 --roll -10 \
  --pitch 3 --time 31 -o horizon-cover.png
```

</details>

### Browser: Rust to WebAssembly

```sh
cargo install --locked --version '=0.22.2' trunk
cargo install --locked --version '=0.2.130' wasm-bindgen-cli
trunk serve --release --locked
```

Open [127.0.0.1:8137](http://127.0.0.1:8137/). Use localhost or HTTPS for WebGPU and clipboard access. Try `?engine=webgl2` to skip WebGPU or `?engine=cpu` to force the software preview.

### From a browser scene to 8K and OpenEXR

In Flight, use **Export → JSON** to save `start.json`. Move the camera and save `end.json` with the same disk, display profile and quality. The [scene format](crates/scene/src/lib.rs) preserves the lens, camera, time and material settings. You choose the output resolution independently.

```sh
target/release/horizon-titan --scene start.json --paused
target/release/horizon-cli render --scene start.json --preset 8k --samples 1 -o still.png
target/release/horizon-cli render --scene start.json --width 96 --height 54 --samples 1024 -o detail.exr
target/release/horizon-cli render --scene start.json --scene end.json --frames 24 --preset hd -o shot.png
```

TITAN uses the interactive shaders. The offline CLI distributes rays across CPU cores with Rayon. It accepts square sample counts from 1 to 1,024. Test high sampling on a small frame first: 8K UHD at 1,024 samples would trace **33,973,862,400 rays**.

The sequence includes both endpoints, from `shot-00000.png` to `shot-00023.png`, and refuses to replace existing frames. Repeat `--scene` for additional keyframes. Angles follow the shorter arc and camera height interpolates relative to the horizon. This is a camera path, not a solved observer trajectory.

## Performance and precision

Measured on an **NVIDIA GeForce RTX 3070, 8 GB**, Linux, Vulkan, 1,920 × 1,080, volumetric disk, 12° camera sweep. These are single-run **offscreen** measurements of the [native renderer](crates/titan/src/gpu.rs), not monitor refresh rates or a promise for other GPUs.

| TITAN quality | Mean frame time | Throughput |
|---|---:|---:|
| Balanced (`1`) | 6.88 ms | 145.3 FPS |
| High (`2`) | 11.05 ms | 90.5 FPS |

```sh
for quality in 1 2; do
  target/release/horizon-titan --headless --width 1920 --height 1080 \
    --disk volume --quality "$quality" --warmup 10 --frames 120 --sweep 12
done
```

The moving camera forces a fresh ray map each frame. Timing starts after warmup and ends after the GPU finishes the last submission. Startup and PNG readback are excluded. A stationary view can reuse the ray map.

<details>
<summary><strong>Trace an individual ray and compare the interactive kernel with the reference</strong></summary>

```sh
cli=target/release/horizon-cli
$cli ray --spin 0.9 --inclination 75 --u -0.4 --v 0.1 -o path.csv
$cli render --precision f64 --width 128 --height 72 --disk thin -o reference.exr
$cli benchmark --width 64 --height 36 --frames 4 --sweep 12
$cli tables --kind shadow --samples 256 -o shadow.csv
$cli tables --kind transfer --samples 256 -o transfer.csv
```

`ray` writes the trajectory to CSV and reports the fate, constants of motion and disk crossings on stderr. Camera arguments use degrees; trajectory angles use radians. Distance and time units are `r_g = GM/c²` and `t_g = GM/c³`. The native benchmark compares the same rays across `f32` rendering budgets and an `f64` solver. The material model remains `f32`. For volumetric rendering, compare ray fates and radiance rather than surface crossings alone.

</details>

<details>
<summary><strong>How the browser adapts to your GPU</strong></summary>

The browser tries **WebGPU → WebGL 2 → WebAssembly CPU** if initialization fails or a device is lost. Capable WebGPU devices trace the ray map in 8 × 8 compute workgroups. WebGL 2 and devices without the required compute support use a fragment shader. The CPU preview refines the scene in slices without GPU postprocessing.

Fast, Balanced and High set the live pixel budget. During cinematic playback on hardware GPUs, Balanced and High retrace subpixel rays near sharp transitions. The renderer averages light before tone mapping and smooths the displayed edges. A paused, stationary view accumulates additional samples. Camera motion or playback resets accumulation. Touch devices and software renderers have smaller budgets; software GPUs omit live retracing and bloom.

In the web benchmark, **Frame** measures the interval between browser updates. On GPU backends, only updates that submit work count. On the WASM CPU backend, each update is a progressive step, so the rate is not full images per second.

**CPU** measures draw-call time. Where WebGPU timestamps or WebGL 2 disjoint timers are available, **GPU** measures the work from a fresh ray map through display shading, excluding presentation. Readback is asynchronous. Unavailable or disjoint samples are not counted.

</details>

## Rust end to end

The same [optics crate](crates/optics) compiles for the CPU and the GPU. You can follow a ray from the [Rust shader entry point](gpu/shader/src/lib.rs) into [the transfer kernel](crates/optics/src/transfer.rs) and compare it with a separate [18th-order Taylor integrator](crates/physics/src/ray/integrator.rs) in the Lab.

| Layer | What runs there |
|---|---|
| [Physics](crates/physics) · [Reference](crates/reference) | Kerr null geodesics, observer frames, orbital motion, clock rates and independent multiprecision checks. |
| [Optics](crates/optics/src) · [Rust-GPU](gpu/shader/src) | Shared ray transfer, plasma, star atlas, frequency shifts and display passes. The [shader compiler](gpu/compiler/src/main.rs) generates WGSL and validates it with Naga. |
| [Web](crates/web/src) | Rust, Leptos, `web-sys` and `wgpu` for controls, input, rendering, experiments, plots and local exports. |
| [TITAN](crates/titan/src) · [Scene](crates/scene/src) | Native `winit` windows, Vulkan through `wgpu`, headless capture and portable camera keyframes. |
| [CLI](crates/cli/src) | Parallel offline rendering, OpenEXR and PNG output, CSV diagnostics, benchmarks and radio workflows. |
| [Radio](crates/radio/src) · [Burn](tools/oracle) | Array synthesis, Fourier sampling, CLEAN, Bayesian inference and optional neural initialization. |

The web page uses HTML and CSS. Trunk and `wasm-bindgen` generate the JavaScript loader and bindings. **There is no hand-written JavaScript application or separate shader language to maintain.** Even the [star catalog baker](tools/sky), [EHT packer](tools/eht.rs) and [browser smoke test](tools/smoke) are Rust.

### What the rendered light means

**Cinematic** integrates emission and absorption through a finite-height plasma. A ray can graze the disk without crossing the midplane. [The volume model](crates/optics/src/lumen.rs) samples the evolving gas at the time the light passed through it, using prescribed circular motion and three broad thermal bands. The background combines catalog stars and a procedural sky.

**Scientific** uses a Novikov–Thorne surface flux with zero torque at the innermost stable circular orbit, multiplied by `g⁴` for bolometric brightness. It treats Volume as an opaque plane and ignores the plasma controls. Neither visual profile is calibrated to a particular astronomical source.

The interactive `f32` kernel retains at most two disk crossings. Lab follows a ray adaptively in `f64` using Mino time. Near the shadow boundary, a small numerical difference can change the winding count or final fate. An unresolved ray is not evidence of capture. For the underlying distinction, see [Gralla, Holz & Wald on shadows and photon rings](https://arxiv.org/abs/1906.00873).

## Verification and deployment

[GitHub Actions](https://github.com/l0rdbarcsacs/horizon/actions/workflows/ci.yml) checks formatting, native and WASM Clippy, the workspace tests, the reference flash, a synthetic observation and fit, offline EXR output and the packaged web assets.

```sh
cargo test --locked --workspace
trunk build --release --locked
```

The [public site](https://horizon.cerberus.cl/) serves a static build on Cloudflare Workers. Publish **all of `dist/`**, including `pkg/`, `static/` and the generated `_headers`. The [Trunk hook](crates/web/examples/headers.rs) marks only the actual fingerprinted files immutable. Serve WASM as `application/wasm`; missing assets must return 404 without immutable caching. See [Trunk.toml](Trunk.toml) and [wrangler.jsonc](wrangler.jsonc).

<details>
<summary><strong>Exercise the app in a separate Chromium session</strong></summary>

With the app served locally, start Chromium in a second terminal:

```sh
chromium --headless --remote-debugging-address=127.0.0.1 --remote-debugging-port=9222 \
  --user-data-dir="$(mktemp -d)" about:blank
```

In a third terminal, run the [browser check](tools/smoke/src/main.rs). Keep its tab active for clipboard and timing checks. Replace the first URL with `https://horizon.cerberus.cl/` to check production.

```sh
cargo run --locked --manifest-path tools/smoke/Cargo.toml -- \
  http://127.0.0.1:8137/ http://127.0.0.1:9222
```

The check exercises asset loading, playback, ray inspection, gestures, Echoes, imaging, inference, sharing, a benchmark and missing-asset handling. It writes `horizon-smoke.png`.

</details>

### Lean 4 verification

Rust runs the simulator. The proofs in [`formal/Horizon`](formal/Horizon) cover selected formulas and invariants over exact real numbers and integers under stated assumptions. Separately, [`formal/Checks`](formal/Checks) compares decimal values from live Rust runs. Neither verifies the compiled Rust code, IEEE 754 arithmetic, shaders or GPU execution, the UI, the full ray integrator or inference from real observations.

| [Guided experiments](crates/web/src/experiments.rs) and other models | Lean modules |
|---|---|
| HZ-001 · Flash delay and conversion to seconds | [Units](formal/Horizon/Units.lean) · [Echoes](formal/Horizon/Echoes.lean) |
| HZ-002, HZ-009, HZ-010 · Time dilation, free fall and tides | [Clocks](formal/Horizon/Clocks.lean) |
| HZ-003, HZ-004, HZ-005, HZ-014 · Deflection, photon sphere, capture threshold and subring offsets | [Schwarzschild](formal/Horizon/Schwarzschild.lean) |
| HZ-006, HZ-011 · Spectral shift, disk crossings and opacity | [Light](formal/Horizon/Light.lean) |
| HZ-007, HZ-013 · Frame dragging, horizon and photon orbits | [Kerr](formal/Horizon/Kerr.lean) |
| HZ-008, HZ-012 · ISCO and periapsis precession | [Orbits](formal/Horizon/Orbits.lean) |
| HZ-015 · Aberration and camera triad | [Camera](formal/Horizon/Camera.lean) |
| HZ-006, HZ-007, HZ-011 · Cubic interpolation within one Runge–Kutta–Nyström (RKN) ray step | [Integrator](formal/Horizon/Integrator.lean) |
| Scene interpolation and pixel sampling | [Scene](formal/Horizon/Scene.lean) · [Raster](formal/Horizon/Raster.lean) |
| Radio baselines, imaging and model fitting | [Array](formal/Horizon/Array.lean) · [Imaging](formal/Horizon/Imaging.lean) · [Oracle](formal/Horizon/Oracle.lean) |
| Radio atlas: polynomial identities for cubic weights and 4 × 4 UV index bounds under assumed cell limits, not a bound on visibility errors | [Atlas](formal/Horizon/Atlas.lean) |

On Linux, install [elan](https://github.com/leanprover/elan), `jq`, Bubblewrap (`bwrap`) and the [Rust prerequisites](#run-locally). The [Lean toolchain](formal/lean-toolchain) and [Mathlib](formal/lakefile.toml) are pinned to v4.37.1. From the repository root:

```sh
(cd formal && lake exe cache get Horizon)
bash formal/check.sh
```

The [script](formal/check.sh) builds with warnings as errors, runs `leanchecker`, then explicitly exports the theorems and their dependencies for audit with `lake check --from-export`. It also runs the Rust `flash`, `tables` and radio checks.

**Optional camera export check.** [CheckWeb.lean](formal/CheckWeb.lean) checks camera snapshots from all 15 guided experiments separately from CI. Open [experiment 1](https://horizon.cerberus.cl/?mode=experiments&experiment=1&playing=0&u=0&v=0), choose **Export → JSON** and save the file as `1.json`. Change only the `experiment` number in the URL and repeat for 2–15, saving `2.json` through `15.json` in the same directory. After the build, run this from `formal/`, replacing `/path/to/scenes` with that directory:

```sh
lake env lean --run CheckWeb.lean /path/to/scenes
```

**Optional local tooling.** Run `uv tool install lean-lsp-mcp==0.33.0` and launch a compatible MCP client from the repository root. [`.mcp.json`](.mcp.json) starts the local Lean server over stdio for `formal/`. CI requires neither MCP nor the agent skills from [leanprover/skills](https://github.com/leanprover/skills) (`lean-proof`, `lean-mwe`, `mathlib-review`) and [cameronfreer/lean4-skills](https://github.com/cameronfreer/lean4-skills) (`lean4`).

## Data and credits

- **Radio:** [Event Horizon Telescope Collaboration, 2019-D01-01](https://github.com/eventhorizontelescope/2019-D01-01/tree/27ae76aacb9067a83388395c3826012b97aac371), M87* network-calibrated Stokes I amplitudes, 229.0707 GHz. [PDDL](https://github.com/eventhorizontelescope/2019-D01-01/blob/27ae76aacb9067a83388395c3826012b97aac371/LICENSE.txt) · [Calibration paper](https://doi.org/10.3847/2041-8213/ab0c57).
- **Plasma:** 13 radial snapshots adapted from [Salas et al. (2025), MAD2TC_R0_27m20](https://doi.org/10.5281/zenodo.14793884). Density, scale height, electron temperature and magnetic energy are normalized against 512 late-time samples. These are radial diagnostics, not a live 3D GRMHD simulation. [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) · [Open preprint](https://arxiv.org/abs/2411.09556).
- **Stars:** [HYG v4.1 by David Nash / Astronexus](https://github.com/astronexus/HYG-Database/tree/main/hyg). The sky baker projects J2000 positions, magnitudes and color indices into a sparse 2,048 × 1,024 HDR atlas, excluding the Sun. [Attribution and CC BY-SA 4.0](static/catalog-LICENSE.txt).
- **Type:** [Space Grotesk](static/space-LICENSE.txt) and [IBM Plex Mono](static/mono-LICENSE.txt).

<details>
<summary><strong>Rebuild the radio atlas and public amplitude data</strong></summary>

```sh
cargo run --locked --release -p horizon-radio --example bake -- crates/radio/data/kerr.bin
curl -fsSL https://raw.githubusercontent.com/eventhorizontelescope/2019-D01-01/27ae76aacb9067a83388395c3826012b97aac371/csv/SR1_M87_2017_101_hi_hops_netcal_StokesI.csv -o target/m87.csv
echo '7710f9a5c830ded0749e4f52ced75438435faf8bfb0b6e11b9e3adec25489b92  target/m87.csv' | sha256sum -c -
rustc --edition 2021 -O tools/eht.rs -o target/eht
target/eht < target/m87.csv > crates/radio/data/m87.csv
```

</details>

<details>
<summary><strong>Regenerate GPU shaders, plasma profiles, stars and camera previews</strong></summary>

**Shaders.** Edit the Rust sources under `gpu/shader` and `crates/optics`, not the generated `horizon.wgsl` and `transfer.wgsl`. Install [SPIRV-Tools](https://github.com/KhronosGroup/SPIRV-Tools) on `PATH` (`sudo apt install spirv-tools` on Ubuntu or `sudo pacman -S spirv-tools` on Arch), then run:

```sh
rustup toolchain install nightly-2026-08-15 --profile minimal --component rust-src,rustc-dev,llvm-tools
cargo +nightly-2026-08-15 run --locked --manifest-path gpu/compiler/Cargo.toml
```

**Plasma.** Extract `GRMHD/MAD2TC_R0_27m20/PP/postprocess.npz` from the [Salas et al. archive](https://doi.org/10.5281/zenodo.14793884). With `postprocess.npz` in the repository root:

```sh
mkdir -p target/mad-profiles
unzip -o postprocess.npz -d target/mad-profiles
rustc --edition 2021 -O tools/plasma.rs -o target/pack-plasma
(cd target/mad-profiles && ../pack-plasma) > crates/optics/src/mad.bin
```

**Stars.** The catalog is only required to regenerate `stars.bin`.

```sh
curl -fL https://raw.githubusercontent.com/astronexus/HYG-Database/main/hyg/CURRENT/hygdata_v41.csv -o target/hygdata_v41.csv
cargo run --locked --release --manifest-path tools/sky/Cargo.toml -- target/hygdata_v41.csv crates/optics/src/stars.bin
```

**Camera previews.** Render all four presets with the CLI and convert to WebP with ImageMagick.

```sh
render_view() {
    name=$1
    shift
    cargo run --locked --release -p horizon-cli -- render --disk volume --samples 4 "$@" -o "target/$name.png" &&
        magick "target/$name.png" -quality 94 "static/$name.webp"
}
render_view preview --width 1920 --height 1200
render_view pole --width 800 --height 500 --spin 0.6 --radius 32 --inclination 12 --fov 61
render_view kerr --width 800 --height 500 --spin 0.96 --radius 18 --inclination 65 --fov 56
render_view rim --width 800 --height 500 --spin 0 --radius 34 --inclination 87 --fov 34
```

Rebuild with `trunk build --release --locked` after regenerating embedded assets.

</details>
