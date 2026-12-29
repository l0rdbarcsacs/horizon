module

public import Checks.Support

/-!
Executable checks for `one_flash` (HZ-001) and `table` in `crates/cli/src/main.rs`.
Compare `flash::solve` with the rounded 192-bit `horizon_reference::delay` and check
relations among the printed decimals as rationals, not a proof about floating-point code.
-/

public section

namespace Checks.Physics

private def eps : Rat := 1 / 1_000_000_000_000

-- The innermost transfer samples lie only a few nanoradians above π/4.
private def piLo : Rat := 3_141_592_653_589_793 / 1_000_000_000_000_000
private def piHi : Rat := 3_141_592_653_589_794 / 1_000_000_000_000_000

private def turning (r b : Rat) (label : String) : IO Unit := do
  requireThat (decide (3 < r ∧ r ≤ 6 ∧ 0 < b ∧ 27 < b * b)) s!"{label}: turning branch"
  let cube := r * r * r
  near cube (b * b * (r - 2)) (cube * eps) s!"{label}: radial turning equation"

private def arrival (solution : Lean.Json) (key : String) : IO (Rat × Rat × Rat × Rat) := do
  let image ← field solution key
  let r ← num image "periapsis"
  let b ← num image "impact"
  turning r b s!"HZ-001 image {key}"
  return (r, b, ← num image "angle", ← num image "travel")

private def flash (cli : String) (mass : Nat) : IO Rat := do
  let report ← parse (← run cli #["flash", "--mass", toString mass])
  let m ← num report "mass_solar"
  requireThat (m == (mass : Rat)) "HZ-001: wrong solar mass"
  let solution ← field report "solution"
  let (ra, ba, angleA, ta) ← arrival solution "a"
  let (rb, bb, angleB, tb) ← arrival solution "b"
  let delay ← num solution "delay"
  let g ← num solution "g"
  requireThat (decide (0 < ta ∧ ta < tb ∧ 0 < delay)) "HZ-001: arrival order"
  requireThat (decide (rb < ra ∧ bb < ba ∧ piHi < 4 * angleB ∧ angleB < angleA ∧
    2 * angleA < piLo)) "HZ-001: image geometry"
  let dt := tb - ta
  -- The sweeps differ by π/9; the secant of coordinate time lies between the impacts.
  requireThat (decide (bb * piHi < 9 * dt ∧ 9 * dt < ba * piLo)) "HZ-001: mean impact"
  near (delay * delay) (dt * dt * 2 / 3) eps "HZ-001: observer clock at r=6"
  requireThat (decide (0 < g)) "HZ-001: frequency ratio sign"
  near (g * g) (5 / 4) eps "HZ-001: frequency ratio from r=12 to r=6"
  let reference ← num report "reference_delay_tg"
  near delay reference (1 / 1_000_000) "HZ-001: 192-bit reference delay"
  let reported ← num report "absolute_error_tg"
  let diff := if delay < reference then reference - delay else delay - reference
  requireThat (decide (0 ≤ reported ∧ reported ≤ 1 / 1_000_000)) "HZ-001: error range"
  near reported diff (1 / 1_000_000_000_000_000) "HZ-001: reported absolute error"
  -- IAU 2015 B3 nominal solar mass parameter and exact SI speed of light.
  let gmSun : Rat := 132_712_440_000_000_000_000
  let c : Rat := 299_792_458
  let seconds ← num report "observer_delay_seconds"
  near seconds (delay * m * gmSun / (c * c * c)) eps "HZ-001: conversion to seconds"
  requireThat (← IO.ofExcept (← field report "validated").getBool?) "HZ-001: validation flag"
  return seconds

private def table (cli kind header : String) : IO (List String) := do
  let raw ← run cli #["tables", "--kind", kind, "--samples", "16"]
  let actual :: rows := raw.trimAscii.toString.splitOn "\n"
    | throw (IO.userError s!"{kind}: empty CSV")
  requireThat (actual == header && rows.length == 16) s!"{kind}: CSV header or sample count"
  return rows

private def cells (row : String) : IO (List Rat) :=
  (row.splitOn ",").mapM fun text ↦ do rat (← parse text)

private def transfer (cli : String) : IO Unit := do
  let rows ← table cli "transfer" "periapsis_rg,impact_rg,observer_angle_rad,sweep_rad,travel_tg"
  let mut previous : Option (Rat × Rat × Rat × Rat) := none
  for row in rows do
    let [r, b, angle, sweep, travel] ← cells row
      | throw (IO.userError s!"transfer: malformed row {row}")
    turning r b s!"transfer {row}"
    requireThat (decide (piHi < 4 * angle ∧ 2 * angle ≤ piHi ∧ 0 < sweep ∧ 0 < travel))
      s!"transfer: angles or travel time at {row}"
    if let some (oldR, oldB, oldSweep, oldTravel) := previous then
      let dp := sweep - oldSweep
      let dt := travel - oldTravel
      requireThat (decide (r < oldR ∧ b < oldB ∧ 0 < dp ∧ 0 < dt))
        s!"transfer: nonmonotone sequence at {row}"
      let tol := travel / 10_000_000_000
      requireThat (decide (b * dp - tol ≤ dt ∧ dt ≤ oldB * dp + tol))
        s!"transfer: time/sweep secant at {row}"
    previous := some (r, b, sweep, travel)

private def shadow (cli : String) : IO Unit := do
  let rows ← table cli "shadow" "radius_rg,shadow_angle_rad,impact_rg,impact_abs_error_rg"
  let mut oldR : Rat := 2
  let mut oldAngle := piLo
  for row in rows do
    let [r, angle, b, reported] ← cells row
      | throw (IO.userError s!"shadow: malformed row {row}")
    requireThat (decide (oldR < r ∧ 0 < angle ∧ angle < oldAngle))
      s!"shadow: radius/angle order at {row}"
    if r < 3 then
      requireThat (decide (piHi < 2 * angle)) s!"shadow: inner branch at {row}"
    else if 3 < r then
      requireThat (decide (2 * angle < piLo)) s!"shadow: outer branch at {row}"
    requireThat (decide (0 < b ∧ 0 ≤ reported ∧ reported ≤ 1 / 10_000_000_000))
      s!"shadow: impact or error range at {row}"
    near (b * b) 27 (1 / 10_000_000_000) s!"shadow: critical impact at {row}"
    oldR := r
    oldAngle := angle

def check (cli : String) : IO Unit := do
  let seconds ← flash cli 4_000_000
  near seconds (337_198_493_827 / 10_000_000_000) (1 / 10_000_000_000)
    "HZ-001: 33.7198493827 s anchor"
  let doubled ← flash cli 8_000_000
  near doubled (2 * seconds) eps "HZ-001: linear mass scaling"
  mustFail cli #["flash", "--mass", "0"]
  transfer cli
  shadow cli

end Checks.Physics
