module

public import Mathlib.Analysis.SpecialFunctions.Log.Basic
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.NormNum
import Mathlib.Tactic.Ring

/-!
# Spectral shift, thin crossings and Lumen attenuation

* HZ-006: `web/src/experiments.rs::probe` and the scientific branch of
  `optics/src/light.rs::emission`. The bolometric law is not an extra factor on thermal RGB.
* HZ-011: `probe`, `optics/src/light.rs::{turbulence,radiance_with_stars}` and
  `radio/src/model.rs::{emission,intensity}`. The radio law is for valid crossings.
* `optics/src/lumen.rs::{compact,march}` and `optics/src/light.rs::sky_transmission`:
  the analytic update for an accepted cell, before display transforms.

These are exact real formulas. Frequency ratios, delays, emitted flux and optical depths are
inputs, not predictions about a ray solver, a plasma or floating-point arithmetic.
-/

@[expose] public section

namespace Horizon.Light

/-- Observed wavelength in nm for the 656.28 nm hydrogen line. -/
noncomputable def hAlpha (g : ℝ) : ℝ := (65628 / 100) / g

theorem hAlpha_decreases {g₁ g₂ : ℝ} (h₁ : 0 < g₁) (h : g₁ < g₂) :
    hAlpha g₂ < hAlpha g₁ := by
  unfold hAlpha
  rw [div_lt_div_iff₀ (h₁.trans h) h₁]
  exact mul_lt_mul_of_pos_left h (by norm_num)

/-- Scientific disk branch, with the same two squared factors as the shader. -/
noncomputable def bolometric (flux g : ℝ) : ℝ := flux * (g * g) * (g * g)

theorem bolometric_ratio {flux : ℝ} (hf : 0 < flux) (g : ℝ) :
    bolometric flux g / flux = g ^ 4 := by
  rw [div_eq_iff hf.ne']
  unfold bolometric
  ring

/-- Unwindowed radio contribution of a crossing, with `q = r_ISCO / r`. -/
noncomputable def thin (g q : ℝ) : ℝ := (g * q ^ 2) ^ 3 * (1 - q ^ 4) ^ 2

/-- Even powers suffice for all real `q`, including the zero-emission inner edge. -/
theorem thin_two_ge_one {g₁ g₂ : ℝ} (h₁ : 0 ≤ g₁) (h₂ : 0 ≤ g₂) (q₁ q₂ : ℝ) :
    0 ≤ thin g₁ q₁ ∧ thin g₁ q₁ ≤ thin g₁ q₁ + thin g₂ q₂ := by
  have nonneg (g q : ℝ) (hg : 0 ≤ g) : 0 ≤ thin g q :=
    mul_nonneg (pow_nonneg (mul_nonneg hg (sq_nonneg q)) 3) (sq_nonneg _)
  exact ⟨nonneg g₁ q₁ h₁, le_add_of_nonneg_right (nonneg g₂ q₂ h₂)⟩

/-- At one observation time, the longer lookback samples the earlier emission. -/
theorem emission_gap (observed : ℝ) {first second : ℝ} (h : first ≤ second) :
    observed - second ≤ observed - first ∧
      (observed - first) - (observed - second) = second - first :=
  ⟨sub_le_sub_left h observed, by ring⟩

noncomputable def opacity (depth : ℝ) : ℝ := 1 - Real.exp (-depth)

theorem opacity_bounds {depth : ℝ} (hd : 0 ≤ depth) :
    0 ≤ opacity depth ∧ opacity depth < 1 :=
  ⟨sub_nonneg.mpr (Real.exp_le_one_iff.mpr (neg_nonpos.mpr hd)), sub_lt_self _ (Real.exp_pos _)⟩

/-- One linear channel of a premultiplied pixel `(radiance, alpha)`. The cell source is
unweighted; only the fraction still transmitted by the foreground reaches the observer. -/
noncomputable def layer (p : ℝ × ℝ) (source depth : ℝ) : ℝ × ℝ :=
  let weight := (1 - p.2) * opacity depth
  (p.1 + source * weight, p.2 + weight)

theorem layer_alpha_bounds (p : ℝ × ℝ) (source : ℝ) {depth : ℝ} (ha : p.2 ≤ 1)
    (hd : 0 ≤ depth) : p.2 ≤ (layer p source depth).2 ∧ (layer p source depth).2 ≤ 1 := by
  obtain ⟨h₀, h₁⟩ := opacity_bounds hd
  have ht := sub_nonneg.mpr ha
  dsimp only [layer]
  exact ⟨le_add_of_nonneg_right (mul_nonneg ht h₀),
    by linarith only [mul_le_mul_of_nonneg_left h₁.le ht]⟩

/-- Alpha composes by adding depths regardless of the sources. Radiance also agrees with
one combined cell when its source is constant through both layers. -/
theorem layer_compose (p : ℝ × ℝ) (front back d₁ d₂ : ℝ) :
    (layer (layer p front d₁) back d₂).2 = (layer p front (d₁ + d₂)).2 ∧
    (layer (layer p front d₁) front d₂).1 = (layer p front (d₁ + d₂)).1 := by
  have h : -(d₁ + d₂) = -d₁ + -d₂ := by ring
  constructor <;> simp only [layer, opacity, h, Real.exp_add] <;> ring

end Horizon.Light
