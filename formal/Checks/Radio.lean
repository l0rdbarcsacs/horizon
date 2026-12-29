module

public import Checks.Support

/-!
Executable checks for `Observe::run`, `Infer::run` and `Reconstruct::run` in
`crates/cli/src/radio.rs`. OBSERVATORY and ORACLE are separate from HZ-001 through HZ-015.
The residual check follows `crates/radio/src/oracle.rs::sample_steps`, using exact ratios
of printed decimals, not a model of the sampler or of floating-point arithmetic.
-/

public section

namespace Checks.Radio

open Lean (Json)

private def thermalSigma : Rat := 2 / 100

-- Restrict both object levels: a source or seed must not travel with the measurements.
private def onlyFields (j : Json) (allowed : Array String) : IO Unit := do
  let fields ← IO.ofExcept j.getObj?
  requireThat (fields.all fun key _ ↦ allowed.contains key) "Unexpected visibility field"

private def observationRows (obs : Json) : IO (Array Json) := do
  onlyFields obs #["schema", "target", "frequency_ghz", "samples"]
  requireThat ((← field obs "schema") == .str "horizon.visibility.v1") "Wrong visibility schema"
  requireThat ((← field obs "target") == .str "sgra") "Wrong observation target"
  requireThat ((← num obs "frequency_ghz") == 230) "Wrong observing frequency"
  let rows ← IO.ofExcept (← field obs "samples").getArr?
  requireThat (rows.size == 214) s!"Expected 214 visibilities, got {rows.size}"
  for row in rows do
    onlyFields row #["a", "b", "hour", "u", "v", "re", "im", "sigma"]
    let a ← IO.ofExcept (← field row "a").getNat?
    let b ← IO.ofExcept (← field row "b").getNat?
    requireThat (decide (a < 8 ∧ b < 8 ∧ a ≠ b)) s!"Invalid baseline {a}–{b}"
    let hour ← num row "hour"
    let u ← num row "u"
    let v ← num row "v"
    requireThat (decide (1 ≤ hour ∧ hour ≤ 9)) "Scan outside the eight-hour track"
    requireThat (decide (u * u + v * v ≤ 225)) "Baseline exceeds 15 Gλ"
    requireThat ((← num row "sigma") == thermalSigma) "Wrong thermal RMS"
  return rows

private def checkParameter (fit : Json) (samples : Array Json) (key : String)
    (lo hi truth tolerance : Rat) : IO Unit := do
  let priorError := s!"Posterior draw outside the {key} prior"
  for sample in samples do
    let x ← num sample key
    requireThat (decide (lo ≤ x ∧ x ≤ hi)) priorError
  let interval ← field fit key
  let low ← num interval "low"
  let median ← num interval "median"
  let high ← num interval "high"
  requireThat (decide (lo ≤ low ∧ low ≤ median ∧ median ≤ high ∧ high ≤ hi))
    s!"Invalid {key} interval"
  let best ← num (← field fit "best") key
  requireThat (best == median) s!"Best {key} is not the reported marginal median"
  near best truth tolerance s!"Recovered {key} outside tolerance"

private def quadratures (j : Json) : IO (Rat × Rat) := do
  let #[re, im] ← IO.ofExcept j.getArr? | throw <| IO.userError "Expected a complex pair"
  return (← rat re, ← rat im)

private def checkResiduals (rows : Array Json) (fit : Json) : IO Unit := do
  let predicted ← IO.ofExcept (← field fit "predicted").getArr?
  let residuals ← IO.ofExcept (← field fit "residuals").getArr?
  requireThat (predicted.size == rows.size && residuals.size == rows.size)
    "Expected one prediction and residual per visibility"
  let mut sum : Rat := 0
  for row in rows, p in predicted, r in residuals, i in [:rows.size] do
    let (pr, pi) ← quadratures p
    let (rr, ri) ← quadratures r
    let dr := (← num row "re") - pr
    let di := (← num row "im") - pi
    near rr dr (1 / 1000000000000) s!"Real residual at row {i}"
    near ri di (1 / 1000000000000) s!"Imaginary residual at row {i}"
    sum := sum + dr * dr + di * di
  -- All rows have the same thermal RMS; add the atlas discrepancy once in quadrature.
  let modelSigma : Rat := 15 / 1000
  let variance := thermalSigma * thermalSigma + modelSigma * modelSigma
  let dof : Rat := 2 * (rows.size : Rat) - 3
  near (← num fit "reduced_chi2") (sum / (variance * dof)) (1 / 10000000000)
    "Reduced chi-square from measured minus predicted visibilities"

private def checkReconstruction (cli raw : String) : IO Unit := do
  IO.FS.withTempDir fun dir ↦ do
    let path := dir / "restored.png"
    let _ ← run cli #["reconstruct", "--output", path.toString] (some raw)
    let handle ← IO.FS.Handle.mk path .read
    -- Signature, 13-byte IHDR chunk length and tag, then big-endian width and height.
    let expected : ByteArray := ⟨#[137, 80, 78, 71, 13, 10, 26, 10,
      0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 64, 0, 0, 0, 64]⟩
    requireThat ((← handle.read 24) == expected) "Expected a 64×64 restored PNG"

/-- Pass the unmodified Sgr A* observation to both inverse commands over stdin. -/
def check (cli : String) : IO Unit := do
  let observe := #["observe", "--target", "sgra", "--mass", "4220000", "--spin", "0.39",
    "--inclination", "53.5", "--frequency", "230", "--hours", "8", "--sigma", "0.02",
    "--seed", "5678"]
  let draws := 256
  let inferArgs := #["infer", "--draws", toString draws, "--seed", "91"]
  let raw ← run cli observe
  let obs ← parse raw
  let rows ← observationRows obs
  let fit ← parse (← run cli inferArgs (some raw))
  let samples ← IO.ofExcept (← field fit "samples").getArr?
  requireThat (samples.size == 4 * draws) "Wrong retained draw count for four chains"
  checkParameter fit samples "mass_solar" 2800000 5200000 4220000 (4220000 * 12 / 100)
  checkParameter fit samples "spin" (-9 / 10) (9 / 10) (39 / 100) (18 / 100)
  checkParameter fit samples "inclination_deg" 15 85 (107 / 2) 8
  checkResiduals rows fit
  checkReconstruction cli raw
  let duplicate := obs.setObjVal! "samples" (.arr (rows.push rows[0]!))
  mustFail cli inferArgs (some duplicate.compress)
  let leaked := obs.setObjVal! "mass_solar" 4220000
  mustFail cli inferArgs (some leaked.compress)
  mustFail cli (observe ++ #["--stations", "1"])

end Checks.Radio
