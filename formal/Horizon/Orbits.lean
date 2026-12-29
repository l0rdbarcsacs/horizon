module

public import Mathlib.Analysis.Real.Sqrt
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.LinearCombination
import Mathlib.Tactic.NormNum
import Mathlib.Tactic.Ring

/-!
# Signed ISCO and periapsis advance

HZ-008 models `isco` in `crates/physics/src/lib.rs`. HZ-012 models the frequency ratio
and advance in `measurements` in `crates/web/src/experiments.rs`. These are identities
and bounds for the real formulas, not a derivation of geodesic stability.
-/

@[expose] public section

namespace Horizon.Orbits

/-- The disk rotates toward increasing azimuth. The spin stays outside the square root. -/
noncomputable def isco (a z₁ z₂ : ℝ) : ℝ :=
  3 + z₂ - a / z₁ * Real.sqrt ((3 * z₁ - 1) * (3 + z₁ + 2 * z₂))

/-- The real cube roots of `1 + a` and `1 - a` give the third cube root by multiplication.
This factorization avoids subtracting nearly equal terms at small spin. -/
theorem z1_factorization {a u v z₁ : ℝ} (hu : u ^ 3 = 1 + a) (hv : v ^ 3 = 1 - a)
    (hz : z₁ = 1 + u * v * (u + v)) (hpos : 0 < z₁) :
    3 - z₁ = a ^ 2 * (3 * z₁ - 1) / z₁ ^ 2 := by
  have hprod : (u * v) ^ 3 = 1 - a ^ 2 := by
    rw [mul_pow, hu, hv]
    ring
  have hsum : (u + v) ^ 3 = 3 * z₁ - 1 := by
    rw [hz]
    linear_combination hu + hv
  have hsub : z₁ - 1 = u * v * (u + v) := by rw [hz]; ring
  have hcub : (z₁ - 1) ^ 3 = (1 - a ^ 2) * (3 * z₁ - 1) := by
    rw [hsub, mul_pow, hprod, hsum]
  apply (eq_div_iff (pow_ne_zero 2 hpos.ne')).2
  linear_combination -hcub

/-- Squaring the signed offset recovers the original Bardeen radicand. -/
theorem isco_offset_sq {a u v z₁ z₂ : ℝ} (hu : u ^ 3 = 1 + a) (hv : v ^ 3 = 1 - a)
    (hz : z₁ = 1 + u * v * (u + v)) (hpos : 0 < z₁)
    (hrad : 0 ≤ (3 * z₁ - 1) * (3 + z₁ + 2 * z₂)) :
    (3 + z₂ - isco a z₁ z₂) ^ 2 = (3 - z₁) * (3 + z₁ + 2 * z₂) := by
  unfold isco
  rw [sub_sub_cancel, mul_pow, Real.sq_sqrt hrad, div_pow, z1_factorization hu hv hz hpos]
  ring

/-- Spin reversal leaves both auxiliary values fixed: it exchanges the cube roots in Z₁,
and Z₂ is the square root of `3 * a² + Z₁²`. -/
theorem isco_prograde_lt_retrograde {a z₁ z₂ : ℝ} (ha : 0 < a) (hpos : 0 < z₁)
    (hrad : 0 < (3 * z₁ - 1) * (3 + z₁ + 2 * z₂)) :
    isco a z₁ z₂ < isco (-a) z₁ z₂ := by
  have hs := Real.sqrt_lt_sqrt (le_refl 0) hrad
  rw [Real.sqrt_zero] at hs
  unfold isco
  rw [neg_div, neg_mul]
  linarith only [mul_pos (div_pos ha hpos) hs]

theorem isco_reference_values :
    isco 0 3 3 = 6 ∧ isco 1 1 2 = 1 ∧ isco (-1) 1 2 = 9 := by
  have hs : Real.sqrt ((3 * 1 - 1) * (3 + 1 + 2 * 2)) = 4 := by
    rw [Real.sqrt_eq_iff_eq_sq] <;> norm_num
  unfold isco
  rw [hs]
  norm_num

/-- Radial to azimuthal frequency ratio for a nearly circular Schwarzschild orbit. -/
noncomputable def radialRate (r : ℝ) : ℝ := Real.sqrt (1 - 6 / r)

/-- Excess angle in degrees per radial period, used only for `r > 6`. -/
noncomputable def advance (r : ℝ) : ℝ := 360 * (1 / radialRate r - 1)

theorem radialRate_bounds {r : ℝ} (hr : 6 < r) : 0 < radialRate r ∧ radialRate r < 1 := by
  have hr0 : 0 < r := by linarith
  have hlt : 6 / r < 1 := by rwa [div_lt_iff₀ hr0, one_mul]
  have h0 : 0 < 1 - 6 / r := sub_pos.mpr hlt
  have h1 : 1 - 6 / r < 1 := sub_lt_self _ (div_pos (by norm_num) hr0)
  unfold radialRate
  constructor
  · simpa using Real.sqrt_lt_sqrt (le_refl 0) h0
  · simpa using Real.sqrt_lt_sqrt h0.le h1

theorem advance_pos {r : ℝ} (hr : 6 < r) : 0 < advance r := by
  obtain ⟨h0, h1⟩ := radialRate_bounds hr
  have hperiod : 1 < 1 / radialRate r := by rwa [lt_div_iff₀ h0, one_mul]
  unfold advance
  exact mul_pos (by norm_num) (sub_pos.mpr hperiod)

theorem radialRate_at_six : radialRate 6 = 0 := by norm_num [radialRate]

end Horizon.Orbits
