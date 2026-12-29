module

public import Mathlib.Analysis.Real.Sqrt
public import Mathlib.Analysis.SpecialFunctions.Trigonometric.Inverse
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.NormNum
import Mathlib.Tactic.Positivity
import Mathlib.Tactic.Ring

/-!
# Kerr horizons, photon orbits and frame dragging in units G = c = M = 1

HZ-013: `crates/physics/src/lib.rs` (`spin_gap`, `horizon`, `scaled_delta`) and
`crates/optics/src/transfer.rs` (`integrate`) use the two roots of Δ.
The physics crate's `photon_radius` selects the equatorial orbit moving toward increasing φ.
HZ-007: `integrate` and `crates/web/src/experiments.rs` (`dragging`) use the
subtractive form of A; `lapse` in the physics crate uses its positive-sum form.
These are unscaled real identities, without floating-point rounding or angular snapping.
-/

@[expose] public section

namespace Horizon.Kerr

noncomputable def spinGap (a : ℝ) : ℝ := Real.sqrt ((1 - a) * (1 + a))

noncomputable def horizon (a : ℝ) : ℝ := 1 + spinGap a

noncomputable def innerHorizon (a : ℝ) : ℝ := 1 - spinGap a

noncomputable def radialDelta (a r : ℝ) : ℝ := r ^ 2 - 2 * r + a ^ 2

private theorem spinGap_sq {a : ℝ} (ha : |a| ≤ 1) :
    spinGap a ^ 2 = (1 - a) * (1 + a) := by
  obtain ⟨hlo, hhi⟩ := abs_le.mp ha
  exact Real.sq_sqrt (mul_nonneg (sub_nonneg.mpr hhi) (by linarith))

/-- Reversing an admissible spin preserves the outer radius, including at extremality. -/
theorem horizon_spec {a : ℝ} (ha : |a| ≤ 1) :
    horizon (-a) = horizon a ∧ 1 ≤ horizon a ∧ horizon a ≤ 2 := by
  have hg : 0 ≤ spinGap a := Real.sqrt_nonneg _
  unfold horizon
  refine ⟨?_, le_add_of_nonneg_right hg, ?_⟩
  · unfold spinGap
    rw [show (1 - -a) * (1 + -a) = (1 - a) * (1 + a) by ring]
  · linarith only [spinGap_sq ha, sq_nonneg a, sq_nonneg (spinGap a - 1)]

theorem horizon_endpoints : horizon 0 = 2 ∧ horizon 1 = 1 ∧ horizon (-1) = 1 := by
  norm_num [horizon, spinGap]

theorem delta_factor {a : ℝ} (ha : |a| ≤ 1) (r : ℝ) :
    radialDelta a r = (r - horizon a) * (r - innerHorizon a) := by
  unfold radialDelta horizon innerHorizon
  linarith only [spinGap_sq ha]

theorem delta_pos {a r : ℝ} (ha : |a| ≤ 1) (hr : horizon a < r) :
    0 < radialDelta a r := by
  have hg : 0 ≤ spinGap a := Real.sqrt_nonneg _
  have hle : innerHorizon a ≤ horizon a :=
    (sub_le_self 1 hg).trans (le_add_of_nonneg_right hg)
  rw [delta_factor ha r]
  exact mul_pos (sub_pos.mpr hr) (sub_pos.mpr (hle.trans_lt hr))

/-- Positive-φ equatorial photon orbit, with signed dimensionless spin. -/
noncomputable def photonRadius (a : ℝ) : ℝ :=
  2 * (1 + Real.cos (2 / 3 * Real.arccos (-a)))

theorem photonRadius_zero : photonRadius 0 = 3 := by
  rw [photonRadius, neg_zero, Real.arccos_zero,
    show 2 / 3 * (Real.pi / 2) = Real.pi / 3 by ring, Real.cos_pi_div_three]
  norm_num

theorem photonRadius_strictAntiOn : StrictAntiOn photonRadius (Set.Icc (-1) 1) := by
  intro a ha b hb hab
  have hθ : Real.arccos (-a) < Real.arccos (-b) :=
    Real.arccos_lt_arccos (by linarith [hb.2]) (neg_lt_neg hab) (by linarith [ha.1])
  have hc : Real.cos (2 / 3 * Real.arccos (-b)) < Real.cos (2 / 3 * Real.arccos (-a)) :=
    Real.cos_lt_cos_of_nonneg_of_le_pi
      (mul_nonneg (by norm_num) (Real.arccos_nonneg _))
      (by linarith [Real.arccos_le_pi (-b), Real.pi_pos])
      (mul_lt_mul_of_pos_left hθ (by norm_num))
  unfold photonRadius
  linarith only [hc]

theorem photonRadius_lt_opposite {a : ℝ} (ha : 0 < a) (ha' : a ≤ 1) :
    photonRadius a < photonRadius (-a) := by
  apply photonRadius_strictAntiOn
  · exact ⟨by linarith, by linarith⟩
  · exact ⟨by linarith, ha'⟩
  · linarith

/-- The squared radial equation alone does not distinguish the two orientations. -/
theorem photonRadius_radial {a : ℝ} (ha : |a| ≤ 1) :
    photonRadius a * (photonRadius a - 3) ^ 2 = 4 * a ^ 2 := by
  obtain ⟨hlo, hhi⟩ := abs_le.mp ha
  calc
    _ = 2 * (1 + Real.cos (3 * (2 / 3 * Real.arccos (-a)))) := by
      unfold photonRadius
      rw [Real.cos_three_mul]
      ring
    _ = 4 * a ^ 2 := by
      rw [show 3 * (2 / 3 * Real.arccos (-a)) = 2 * Real.arccos (-a) by ring,
        Real.cos_two_mul, Real.cos_arccos (by linarith : -1 ≤ -a) (by linarith)]
      ring

/-- The argument `s` represents sin θ. -/
noncomputable def area (a r s : ℝ) : ℝ :=
  (r ^ 2 + a ^ 2) ^ 2 - a ^ 2 * radialDelta a r * s ^ 2

/-- The two forms agree for any consistent sine and cosine pair. -/
theorem area_eq (a r : ℝ) {s c : ℝ} (hsc : s ^ 2 + c ^ 2 = 1) :
    area a r s = (r ^ 2 + a ^ 2) * (r ^ 2 + a ^ 2 * c ^ 2) + 2 * r * a ^ 2 * s ^ 2 := by
  unfold area radialDelta
  rw [show c ^ 2 = 1 - s ^ 2 by linarith]
  ring

theorem area_pos (a : ℝ) {r s c : ℝ} (hr : 0 < r) (hsc : s ^ 2 + c ^ 2 = 1) :
    0 < area a r s := by
  rw [area_eq a r hsc]
  positivity

noncomputable def dragging (a r θ : ℝ) : ℝ := 2 * a * r / area a r (Real.sin θ)

/-- At positive radius the angular velocity is odd in spin and positive precisely for a > 0. -/
theorem dragging_spec (a θ : ℝ) {r : ℝ} (hr : 0 < r) :
    dragging (-a) r θ = -dragging a r θ ∧ (0 < dragging a r θ ↔ 0 < a) := by
  unfold dragging
  constructor
  · unfold area radialDelta
    rw [neg_sq, mul_neg, neg_mul, neg_div]
  · rw [lt_div_iff₀ (area_pos a hr (Real.sin_sq_add_cos_sq θ)), zero_mul]
    constructor
    · intro h
      apply lt_of_not_ge
      intro ha
      linarith only [h, mul_nonpos_of_nonpos_of_nonneg ha hr.le]
    · intro ha
      positivity

end Horizon.Kerr
