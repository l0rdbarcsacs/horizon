module

public import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Ring

/-!
# Radio atlas interpolation and layout

`crates/radio/src/model.rs`: `cubic`, `Atlas::new`, `Atlas::predict` and `Atlas::interpolate`.
The radio inverse model is separate from the numbered HZ-001 through HZ-015 experiments.

With `rg_rad` from `crates/radio/src/lib.rs`, `bins = rg_rad * FIELD_RG * 10⁹ * FFT / N`.
For a validated source and a baseline of at most 15 Gλ, we **assume** the stated bounds on
`x = floor(34 + sign(v) * u * bins)` and `y = floor(|v| * bins)` and on the clamped spin and
inclination cells. The extra row at v = −1 absorbs the vertical shift of the stencil.
The proofs concern real weights and natural indices, not floating-point casts or quantization.
-/

@[expose] public section

namespace Horizon.Atlas

/-- The four native weights applied along one axis, to either component of a complex sample. -/
noncomputable def cubic (t : ℝ) (f : ℝ → ℝ) : ℝ :=
  let a := 1 - t
  let b := 2 - t
  let c := 1 + t
  (-t * a * b / 6) * f (-1) + (c * a * b / 2) * f 0 +
    (c * t * b / 2) * f 1 + (-c * t * a / 6) * f 2

theorem reproduces_constant (t k : ℝ) : cubic t (fun _ ↦ k) = k := by
  dsimp only [cubic]
  ring

theorem reproduces_linear (t a b : ℝ) : cubic t (fun x ↦ a * x + b) = a * t + b := by
  dsimp only [cubic]
  ring

theorem reproduces_quadratic (t a b c : ℝ) :
    cubic t (fun x ↦ a * x ^ 2 + b * x + c) = a * t ^ 2 + b * t + c := by
  dsimp only [cubic]
  ring

theorem reproduces_cubic (t a b c d : ℝ) :
    cubic t (fun x ↦ a * x ^ 3 + b * x ^ 2 + c * x + d) =
      a * t ^ 3 + b * t ^ 2 + c * t + d := by
  dsimp only [cubic]
  ring

def planeSize : ℕ := 69 * 36

def sampleCount : ℕ := planeSize * 20 * 15

/-- The HZKERR01 header followed by pairs of signed 16-bit components. -/
def byteCount : ℕ := 8 + 4 * sampleCount

theorem atlas_size : sampleCount = 745200 ∧ byteCount = 2980808 := ⟨rfl, rfl⟩

/-- Sample index of the start of slice `j`, with spin and inclination offsets `ds`, `da`. -/
def rowStart (x y s a ds da j : ℕ) : ℕ :=
  let base := (s * 20 + a) * planeSize + (y * 69 + x - 1)
  base + ds * (20 * planeSize) + da * planeSize + j * 69

/-- The subtraction is guarded and the whole four-sample slice stays in its intended row. -/
theorem row_slice {x : ℕ} (y s a ds da j : ℕ) (hx : 1 ≤ x) (hx' : x ≤ 66) :
    let row := ((s + ds) * 20 + (a + da)) * planeSize + (y + j) * 69
    1 ≤ y * 69 + x ∧ rowStart x y s a ds da j = row + (x - 1) ∧
      rowStart x y s a ds da j + 4 ≤ row + 69 := by
  dsimp only [rowStart, planeSize]
  refine ⟨?_, ?_, ?_⟩ <;> omega

/-- Every point of every 4×4 stencil on the four adjacent planes fits, including its last byte. -/
theorem stencil_bounds {x y s a ds da j i : ℕ}
    (hx : 1 ≤ x) (hx' : x ≤ 66) (hy : y ≤ 32) (hs : s ≤ 13) (ha : a ≤ 18)
    (hds : ds < 2) (hda : da < 2) (hj : j < 4) (hi : i < 4) :
    s + ds < 15 ∧ a + da < 20 ∧ y + j < 36 ∧ x - 1 + i < 69 ∧
      rowStart x y s a ds da j + i < sampleCount ∧
      8 + 4 * (rowStart x y s a ds da j + i) + 4 ≤ byteCount := by
  have hrow := (row_slice y s a ds da j hx hx').2.2
  dsimp only [byteCount, sampleCount, planeSize] at hrow ⊢
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_⟩ <;> omega

end Horizon.Atlas
