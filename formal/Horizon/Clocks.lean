module

public import Horizon.Units
public import Mathlib.Analysis.Real.Sqrt
import Mathlib.Tactic.NormNum
import Mathlib.Tactic.Positivity
import Mathlib.Tactic.Ring

/-!
# Schwarzschild clocks, radial infall and tides

HZ-002 and HZ-009 specialize `physics/src/lib.rs::lapse` to zero spin. The infall
rates are those of `web/src/state.rs::fall_step` before numerical integration,
with the velocity in `State::sync_observer` and `web/src/experiments.rs::preset`.
HZ-010 uses the two-meter instrument in `web/src/experiments.rs::measurements`.
Radii are in units of GM/c²; the clock and infall results assume the exterior.
-/

@[expose] public section

namespace Horizon.Clocks

open Horizon.Units

private theorem compactness_bounds {r : ℝ} (hr : 2 < r) : 0 < 2 / r ∧ 2 / r < 1 := by
  have hr₀ : 0 < r := lt_trans (by norm_num) hr
  exact ⟨div_pos (by norm_num) hr₀, (div_lt_one hr₀).mpr hr⟩

private theorem sqrt_bounds {x : ℝ} (hx : 0 < x) (h : x < 1) :
    0 < Real.sqrt x ∧ Real.sqrt x < 1 := by
  have hlt := Real.sqrt_lt_sqrt hx.le h
  rw [Real.sqrt_one] at hlt
  exact ⟨Real.sqrt_pos.mpr hx, hlt⟩

/-- Proper seconds per coordinate second for a hovering clock (HZ-002). -/
noncomputable def hoverRate (r : ℝ) : ℝ := Real.sqrt (1 - 2 / r)

theorem hoverRate_bounds {r : ℝ} (hr : 2 < r) : 0 < hoverRate r ∧ hoverRate r < 1 := by
  obtain ⟨lo, hi⟩ := compactness_bounds hr
  exact sqrt_bounds (sub_pos.mpr hi) (sub_lt_self _ lo)

theorem hoverRate_strictMonoOn : StrictMonoOn hoverRate (Set.Ioi 2) := by
  intro r hr s _ hrs
  change 2 < r at hr
  have hr₀ : 0 < r := lt_trans (by norm_num) hr
  exact Real.sqrt_lt_sqrt (sub_nonneg.mpr (compactness_bounds hr).2.le)
    (sub_lt_sub_left (div_lt_div_of_pos_left (by norm_num) hr₀ hrs) 1)

/-- For a drop from rest at infinity, dr/dτ also equals the local radial v/c (HZ-009). -/
noncomputable def fallVelocity (r : ℝ) : ℝ := -Real.sqrt (2 / r)

/-- The Schwarzschild lapse including time dilation from purely radial motion. -/
noncomputable def radialLapse (r v : ℝ) : ℝ := Real.sqrt ((1 - 2 / r) * (1 - v ^ 2))

theorem fallVelocity_bounds {r : ℝ} (hr : 2 < r) : -1 < fallVelocity r ∧ fallVelocity r < 0 := by
  obtain ⟨lo, hi⟩ := compactness_bounds hr
  obtain ⟨hpos, hlt⟩ := sqrt_bounds lo hi
  exact ⟨neg_lt_neg hlt, neg_lt_zero.mpr hpos⟩

theorem fall_lapse {r : ℝ} (hr : 2 < r) : radialLapse r (fallVelocity r) = 1 - 2 / r := by
  obtain ⟨lo, hi⟩ := compactness_bounds hr
  rw [radialLapse, fallVelocity, neg_sq, Real.sq_sqrt lo.le, ← sq, Real.sqrt_sq_eq_abs,
    abs_of_pos (sub_pos.mpr hi)]

/-- At zero spin, Σ = r² and A = r⁴. The instantaneous rates obey dr/dt = (dr/dτ)(dτ/dt). -/
theorem fall_step_rates {r : ℝ} (hr : 2 < r) :
    (r ^ 2 - 2 * r) * r ^ 2 / (r ^ 2) ^ 2 = radialLapse r (fallVelocity r) ∧
    -Real.sqrt (2 * r * r ^ 2) * (r ^ 2 - 2 * r) / (r ^ 2) ^ 2 =
      fallVelocity r * radialLapse r (fallVelocity r) := by
  have hr₀ : 0 < r := lt_trans (by norm_num) hr
  have htime : (r ^ 2 - 2 * r) * r ^ 2 / (r ^ 2) ^ 2 = 1 - 2 / r := by
    have harea : 0 < (r ^ 2) ^ 2 := by positivity
    rw [show 1 - 2 / r = (r - 2) / r by rw [sub_div, div_self hr₀.ne'],
      div_eq_div_iff harea.ne' hr₀.ne']
    ring
  have hroot : Real.sqrt (2 * r * r ^ 2) = Real.sqrt (2 / r) * r ^ 2 := by
    have hp : 0 ≤ 2 * r * r ^ 2 := by positivity
    have hv : 0 ≤ Real.sqrt (2 / r) * r ^ 2 := by positivity
    rw [Real.sqrt_eq_iff_eq_sq hp hv, mul_pow, Real.sq_sqrt (compactness_bounds hr).1.le,
      div_mul_eq_mul_div, eq_div_iff hr₀.ne']
    ring
  rw [fall_lapse hr]
  refine ⟨htime, ?_⟩
  rw [hroot, ← htime, fallVelocity]
  ring

/-- Relative acceleration in m/s² along either transverse two-meter axis (HZ-010). -/
noncomputable def transverse (r massSolar : ℝ) : ℝ := -2 / (r ^ 3 * tg massSolar ^ 2)

/-- Relative acceleration along the radial two-meter axis. -/
noncomputable def radial (r massSolar : ℝ) : ℝ := -2 * transverse r massSolar

theorem tidal_signs_and_trace {r m : ℝ} (hr : 0 < r) (hm : 0 < m) :
    0 < radial r m ∧ transverse r m < 0 ∧ radial r m + 2 * transverse r m = 0 := by
  have ht : transverse r m < 0 :=
    div_neg_of_neg_of_pos (by norm_num) (mul_pos (pow_pos hr 3) (pow_pos (tg_pos hm) 2))
  exact ⟨mul_pos_of_neg_of_neg (by norm_num) ht, ht, by unfold radial; ring⟩

/-- Scale the mass while holding the dimensionless radius and instrument length fixed. -/
theorem tidal_inverse_square {r m scale : ℝ} (hr : 0 < r) (hm : 0 < m) (hs : 0 < scale) :
    radial r (scale * m) = radial r m / scale ^ 2 ∧
    transverse r (scale * m) = transverse r m / scale ^ 2 := by
  have ht : transverse r (scale * m) = transverse r m / scale ^ 2 := by
    have ht₀ := tg_pos hm
    have hd : 0 < r ^ 3 * tg m ^ 2 := by positivity
    have hd' : 0 < r ^ 3 * (scale * tg m) ^ 2 := by positivity
    unfold transverse
    rw [tg_mul, eq_div_iff (pow_pos hs 2).ne', div_mul_eq_mul_div, div_eq_div_iff hd'.ne' hd.ne']
    ring
  refine ⟨?_, ht⟩
  unfold radial
  rw [ht, mul_div_assoc]

end Horizon.Clocks
