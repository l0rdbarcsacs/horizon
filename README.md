# HORIZON

[Fly](https://horizon.cerberus.cl/) · [Observe](https://horizon.cerberus.cl/?mode=observatory) · [Infer](https://horizon.cerberus.cl/?mode=oracle) · [Native Vulkan](#titan-native-vulkan) · [Run locally](#run-locally)

Explore a rotating black hole from a moving observer’s frame. Trace the light reaching a single pixel, compare coordinate time with the observer’s clock, or follow one flash along two paths around the hole.

[![HORIZON render showing the black hole’s shadow and the lensed arcs of the accretion disk](static/preview.webp)](https://horizon.cerberus.cl/)

## Explore a scene

- **Flight:** Drag to orbit, scroll or pinch to zoom. Open **Controls** with `C`. Select **Volume** to adjust plasma density and scale height, or **Opaque** for the original surface disk.
- **Free flight:** Drag or use arrow keys to look. Move forward/back with `W`/`S`, strafe with `A`/`D`, rise/descend with `R`/`V` and roll with `Q`/`E`. Hold the corresponding pad controls on a touch screen. These are changes of viewpoint, not a physical rocket trajectory. The separate orbit and free-fall observers determine measured velocities.
- **[Echoes](https://horizon.cerberus.cl/?mode=echoes):** Emit one flash and drag the coordinate map to change perspective. Jump to either arrival, scrub back to emission, or switch to **Observer sky** to see where the two images appear. Change the source separation or mass in **Controls**. Export the diagram as SVG or both time-stamped paths as CSV or JSON.
- **Views:** Choose **First light**, **Polar orbit**, **Frame dragging** or **Edge on** to start in Flight with a preset camera. Each preset resets the clock and keeps your quality setting.
- **Focus:** Press `F` or use the button in the view to hide the controls and readouts. Press `Esc` or `F` to bring them back.
- **Lab:** Click or tap the image to pause and trace a ray. Press `Enter` with the view focused to inspect the center. Compare the path, disk crossings and final fate.
- **Experiments:** Select HZ-001 through HZ-015. Press `Space` to pause or resume, scrub the timeline and compare the clocks.
- **Share** copies a link to the view. **Export** saves a display PNG, scene-linear HDR OpenEXR, simulation state as JSON or the inspected ray’s samples as CSV.

### Export a still image

The browser takes a snapshot of the scene settings when you start a PNG or OpenEXR export and renders a new image. It keeps the viewing area’s aspect ratio, including in portrait orientation.

- **Display** uses the stage’s CSS width and height multiplied by the browser’s device pixel ratio, not the live canvas resolution, which may be reduced during motion.
- **HD** targets **1,920 px** on the longer edge and **4K** targets **3,840 px**. All three sizes are limited to **4,096 × 2,160 pixels in total** and **16,384 px per edge**. A square 4K export, for example, will have a shorter edge than requested.

Choose **1**, **4** or **9** samples per pixel. The browser traces these rays on the CPU and averages them in linear light. More samples can smooth narrow arcs but take longer to render. PNG applies exposure and the selected display transform. OpenEXR stores scene-linear RGB before exposure or tone mapping. Neither format copies the GPU’s live antialiasing or bloom.

## Rendering on your device

The status readout shows the active backend and canvas size. On capable WebGPU devices, a Rust-GPU compute shader traces the ray map in 8 × 8 workgroups. WebGL 2 and devices without the required compute support run the same ray calculation in a fragment shader. If initialization fails or a device is lost, the browser tries the next backend: WebGPU → WebGL 2 → WASM CPU. The CPU renders a coarse preview and refines it in slices. **Canvas unavailable** means no rendering path could start.

**Fast** uses the smallest live pixel budget, **Balanced** allows more detail, and **High** traces the largest ray map when the device permits. For a still view, select **High**, press `Space` to pause and leave the camera steady. The GPU progressively combines subpixel samples to smooth disk edges and narrow arcs. Moving the camera or resuming playback restarts refinement. Touch devices and software renderers use smaller pixel budgets.

During live playback in the **Cinematic** view on hardware GPUs, **Balanced** and **High** trace extra subpixel rays only near sharp transitions, such as where neighboring rays switch from capture to escape. The renderer averages the light before tone mapping and smooths edges in the tone-mapped image. Software GPUs use a single plasma column with a simpler spiral texture, omit live retracing and bloom, and retain progressive sampling when paused. **Scientific** skips these cinematic effects. The WASM CPU preview does not run the GPU postprocessing passes.

**Benchmark** separates browser frame intervals, CPU draw-call times and GPU samples. Where WebGPU timestamp queries or WebGL 2 disjoint timers are available, GPU time spans a fresh ray map through display shading, not presentation. Readback is asynchronous; unavailable or disjoint results are not counted. CPU updates may cover only part of an image. Export JSON to compare timings, backends and actual resolutions across runs.

## Run locally

Start with [rustup](https://rustup.rs/) and a native linker. Run commands from the repository root. The stable build uses the checked-in shaders and binary star atlas; neither nightly Rust nor a catalog download is required.

```sh
git clone https://github.com/l0rdbarcsacs/horizon.git
cd horizon
rustup toolchain install 1.100.1 --profile minimal --component rustfmt,clippy --target wasm32-unknown-unknown
cargo install --locked --version 0.22.2 trunk
cargo install --locked --version 0.2.130 wasm-bindgen-cli
trunk serve --release --locked
```

Open [127.0.0.1:8137](http://127.0.0.1:8137/). Append `?engine=webgl2` to skip WebGPU or `?engine=cpu` to try software rendering. Use localhost or HTTPS for WebGPU and clipboard access.

For a static release, run `trunk build --release --locked`. Trunk compiles the `horizon-web` binary to WebAssembly and generates the browser glue. Publish **all of `dist/`**, including `pkg/`, `static/` and the generated `_headers`. Only the fingerprinted files present in `pkg/` receive immutable caching. Serve Wasm as `application/wasm`; missing assets must return 404 without immutable caching, not the HTML shell. [Wrangler configuration](wrangler.jsonc) targets `horizon.cerberus.cl`.

## TITAN: native Vulkan

Use a Vulkan-capable GPU and driver. Linux windows support Wayland and X11. For a display-free benchmark, `--headless` renders a fixed sequence, waits for the last GPU submission and prints JSON. It excludes startup, warmup and PNG readback. `--sweep` changes the camera every frame to prevent reuse of a stationary ray map. This is throughput, not the refresh rate of a window.

```sh
cargo build --locked --release -p horizon-titan -p horizon-cli
target/release/horizon-titan --spin 0.78 --disk volume --quality 2
target/release/horizon-titan --headless --width 1920 --height 1080 --frames 120 --warmup 10 --quality 1 --disk volume --sweep 12
```

Drag or use the arrows to orbit, right-drag to look, scroll to zoom, use `W`/`S` to move in/out and `Z`/`X` to roll. `F` switches to free flight: drag to look, move with `WASD`, descend/rise with `Q`/`E` and hold `Shift` to boost. `Space` pauses time, `R` resets, `P` takes a PNG and `Esc` closes the window.

### From browser to 8K or a camera path

In Flight, use **Export → JSON** to save a scene. Give two snapshots with the same disk, display profile and quality the names `start.json` and `end.json`. A scene supplies the camera and material settings, not the output dimensions. The Vulkan viewer uses the interactive shader; the offline CLI traces the individual rays on the CPU.

```sh
target/release/horizon-titan --scene start.json --paused
target/release/horizon-cli render --scene start.json --preset 8k --samples 1 -o still.png
target/release/horizon-cli render --scene start.json --width 96 --height 54 --samples 1024 -o detail.exr
target/release/horizon-cli render --scene start.json --scene end.json --frames 24 --preset hd -o shot.png
```

The sequence runs from `shot-00000.png` through `shot-00023.png` and refuses to replace existing frames. Repeat `--scene` for more keyframes. Orientation follows the shorter angular arc; radius interpolates relative to the event horizon. This is a camera move, not a solved observer trajectory.

`--samples` accepts perfect squares from 1 to 1,024. Start with a small preview: 7,680 × 4,320 at 1,024 samples means **33,973,862,400 rays** for a single frame. PNG is display-referred; EXR stores linear RGB before exposure.

## OBSERVATORY and ORACLE

1. Open [Observatory](https://horizon.cerberus.cl/?mode=observatory) and compare the injected source with the restored map. Disable a station to see which spatial frequencies disappear and how the dirty beam changes. **Live sky** returns to the visual black hole.
2. Select **Open Oracle → Fit model**. Compare the posterior intervals with the injected values. Inspect the mass–spin correlation, residuals and convergence warning. Increase the number of draws if the chains disagree. **Cancel fit** stops sampling and keeps the measurements.
3. Export **Observation JSON**, then load it in **Controls** on another device or supply it to `infer`. The file carries calibrated complex samples, not the injected mass, spin or inclination. Imported files stay local and are not encoded in share links.

```sh
cli=target/release/horizon-cli
$cli observe --target sgra --mass 4220000 --spin 0.39 --inclination 53.5 --sigma 0.02 --seed 5678 -o observed.json --csv measurements.csv --image source.png
$cli reconstruct -i observed.json --iterations 80 --dirty dirty.png --beam beam.png --residual clean-residual.png -o restored.png
$cli infer -i observed.json --draws 512 --seed 91 -o posterior.json --csv samples.csv --image fit-residual.png
$cli observe --target m87 --eht public.csv -o simulated-m87.json
```

**Measurement model.** This is a synthetic radio experiment, not a Fourier transform of the cinematic RGB sky. A 64 × 64 Kerr image spans 36 gravitational radii and models a stationary equatorial emitter with 1 Jy compact flux. The target sets the distance (Sgr A*: 8.2 kpc; M87*: 16.8 Mpc). Eight sites, including ALMA and APEX in Chile, sample projected baselines as Earth rotates. The complex Fourier convention is `exp(-2πi(ux + vy))`, east right and north up. JSON uses Gλ for `u,v` and Jy for `re,im,sigma`; `sigma` is the independent Gaussian RMS of **each** quadrature. Supply only measured rows, not their conjugates. Imaging uses natural weights and Högbom CLEAN. The restoring beam, rather than the exported PNG dimensions, sets the angular resolution.

**Inference limits.** ORACLE compares the visibilities, not the CLEAN map, with an interpolated atlas of 300 Kerr models. Four Metropolis–Hastings chains discard 192 warmup steps each. The browser uses sampler seed 2027, independent of the thermal noise seed. Priors are uniform in mass (70–130% of the target reference), signed spin (−0.9 to +0.9) and cos(inclination) (15°–85°). The likelihood adds 0.015 Jy per component in quadrature for interpolation uncertainty. The reported estimates are marginal medians, not necessarily a joint maximum. Check the 16–84% intervals, split R̂ and residuals. The fixed flux, geometry, emission law and phase calibration make these **conditional** estimates. Agreement between chains does not establish a unique physical solution.

**Public comparison.** The [M87* view](https://horizon.cerberus.cl/?mode=observatory&radio_target=m87) compares a simulated model with 8,058 [EHT-HOPS network-calibrated Stokes I measurements](https://github.com/eventhorizontelescope/2019-D01-01/tree/27ae76aacb9067a83388395c3826012b97aac371) from April 11, 2017 ([PDDL](https://github.com/eventhorizontelescope/2019-D01-01/blob/27ae76aacb9067a83388395c3826012b97aac371/LICENSE.txt), [methods](https://doi.org/10.3847/2041-8213/ab0c57)). The two amplitude profiles are normalized separately at short baselines. The public data are **not** phase-calibrated inputs to ORACLE. The M87* JSON above contains simulated data; only `public.csv` contains the comparison.

**Optional neural initialization.** The isolated [Burn/WGPU tool](tools/oracle) trains a small surrogate on this observation, reports holdout error and scores 32,768 proposals. The atlas rechecks candidates against the unassisted starting point. Only the physical likelihood determines Metropolis acceptance. A compatible GPU is required for this tool, not for browser or CLI inference.

```sh
cargo run --locked --manifest-path tools/oracle/Cargo.toml -- -i observed.json --seed 91 --draws 512 -o accelerated.json
```

## HZ-001: One flash, two arrivals

[Open HZ-001 online](https://horizon.cerberus.cl/?mode=experiments&experiment=1). A static source at 12 gravitational radii flashes once. A static observer at 6 gravitational radii sees it along two paths sweeping 170° and 190° around a nonrotating hole. For **4 million solar masses**, the second image arrives **33.7198493827 s** after the first on the observer’s clock.

The measurable delay is the difference between arrival times on one local clock (proper time `τ`), not either ray’s coordinate travel time `t`. To compare clocks outside the app, export JSON: multiply `time` (coordinate) or `proper` (observer) by `constants.tg_seconds` to get seconds. HZ-001 also reports `flash.observer_delay_seconds`.

**Echoes** starts its clock at emission; the fixed HZ-001 exercise starts at arrival A. In Echoes the source sweeps from 145° to 179.9° around the hole. Each path is computed from the turning-point solution, not drawn as a spline. Rotating the map changes only the projection. At fixed geometry, doubling the mass doubles the delay in seconds. The two paths lie in one equatorial plane; the 3D coordinate map is not the view through a telescope.

```sh
cargo run --locked --release -p horizon-cli -- flash --mass 4000000
```

The CLI compares the [flash solver](crates/physics/src/flash.rs) with an [independent 192-bit reference calculation](crates/reference/src/lib.rs) using Carlson symmetric elliptic integrals. It reports `observer_delay_seconds`, `absolute_error_tg` and `validated`. Validation requires agreement within 10⁻⁶ gravitational time units, the analytic delay bounds and the expected frequency ratio √5/2.

### Trace, render and compare

```sh
cargo run --release -p horizon-cli -- ray --spin 0.9 --inclination 75 --u -0.4 --v 0.1 -o path.csv
cargo run --release -p horizon-cli -- render --precision f32 --disk volume --thickness 0.065 --opacity 1 --roll 12 --width 1920 --height 1080 --samples 4 -o scene.png
cargo run --release -p horizon-cli -- render --precision f64 --width 128 --height 72 --disk thin -o reference.exr
cargo run --release -p horizon-cli -- benchmark --width 64 --height 36 --frames 4 --sweep 12
```

CLI camera angles are in degrees; ray samples use radians. Distances use `r_g = GM/c²` and times use `t_g = GM/c³` unless labeled in seconds. The native benchmark compares `f32` rendering budgets against the same rays traced in `f64`.

## What the image measures

The [Rust ray tracer](crates/physics/src/ray.rs) follows null geodesics backward from a finite observer in Kerr spacetime. Lab uses adaptive `f64` integration in Mino time. The [interactive renderer](crates/optics/src/transfer.rs) uses bounded `f32` integration and retains at most two disk crossings. Near the shadow boundary, a small numerical difference can change the number of turns or the inferred fate. An unresolved ray is not evidence of capture.

**Volume** integrates emission and absorption through a finite-height plasma along the curved ray, including paths that graze the disk without crossing its midplane. It uses prescribed circular motion, retarded turbulent structure and a frequency-shifted thermal spectrum sampled in three broad bands. The controls change the extinction multiplier and the scale height relative to radius. The native `f64` option traces a separate high-precision orbit and evaluates the same single-precision material along it. Surface-only crossing errors do not apply to volume benchmarks; compare ray fates and radiance instead.

The volume envelope uses 13 radial snapshots adapted from [Salas et al. (2025), MAD2TC_R0_27m20](https://doi.org/10.5281/zenodo.14793884) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), [paper](https://doi.org/10.1093/mnras/staf240)). Density, H/r, electron temperature and magnetic energy are normalized against 512 late-time samples and limited in amplitude. One interpolated envelope is used per frame over the 120 gravitational time units of playback. These are radial diagnostics, not full 3D fluid dumps. Local filaments and color are modeled; the browser does not solve GRMHD.

**Scientific** uses the dimensionless Novikov–Thorne surface flux (Page–Thorne solution with zero torque at the ISCO), multiplied by `g⁴` for bolometric brightness, where `g` is observed frequency divided by emitted frequency. It treats Volume as an opaque plane and ignores the plasma controls. Neither profile is calibrated to a real source.

In **Cinematic**, the cold outer disk fades to let the sky show through, but only along rays that escape. This is part of the scene, not a screen effect. In **Scientific**, an opaque disk still blocks the sky at the first crossing, even where the disk emits little light.

The sky combines projected catalog stars with a procedural background in **Cinematic**. It is not a reconstruction of a particular black hole’s surroundings. For background, see [Gralla, Holz & Wald on shadows and photon rings](https://arxiv.org/abs/1906.00873).

## Tests and browser smoke check

```sh
cargo test --locked --workspace
cargo build --locked --release -p horizon-web --bin horizon-web --target wasm32-unknown-unknown
```

With the app served, launch a separate Chromium session in another terminal:

```sh
chromium --headless --remote-debugging-address=127.0.0.1 --remote-debugging-port=9222 --user-data-dir="$(mktemp -d)" about:blank
```

In a third terminal, run the [browser check](tools/smoke/src/main.rs). Keep its tab active for clipboard and timing checks. To check the public deployment, replace only the first URL with `https://horizon.cerberus.cl/`.

```sh
cargo run --locked --manifest-path tools/smoke/Cargo.toml -- http://127.0.0.1:8137/ http://127.0.0.1:9222
```

The check exercises asset loading, playback, ray inspection, experiments, sharing, imaging, a posterior fit and a benchmark. It writes `horizon-smoke.png`.

## Optional: regenerate bundled assets

**Radio data.** Both inputs are bundled. To regenerate the atlas locally and repack the public amplitude data from the pinned EHT release:

```sh
cargo run --locked --release -p horizon-radio --example bake -- crates/radio/data/kerr.bin
curl -fsSL https://raw.githubusercontent.com/eventhorizontelescope/2019-D01-01/27ae76aacb9067a83388395c3826012b97aac371/csv/SR1_M87_2017_101_hi_hops_netcal_StokesI.csv -o target/m87.csv
echo '7710f9a5c830ded0749e4f52ced75438435faf8bfb0b6e11b9e3adec25489b92  target/m87.csv' | sha256sum -c -
rustc --edition 2021 -O tools/eht.rs -o target/eht
target/eht < target/m87.csv > crates/radio/data/m87.csv
```

**GPU shaders.** Edit the [Rust shader](gpu/shader/src/lib.rs) and shared [optics](crates/optics/src), not the generated WGSL. The isolated [compiler](gpu/compiler/src/main.rs) uses Rust-GPU and Naga to generate and validate `horizon.wgsl` (rendering, accumulation and display passes) and `transfer.wgsl` (compute) in `crates/web/src/`. Install [SPIRV-Tools](https://github.com/KhronosGroup/SPIRV-Tools) on `PATH` (`sudo apt install spirv-tools` on Ubuntu or `sudo pacman -S spirv-tools` on Arch), then run:

```sh
rustup toolchain install nightly-2026-08-15 --profile minimal --component rust-src,rustc-dev,llvm-tools
cargo +nightly-2026-08-15 run --locked --manifest-path gpu/compiler/Cargo.toml
```

**Plasma profiles.** From the [Salas et al. archive](https://doi.org/10.5281/zenodo.14793884), extract `GRMHD/MAD2TC_R0_27m20/PP/postprocess.npz`. Unzip this NPZ into a separate directory. To reproduce the embedded profile table:

```sh
rustc --edition=2021 -O tools/plasma.rs -o target/pack-plasma
packer="$PWD/target/pack-plasma"
(cd /path/to/unpacked-npz && "$packer") > crates/optics/src/mad.bin
```

**Star atlas.** The [sky baker](tools/sky/src/main.rs) projects [HYG v4.1](https://github.com/astronexus/HYG-Database/tree/main/hyg) J2000 positions, apparent magnitudes and color indices into a 2048 × 1024 HDR atlas, excluding the Sun. It stores the atlas as a compressed sparse pack in `stars.bin`. The catalog and adapted atlas are [CC BY-SA 4.0](static/catalog-LICENSE.txt).

```sh
curl -fL https://raw.githubusercontent.com/astronexus/HYG-Database/main/hyg/CURRENT/hygdata_v41.csv -o hygdata_v41.csv
cargo run --locked --release --manifest-path tools/sky/Cargo.toml -- hygdata_v41.csv crates/optics/src/stars.bin
```

**Camera previews.** Render each **Views** preset with the Rust CLI and convert its PNG to WebP with ImageMagick. The default camera is **First light**.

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

Trunk embeds both shaders and `crates/optics/src/stars.bin` in the generated Wasm binary. After regenerating assets, rebuild with `trunk build --release --locked` and deploy the new `dist/` together.
