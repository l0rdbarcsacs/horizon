module

public import Mathlib.Algebra.Order.BigOperators.Group.Finset
public import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.NormNum
import Mathlib.Tactic.Ring

/-!
# Observatory: natural weighting and one Högbom CLEAN step

`crates/radio/src/imaging.rs`: `project`, `phasors`, `dirty_beam`, `shifted` and
`reconstruct`. The Observatory is separate from the HZ-001 through HZ-015 presets.
We model real arithmetic and natural-number offsets, not floating-point roundoff.
-/

@[expose] public section

namespace Horizon.Imaging

/-- Inverse variance of one measured visibility quadrature. -/
noncomputable def naturalWeight (σ : ℝ) : ℝ := 1 / σ ^ 2

theorem naturalWeight_pos {σ : ℝ} (hσ : 0 < σ) : 0 < naturalWeight σ :=
  div_pos zero_lt_one (pow_pos hσ 2)

/-- Project unit visibilities using the real part of the product of the two phasors.
The row indices distinguish measurements even when their noise levels coincide. -/
noncomputable def dirtyBeam (rows : Finset ℕ) (σ : ℕ → ℝ) (east south : ℕ → ℝ × ℝ) : ℝ :=
  (∑ i ∈ rows, naturalWeight (σ i) *
    ((south i).1 * (east i).1 - (south i).2 * (east i).2)) *
    (∑ i ∈ rows, naturalWeight (σ i))⁻¹

/-- At zero lag both odd-grid phasors start at `(1, 0)`. At least one row must remain. -/
theorem dirtyBeam_center {rows : Finset ℕ} {σ : ℕ → ℝ}
    (hr : rows.Nonempty) (hσ : ∀ i ∈ rows, 0 < σ i) :
    dirtyBeam rows σ (fun _ ↦ (1, 0)) (fun _ ↦ (1, 0)) = 1 := by
  have hw : 0 < ∑ i ∈ rows, naturalWeight (σ i) :=
    Finset.sum_pos (fun i hi ↦ naturalWeight_pos (hσ i hi)) hr
  simp only [dirtyBeam, mul_one, mul_zero, sub_zero]
  exact mul_inv_cancel₀ hw.ne'

/-- Flat starting offset of the crop for a component at `(x, y)`. -/
def shiftedStart (x y : Fin 64) : ℕ := (63 - y.val) * 127 + 64 - 1 - x.val

/-- Every crop row has 64 readable entries, even for the last, possibly partial chunk.
The two lag coordinates stay in their own row and column without wrapping. -/
theorem shifted_safe (x y col row : Fin 64) :
    shiftedStart x y + row.val * 127 + col.val =
      (63 - y.val + row.val) * 127 + (63 - x.val + col.val) ∧
    63 - y.val + row.val < 127 ∧ 63 - x.val + col.val < 127 ∧
    shiftedStart x y + row.val * 127 + 64 ≤ 127 * 127 ∧
    shiftedStart x y + row.val * 127 + col.val < 127 * 127 := by
  unfold shiftedStart
  refine ⟨?_, ?_, ?_, ?_, ?_⟩ <;> omega

/-- The selected pixel always sees the center of the full beam. -/
theorem shifted_center (x y : Fin 64) :
    shiftedStart x y + y.val * 127 + x.val = 63 * 127 + 63 := by
  unfold shiftedStart
  omega

/-- Subtract the signed component through its shifted dirty-beam response at one pixel. -/
noncomputable def residualAfter (pixel peak response : ℝ) : ℝ :=
  pixel - (1 / 10 * peak) * response

theorem peak_update (peak : ℝ) : residualAfter peak peak 1 = 9 / 10 * peak := by
  unfold residualAfter
  ring

/-- Strict decrease at the selected nonzero peak, regardless of sign, not at every pixel. -/
theorem peak_sq_decreases {peak : ℝ} (hp : peak ≠ 0) :
    residualAfter peak peak 1 ^ 2 < peak ^ 2 := by
  rw [peak_update, mul_pow]
  exact mul_lt_of_lt_one_left (sq_pos_of_ne_zero hp) (by norm_num)

/-- At any pixel, reprojecting the accumulated components through the dirty beam
preserves the dirty image together with the residual. This is not Gaussian restoration. -/
theorem residual_add_reprojection (pixel projected peak response : ℝ) :
    residualAfter pixel peak response + (projected + (1 / 10 * peak) * response) =
      pixel + projected := by
  unfold residualAfter
  ring

end Horizon.Imaging
