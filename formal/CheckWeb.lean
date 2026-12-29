import Checks.Support

/-!
Run `lake env lean --run CheckWeb.lean /dir` on the browser's `download::manifest` exports
`/dir/1.json` through `/dir/15.json`. For each HZ-001 through HZ-015, load
`?mode=experiments&experiment=N&playing=0&u=0&v=0` and export without moving the camera.
These are numerical consistency checks of `experiments::preset`, `State::from_url` and
`ray::trace`, not proofs of the integrator or checks of rendered pixels.
-/

namespace Checks.Web

open Lean (Json)

private def text (j : Json) (key : String) : IO String := do
  IO.ofExcept (← field j key).getStr?

private def sq (x : Rat) : Rat := x * x
private def tol : Rat := 1 / 10000000000
private def pi : Rat := 3141592653589793 / 1000000000000000
private def radians (deg : Rat) : Rat := deg * pi / 180

-- Degree 19 on |x| ≤ π/2; the first omitted term is below 3e-16.
private def sine (x : Rat) : Rat := Id.run do
  let x2 := sq x
  let mut s : Rat := 1
  for k in ([18, 16, 14, 12, 10, 8, 6, 4, 2] : List Rat) do
    s := 1 - x2 * s / (k * (k + 1))
  return x * s

-- Radius, inclination and vertical field of view in the initial preset (angles in degrees).
private def presets : Array (Rat × Rat × Rat) := #[
  (6, 90, 140), (6, 66, 118), (30, 90, 45), (8, 75, 112), (18, 90, 55),
  (24, 78, 58), (5, 72, 125), (18, 64, 62), (12, 74, 94), (8, 62, 112),
  (30, 75, 40), (12, 40, 86), (20, 83, 48), (24, 72, 9), (16, 78, 62)]

private def checkGeometry (a h edge p : Rat) : IO Unit := do
  requireThat (decide (0 ≤ a ∧ a < 1 ∧ 1 < h ∧ h < p ∧ p < edge)) "exterior orbit order"
  near (sq (h - 1)) (1 - sq a) tol "outer horizon"
  -- Keep the sign of each unsquared positive-φ equation to exclude the opposite branch.
  let rootTerm := 6 * edge + 3 * sq a - sq edge
  requireThat (decide (a * rootTerm ≥ 0 ∧ a * (3 - p) ≥ 0)) "orbit branches"
  near (sq rootTerm) (64 * sq a * edge) tol "ISCO stability equation"
  near (p * sq (3 - p)) (4 * sq a) tol "equatorial photon orbit"
  if a == 0 then
    near edge 6 tol "Schwarzschild ISCO"
    near p 3 tol "Schwarzschild photon sphere"
  else
    requireThat (decide (h < 2 ∧ p < 3 ∧ edge < 6)) "Kerr prograde radii"

private def checkCamera (n : Nat) (cam first : Json) (a r e l q : Rat) : IO Unit := do
  let (radius, inclination, view) := presets[n - 1]!
  let theta ← num cam "inclination"
  let fov ← num cam "fov"
  let pitch ← num cam "pitch"
  let yaw ← num cam "yaw"
  let v ← num cam "velocity"
  let w ← num cam "radial"
  requireThat (r == radius) "preset radius"
  near theta (radians inclination) tol "preset inclination"
  if n == 1 then
    -- The two-image view is fitted to the stage before the center is selected.
    requireThat (decide (radians view - tol ≤ fov ∧ fov ≤ radians 170 + tol)) "flash FOV"
  else
    near fov (radians view) tol "preset FOV"
  near (← num cam "azimuth") 0 tol "initial azimuth"
  near (← num cam "roll") 0 tol "initial roll"
  let pitchDeg : Rat := match n with | 6 => -13 / 2 | 11 => -15 / 2 | 15 => -19 | _ => 0
  near pitch (radians pitchDeg) tol "preset pitch"
  if n == 3 || n == 5 || n == 14 then
    requireThat (decide (0 < yaw ∧ yaw < pi / 2)) "inward aim"
  else
    let yawDeg : Rat := match n with | 6 => -15 | 11 => 21 / 2 | _ => 0
    near yaw (radians yawDeg) tol "preset yaw"
  near (← num first "r") r tol "launch radius"
  near (← num first "theta") theta tol "launch latitude"
  near (← num first "phi") 0 tol "launch azimuth"
  let sin2 := sq (sine theta)
  let delta := sq r - 2 * r + sq a
  let sigma := sq r + sq a * (1 - sin2)
  let area := sq (sq r + sq a) - sq a * delta * sin2
  let omega := 2 * a * r / area
  let invGamma2 := 1 - sq v - sq w
  let clock2 := delta * sigma / area * invGamma2
  requireThat (decide (0 < invGamma2 ∧ 0 < clock2 ∧ clock2 < 1)) "timelike clock"
  if n == 9 then
    requireThat (decide (w < 0 ∧ v = 0)) "inward free fall"
    near (r * sq w) 2 tol "free-fall speed"
    near e (1 + w) tol "radial free-fall photon energy"
  else if n == 15 then
    requireThat (decide (v > 0 ∧ w = 0 ∧ l > 0)) "positive orbital motion"
    near ((r - 2) * sq v) sin2 tol "fixed-latitude orbital speed"
  else
    requireThat (v == 0 && w == 0) "ZAMO speed"
  -- Only HZ-009 has radial motion (straight inward); HZ-015 has zero azimuthal aim.
  near (sq ((e - omega * l) * invGamma2)) (clock2 * sq (1 + w)) tol "launch energy"
  let polar ← num first "ptheta"
  let pitch2 := sq (sine pitch)
  let kp2 := if n == 15 then sq v / invGamma2 else sq (sine yaw) * (1 - pitch2)
  requireThat (decide (polar * pitch ≥ 0 ∧ yaw * l ≤ 0)) "launch momentum signs"
  near (sq polar) (sigma * pitch2) tol "polar launch momentum"
  near (sq l) (sin2 * area / sigma * kp2) tol "axial launch momentum"
  near q (sq polar + (1 - sin2) * (sq l / sin2 - sq (a * e))) tol "Carter constant"

private def checkPath (ray : Json) (fate : String) (a h e l q : Rat) : IO Json := do
  let steps ← IO.ofExcept (← field ray "steps").getNat?
  let points ← IO.ofExcept (← field ray "points").getArr?
  let residual ← num ray "residual"
  let err ← num ray "error"
  requireThat (decide (0 < steps ∧ steps ≤ 2048 ∧ points.size = steps + 1)) "trace size"
  requireThat (decide (0 ≤ residual ∧ residual ≤ 1 / 10000000 ∧ err ≥ 0)) "ray diagnostics"
  let k := q + sq (l - a * e)
  let mut time : Rat := 0
  let mut distance : Rat := 0
  for point in points, i in [:points.size] do
    let t ← num point "t"
    let affine ← num point "affine"
    let r ← num point "r"
    let theta ← num point "theta"
    let _ ← num point "phi"
    let pr ← num point "pr"
    let polar ← num point "ptheta"
    if i == 0 then
      requireThat (t == 0 && affine == 0 && decide (pr > 0)) "inward launch event"
    else
      requireThat (decide (t < time ∧ affine > distance)) s!"backward step {i}"
    time := t
    distance := affine
    requireThat (decide (h < r ∧ 0 ≤ theta ∧ theta ≤ pi + tol)) s!"sample {i} coordinates"
    let d := 1 - 2 / r + sq a / sq r
    -- Divide the radial potential by r⁴ to keep the escape sphere well scaled.
    let potential := sq (e + a * (a * e - l) / sq r) - d * k / sq r
    near (sq (d * pr)) potential (1 / 1000000) s!"sample {i} radial potential"
    requireThat (decide (sq polar ≤ q + sq (a * e) + 1 / 1000000)) s!"sample {i} polar bound"
  let last := points[steps]!
  let endR ← num last "r"
  let endPr ← num last "pr"
  let turns ← num ray "turns"
  let phi ← num last "phi"
  near turns ((if phi < 0 then -phi else phi) / (2 * pi)) tol "azimuthal winding"
  match fate with
  | "Captured" =>
    requireThat (decide (endPr > 0 ∧ endR - h < 2 / 1000000)) "capture boundary"
  | "Escaped" =>
    requireThat (decide (endPr < 0 ∧ endR > 1000000000)) "escape boundary"
  | _ => throw (IO.userError "unresolved or unknown ray fate")
  return points[0]!

private def checkHits (n : Nat) (ray : Json) (edge e l : Rat) : IO Unit := do
  let hits ← IO.ofExcept (← field ray "hits").getArr?
  if n == 6 || n == 15 then requireThat (!hits.isEmpty) "missing disk crossing"
  if n == 11 then requireThat (hits.size == 2) "expected two disk crossings"
  let mut previous : Rat := 0
  for hit in hits do
    let r ← num hit "r"
    let g ← num hit "g"
    let delay ← num hit "delay"
    let _ ← num hit "phi"
    requireThat (decide (edge ≤ r ∧ r ≤ 90 ∧ 0 < g ∧ previous < delay)) "disk hit domain"
    previous := delay
    if n == 6 || n == 11 || n == 15 then
      -- Schwarzschild circular emitter: g²(E − Lz/r^(3/2))² = 1 − 3/r.
      let r3 := r * sq r
      let cross := sq g * (sq e + sq l / r3) - (1 - 3 / r)
      requireThat (decide (cross * l ≥ 0)) "Doppler branch"
      near (sq cross) (sq (2 * sq g * e * l) / r3) tol "disk frequency ratio"

private def checkFlash (flash : Json) (tg : Rat) : IO Unit := do
  let a ← field flash "a"
  let b ← field flash "b"
  for image in [a, b] do
    let q ← num image "periapsis"
    let impact ← num image "impact"
    let angle ← num image "angle"
    requireThat (decide (3 < q ∧ q < 6 ∧ impact > 0 ∧ pi / 4 < angle ∧ angle < pi / 2))
      "flash turning branch"
    near (sq impact * (q - 2)) (q * sq q) tol "flash turning radius"
    near (54 * sq (sine angle)) (sq impact) tol "flash image angle"
  let ta ← num a "travel"
  let tb ← num b "travel"
  let g ← num flash "g"
  let delay ← num flash "observer_delay_tg"
  let seconds ← num flash "observer_delay_seconds"
  requireThat (decide (0 < ta ∧ ta < tb ∧ g > 0 ∧ delay > 0)) "flash arrival order"
  near (sq g) (5 / 4) tol "flash frequency ratio"
  near (sq delay) (2 / 3 * sq (tb - ta)) tol "detector proper delay"
  near seconds (delay * tg) tol "delay in seconds"
  near seconds (337198493827 / 10000000000) (1 / 100000000) "HZ-001 reference delay"

private def checkScene (n : Nat) (j : Json) : IO Unit := do
  requireThat ((← text j "schema") == "horizon.scene.v1") "scene schema"
  requireThat ((← text j "mode") == "experiments") "scene mode"
  requireThat ((← IO.ofExcept (← field j "experiment").getNat?) == n) "experiment number"
  let playing ← IO.ofExcept (← field j "playing").getBool?
  requireThat (!playing) "expected paused scene"
  requireThat ((← num j "time") == 0 && (← num j "proper") == 0) "initial clocks"
  let uv ← IO.ofExcept (← field j "selected").getArr?
  requireThat (uv.size == 2) "selection dimensions"
  for x in uv do requireThat ((← rat x) == 0) "expected center ray"
  let observer := match n with | 9 => "fall" | 15 => "orbit" | _ => "zamo"
  requireThat ((← text j "observer") == observer) "preset observer"
  let disk : Rat := match n with | 1 | 3 | 4 | 5 => 0 | 11 | 14 => 2 | _ => 1
  requireThat ((← num j "disk") == disk) "preset disk"
  let cam ← field j "cam"
  let a ← num cam "spin"
  let r ← num cam "radius"
  let spin : Rat := match n with | 7 => 9 / 10 | 8 | 13 => 19 / 20 | _ => 0
  requireThat (a == spin) "preset spin"
  let c ← field j "constants"
  let h ← num c "horizon_rg"
  let edge ← num c "isco_rg"
  let p ← num c "equatorial_photon_radius_positive_phi_rg"
  checkGeometry a h edge p
  let mass ← num j "mass"
  let light ← num c "c_m_s"
  let tg ← num c "tg_seconds"
  let rg ← num c "rg_meters"
  requireThat (mass == 4000000 && light == 299792458 && decide (tg > 0)) "preset SI units"
  let gm := mass * 132712440000000000000
  near tg (gm / (light * sq light)) tol "gravitational time"
  near rg (light * tg) (1 / 100000) "gravitational length"
  let ray ← field j "trace"
  let fate ← text ray "fate"
  let e ← num ray "energy"
  let l ← num ray "lz"
  let q ← num ray "carter"
  requireThat (decide (e > 0)) "positive photon energy"
  let first ← checkPath ray fate a h e l q
  checkCamera n cam first a r e l q
  checkHits n ray edge e l
  match n with
  | 1 => checkFlash (← field j "flash") tg
  | 2 => near (sq e) (2 / 3) tol "hovering clock squared"
  | 3 | 5 | 14 =>
    let b2 := (sq l + q) / sq e
    let target : Rat := match n with | 3 => 64 | 5 => 27 * sq (99 / 100) | _ => 27 * sq (51 / 50)
    near b2 target tol "preset impact squared"
    if n == 5 then
      requireThat (decide (b2 < 27) && fate == "Captured") "subcritical capture"
    else
      requireThat (decide (b2 > 27) && fate == "Escaped") "supercritical scatter"
  | 4 =>
    let shadow2 := 27 * sq e / sq r
    requireThat (decide (p < r ∧ 0 < shadow2 ∧ shadow2 < 1)) "exterior shadow cone"
  | 7 | 8 | 13 =>
    requireThat (decide (a > 0 ∧ l = 0 ∧ q < 0)) "Kerr radial ZAMO launch"
    requireThat (decide ((← num ray "turns") > 0)) "nonzero Kerr winding"
  | 10 =>
    let radius := r * rg
    let stretch := 4 / (r * sq r * sq tg)
    requireThat (decide (radius > 0 ∧ stretch > 0)) "tidal domain"
    near stretch (4 * gm / (radius * sq radius)) tol "two-meter radial tide in SI"
  | 12 =>
    let ratio2 := 1 - 6 / r
    requireThat (decide (r > edge ∧ 0 < ratio2 ∧ ratio2 < 1)) "stable radial oscillation"
  | _ => pure () -- HZ-006, 009, 011 and 015 are checked with the camera and disk hits above.

end Checks.Web

def main (args : List String) : IO Unit := do
  let [dir] := args | throw (IO.userError "usage: lake env lean --run CheckWeb.lean /dir")
  for n in [1:16] do
    let file := System.FilePath.mk dir / s!"{n}.json"
    try
      Checks.Web.checkScene n (← Checks.parse (← IO.FS.readFile file))
    catch err =>
      throw (IO.userError s!"{file}: {err}")
  IO.println "Checked HZ-001 through HZ-015 browser scene exports."
