module

public import Mathlib.Analysis.Real.Sqrt
public import Mathlib.Analysis.SpecialFunctions.Trigonometric.Inverse
import Mathlib.Tactic.FieldSimp
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.NormNum
import Mathlib.Tactic.Positivity
import Mathlib.Tactic.Ring

/-!
# Schwarzschild optics in units M = 1

* HZ-003: `crates/web/src/experiments.rs::probe` reports the distant weak-field estimate,
  distinct from the finite-endpoint bend of a traced ray.
* HZ-004: `crates/physics/src/lib.rs::shadow_angle` uses the signed components below for `atan2`.
* HZ-005: `crates/cli/src/main.rs::table` (Transfer) assigns an impact to each periapsis.
  The turning equation here concerns radial roots, not the integration in `turning_path`.
* HZ-014: `crates/web/src/experiments.rs::{critical_b, subring_b}` use an asymptotic model:
  the fractional excess over critical scales by exp(-π) per extra half turn. This is a
  property of the preset sequence, not an exact winding law for the ray solver.
-/

@[expose] public section

namespace Horizon.Schwarzschild

noncomputable def weakBend (b : ℝ) : ℝ := 4 / b

/-- HZ-003: increasing a positive impact strictly decreases the positive estimate. -/
theorem weakBend_pos_strictAnti :
    (∀ b : ℝ, 0 < b → 0 < weakBend b) ∧ StrictAntiOn weakBend (Set.Ioi 0) := by
  constructor
  · intro b hb
    exact div_pos (by norm_num) hb
  · intro x hx y _ hxy
    exact div_lt_div_of_pos_left (by norm_num) hx hxy

noncomputable def criticalB : ℝ := 3 * Real.sqrt 3

private theorem criticalB_pos : 0 < criticalB := by
  unfold criticalB
  positivity

private theorem criticalB_sq : criticalB ^ 2 = 27 := by
  rw [criticalB, mul_pow, Real.sq_sqrt (by norm_num : (0 : ℝ) ≤ 3)]
  norm_num

private theorem lapseSq_pos {r : ℝ} (hr : 2 < r) : 0 < 1 - 2 / r :=
  sub_pos.mpr ((div_lt_one (show 0 < r by linarith)).mpr hr)

noncomputable def shadowSin (r : ℝ) : ℝ := criticalB / r * Real.sqrt (1 - 2 / r)

noncomputable def shadowCos (r : ℝ) : ℝ := (r - 3) / r * Real.sqrt (1 + 6 / r)

/-- HZ-004: the factored components lie on the unit circle for every static observer. -/
theorem shadow_unit {r : ℝ} (hr : 2 < r) : shadowSin r ^ 2 + shadowCos r ^ 2 = 1 := by
  have hr0 : 0 < r := by linarith
  rw [shadowSin, shadowCos, mul_pow, mul_pow, div_pow, criticalB_sq,
    Real.sq_sqrt (lapseSq_pos hr).le, Real.sq_sqrt (show 0 ≤ 1 + 6 / r by positivity)]
  field_simp
  ring

/-- HZ-004: the shadow covers more than a hemisphere precisely on the inner branch. -/
theorem shadow_branch {r : ℝ} (hr : 2 < r) :
    0 < shadowSin r ∧ (r < 3 → shadowCos r < 0) ∧ (r = 3 → shadowCos r = 0) ∧
      (3 < r → 0 < shadowCos r) := by
  have hr0 : 0 < r := by linarith
  have hc : 0 < Real.sqrt (1 + 6 / r) := by positivity
  refine ⟨mul_pos (div_pos criticalB_pos hr0) (Real.sqrt_pos.mpr (lapseSq_pos hr)), ?_, ?_, ?_⟩
  · exact fun h ↦ mul_neg_of_neg_of_pos (div_neg_of_neg_of_pos (sub_neg.mpr h) hr0) hc
  · rintro rfl
    simp [shadowCos]
  · exact fun h ↦ mul_pos (div_pos (sub_pos.mpr h) hr0) hc

noncomputable def turningB (r : ℝ) : ℝ := r / Real.sqrt (1 - 2 / r)

/-- Clearing the radial equation preserves the positive impact branch outside the horizon. -/
private theorem turning_eq_iff {r b : ℝ} (hr : 2 < r) (hb : 0 ≤ b) :
    turningB r = b ↔ r ^ 3 = b ^ 2 * (r - 2) := by
  have hr0 : 0 < r := by linarith
  have ht : 0 ≤ turningB r := div_nonneg hr0.le (Real.sqrt_nonneg _)
  have hl : 1 - 2 / r = (r - 2) / r := by rw [sub_div, div_self hr0.ne']
  rw [← sq_eq_sq₀ ht hb, turningB, div_pow, Real.sq_sqrt (lapseSq_pos hr).le, hl,
    div_div_eq_mul_div, div_eq_iff (sub_pos.mpr hr).ne', pow_succ r 2]

/-- HZ-005: at critical impact the exterior root at the photon sphere is double. -/
theorem critical_factor (r : ℝ) : r ^ 3 - 27 * (r - 2) = (r - 3) ^ 2 * (r + 6) := by
  ring

/-- HZ-005: a subcritical impact magnitude leaves the radial polynomial strictly positive. -/
theorem no_subcritical_turn {r b : ℝ} (hr : 2 < r) (hb : 0 ≤ b) (hlt : b < criticalB) :
    b ^ 2 * (r - 2) < r ^ 3 := by
  have hsq := (sq_lt_sq₀ hb criticalB_pos.le).mpr hlt
  rw [criticalB_sq] at hsq
  have hfac := mul_nonneg (sq_nonneg (r - 3)) (show 0 ≤ r + 6 by linarith)
  rw [← critical_factor] at hfac
  exact (mul_lt_mul_of_pos_right hsq (sub_pos.mpr hr)).trans_le (sub_nonneg.mp hfac)

/-- HZ-005: the unique minimum exterior turning impact is attained at r = 3. -/
theorem turningB_minimum {r : ℝ} (hr : 2 < r) :
    criticalB ≤ turningB r ∧ (turningB r = criticalB ↔ r = 3) := by
  constructor
  · have ht : 0 ≤ turningB r := div_nonneg (by linarith) (Real.sqrt_nonneg _)
    exact le_of_not_gt fun h ↦
      (no_subcritical_turn hr ht h).ne' ((turning_eq_iff hr ht).mp rfl)
  · rw [turning_eq_iff hr criticalB_pos.le, criticalB_sq, ← sub_eq_zero, critical_factor]
    constructor
    · intro h
      have hs := (mul_eq_zero.mp h).resolve_right (show r + 6 ≠ 0 by linarith)
      nlinarith
    · rintro rfl
      norm_num

/-- HZ-005: a strictly outer radial root exists exactly above the threshold. -/
theorem outer_turn_iff {b : ℝ} : (∃ r : ℝ, 3 < r ∧ turningB r = b) ↔ criticalB < b := by
  constructor
  · rintro ⟨r, hr, rfl⟩
    obtain ⟨hle, heq⟩ := turningB_minimum (show 2 < r by linarith)
    exact lt_of_le_of_ne hle fun h ↦ hr.ne' (heq.mp h.symm)
  · intro hb
    have hc : 3 < criticalB := by nlinarith [criticalB_sq, criticalB_pos]
    have hb0 := (criticalB_pos.trans hb).le
    let f (r : ℝ) := r ^ 3 - b ^ 2 * (r - 2)
    have hf : Continuous f :=
      (continuous_id.pow 3).sub (continuous_const.mul (continuous_id.sub continuous_const))
    have h3 : f 3 < 0 := by
      have hsq := (sq_lt_sq₀ criticalB_pos.le hb0).mpr hb
      dsimp [f]
      linarith [criticalB_sq]
    have hb' : 0 ≤ f b := by
      dsimp [f]
      nlinarith [sq_nonneg b]
    have hz : (0 : ℝ) ∈ Set.Icc (f 3) (f b) := ⟨h3.le, hb'⟩
    obtain ⟨r, hr, ht⟩ := intermediate_value_Icc (hc.trans hb).le hf.continuousOn hz
    have hgt : 3 < r := lt_of_le_of_ne hr.1 fun h ↦ h3.ne ((congrArg f h).trans ht)
    exact ⟨r, hgt, (turning_eq_iff (show 2 < r by linarith) hb0).mpr (sub_eq_zero.mp ht)⟩

/-- Fractional initial offset `δ` is 1/50 in the web preset; `n` counts extra half turns. -/
noncomputable def subringB (δ : ℝ) (n : ℕ) : ℝ :=
  criticalB * (1 + δ * Real.exp (-Real.pi * n))

/-- HZ-014: the geometric step contracts the excess strictly without crossing the curve. -/
theorem subring_step {δ : ℝ} (hδ : 0 < δ) (n : ℕ) :
    subringB δ (n + 1) - criticalB = (subringB δ n - criticalB) * Real.exp (-Real.pi) ∧
      criticalB < subringB δ (n + 1) ∧ subringB δ (n + 1) < subringB δ n := by
  have he : -Real.pi * ↑(n + 1) = -Real.pi * n + -Real.pi := by
    rw [Nat.cast_add, Nat.cast_one]
    ring
  have step : subringB δ (n + 1) - criticalB =
      (subringB δ n - criticalB) * Real.exp (-Real.pi) := by
    unfold subringB
    rw [he, Real.exp_add]
    ring
  have hp : 0 < subringB δ n - criticalB := by
    rw [subringB, mul_add, mul_one, add_sub_cancel_left]
    exact mul_pos criticalB_pos (mul_pos hδ (Real.exp_pos _))
  refine ⟨step, sub_pos.mp ?_, ?_⟩
  · rw [step]
    exact mul_pos hp (Real.exp_pos _)
  · have hlt := Real.exp_lt_one_iff.mpr (neg_neg_of_pos Real.pi_pos)
    linarith [mul_lt_mul_of_pos_left hlt hp]

end Horizon.Schwarzschild
