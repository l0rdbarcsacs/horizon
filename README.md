# HORIZON

[Open the simulator](https://horizon.cerberus.cl/) · [Reproduce the flash experiment](#hz-001-one-flash-two-arrivals) · [Run locally](#run-locally)

Explore a rotating black hole from a moving observer’s frame. Trace the light reaching a single pixel, compare coordinate time with the observer’s clock, or follow one flash along two paths around the hole.

[![HORIZON render showing the black hole’s shadow and the lensed arcs of the accretion disk](static/preview.webp)](https://horizon.cerberus.cl/)

## Explore a scene

- **Flight:** Drag to orbit, scroll or pinch to zoom. Use `W`/`S` to approach or recede, `A`/`D` to orbit, arrow keys to look around and `+`/`−` to zoom. On small screens, open **Controls** to adjust the camera.
- **Lab:** Click or tap the image to pause and trace a ray. Press `Enter` with the view focused to inspect the center. Compare the path, disk crossings and final fate.
- **Experiments:** Select HZ-001 through HZ-015. Press `Space` to pause or resume, scrub the timeline and compare the clocks.
- **Share** copies a link to the view. **Export** saves a display PNG, linear HDR OpenEXR, simulation state as JSON or the inspected ray’s samples as CSV.

## Rendering on your device

The status readout shows the active backend and canvas size. On capable WebGPU devices, a Rust-GPU compute shader traces the ray map in 8 × 8 workgroups. WebGL 2 and devices without the required compute support run the same ray calculation in a fragment shader. If initialization fails or a device is lost, the browser tries the next backend: WebGPU → WebGL 2 → WASM CPU. The CPU renders a coarse preview and refines it in slices. **Canvas unavailable** means no rendering path could start.

GPU quality controls the work per frame. **Fast** uses the smallest pixel budget for navigation, **Balanced** spends more on detail, and **High** allows the largest map. Resolution adapts during motion; pause to let the view refine.

**Benchmark** reports browser frame intervals and CPU time spent in the draw call, not GPU execution time. CPU updates may cover only part of an image. Export JSON to compare timings, backends and actual resolutions across runs.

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

For a static release, run `trunk build --release --locked`. Trunk compiles the `horizon-web` binary to WebAssembly and generates the browser glue. Publish **all of `dist/`**, including the hashed `.wasm` binary, assets and `_headers`. Serve Wasm as `application/wasm`; missing assets must return 404, not the HTML shell. [Wrangler configuration](wrangler.jsonc) targets `horizon.cerberus.cl`.

## HZ-001: One flash, two arrivals

[Open HZ-001 online](https://horizon.cerberus.cl/?mode=experiments&experiment=1). A static source at 12 gravitational radii flashes once. A static observer at 6 gravitational radii sees it along two paths sweeping 170° and 190° around a nonrotating hole. For **4 million solar masses**, the second image arrives **33.7198493827 s** after the first on the observer’s clock.

The measurable delay is the difference between arrival times on one local clock (proper time `τ`), not either ray’s coordinate travel time `t`. To compare clocks outside the app, export JSON: multiply `time` (coordinate) or `proper` (observer) by `constants.tg_seconds` to get seconds. HZ-001 also reports `flash.observer_delay_seconds`.

```sh
cargo run --locked --release -p horizon-cli -- flash --mass 4000000
```

The CLI compares the [flash solver](crates/physics/src/flash.rs) with an [independent 192-bit reference calculation](crates/reference/src/lib.rs) using Carlson symmetric elliptic integrals. It reports `observer_delay_seconds`, `absolute_error_tg` and `validated`. Validation requires agreement within 10⁻⁶ gravitational time units, the analytic delay bounds and the expected frequency ratio √5/2.

### Trace, render and compare

```sh
cargo run --release -p horizon-cli -- ray --spin 0.9 --inclination 75 --u -0.4 --v 0.1 -o path.csv
cargo run --release -p horizon-cli -- render --precision f32 --width 1920 --height 1080 --samples 4 -o scene.png
cargo run --release -p horizon-cli -- render --precision f64 --width 128 --height 72 --disk thin -o reference.exr
cargo run --release -p horizon-cli -- benchmark --width 64 --height 36 --frames 4 --sweep 12
```

CLI camera angles are in degrees; ray samples use radians. Distances use `r_g = GM/c²` and times use `t_g = GM/c³` unless labeled in seconds. The native benchmark compares `f32` rendering budgets against the same rays traced in `f64`.

## What the image measures

The [Rust ray tracer](crates/physics/src/ray.rs) follows null geodesics backward from a finite observer in Kerr spacetime. Lab uses adaptive `f64` integration in Mino time. The [interactive renderer](crates/optics/src/transfer.rs) uses bounded `f32` integration and retains at most two disk crossings. Near the shadow boundary, a small numerical difference can change the number of turns or the inferred fate. An unresolved ray is not evidence of capture.

The disk uses prescribed circular motion and [modeled emission](crates/optics/src/light.rs), not a GRMHD simulation. **Scientific** uses the dimensionless Novikov–Thorne radial flux (Page–Thorne solution with zero torque at the ISCO), multiplied by `g⁴` for bolometric brightness, where `g` is observed frequency divided by emitted frequency. **Cinematic** uses stylized temperature and turbulence. Neither profile is calibrated to a real source.

The sky is a projected star catalog, not a reconstruction of a particular black hole’s surroundings. For background, see [Gralla, Holz & Wald on shadows and photon rings](https://arxiv.org/abs/1906.00873).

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

The check exercises asset loading, playback, ray inspection, mode navigation, experiments, sharing and a benchmark. It writes `horizon-smoke.png`.

## Optional: regenerate bundled assets

**GPU shaders.** Edit the [Rust shader](gpu/shader/src/lib.rs) and shared [optics](crates/optics/src), not the generated WGSL. The isolated [compiler](gpu/compiler/src/main.rs) uses Rust-GPU and Naga to generate and validate `horizon.wgsl` (render passes) and `transfer.wgsl` (compute) in `crates/web/src/`. Install [SPIRV-Tools](https://github.com/KhronosGroup/SPIRV-Tools) on `PATH` (`sudo apt install spirv-tools` on Ubuntu or `sudo pacman -S spirv-tools` on Arch), then run:

```sh
rustup toolchain install nightly-2026-08-15 --profile minimal --component rust-src,rustc-dev,llvm-tools
cargo +nightly-2026-08-15 run --locked --manifest-path gpu/compiler/Cargo.toml
```

**Star atlas.** The [sky baker](tools/sky/src/main.rs) projects [HYG v4.1](https://github.com/astronexus/HYG-Database/tree/main/hyg) J2000 positions, apparent magnitudes and color indices into a 1280 × 640 HDR atlas, excluding the Sun. The catalog and adapted atlas are [CC BY-SA 4.0](static/catalog-LICENSE.txt).

```sh
curl -fL https://raw.githubusercontent.com/astronexus/HYG-Database/main/hyg/CURRENT/hygdata_v41.csv -o hygdata_v41.csv
cargo run --locked --release --manifest-path tools/sky/Cargo.toml -- hygdata_v41.csv crates/optics/src/stars.bin
```

Trunk embeds both shaders and `crates/optics/src/stars.bin` in the generated Wasm binary. After regenerating assets, rebuild with `trunk build --release --locked` and deploy the new `dist/` together.
