module

public import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.NormNum

/-!
# Gravitational time units

Convert a mass in solar masses to its gravitational time in seconds.
-/

@[expose] public section

namespace Horizon.Units

/-- Seconds per gravitational time unit, using the nominal solar GM and SI light speed. -/
noncomputable def tg (massSolar : ℝ) : ℝ :=
  massSolar * (132712440000000000000 / (299792458 : ℝ) ^ 3)

/-- A positive mass gives a positive gravitational time. -/
theorem tg_pos {massSolar : ℝ} (hm : 0 < massSolar) : 0 < tg massSolar := by
  unfold tg
  exact mul_pos hm (by norm_num)

/-- Scaling the mass scales the gravitational time by the same factor. -/
theorem tg_mul (scale massSolar : ℝ) : tg (scale * massSolar) = scale * tg massSolar := by
  unfold tg
  exact mul_assoc _ _ _

/-- At four million solar masses, the interval is one nanosecond wide. -/
theorem tg_four_million_bounds :
    19701963790 / 1000000000 < tg 4000000 ∧ tg 4000000 < 19701963791 / 1000000000 := by
  norm_num [tg]

end Horizon.Units
