module

public import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Ring

/-!
# Radio atlas interpolation and layout

`crates/radio/src/model.rs`: `cubic`, `spin_window`, `spin_stencil`, `Atlas::new`,
`Atlas::predict` and `Atlas::interpolate`.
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

/-- First spin plane in `spin_stencil`; subtraction on naturals saturates at zero. -/
def spinStart (cell : ℕ) : ℕ := min (cell - 1) 11

/-- The four planes contain both ends of the clamped cell, even at either grid boundary. -/
theorem spin_window_bounds {cell : ℕ} (hc : cell ≤ 13) :
    let s0 := spinStart cell
    s0 ≤ 11 ∧ s0 ≤ cell ∧ cell + 1 ≤ s0 + 3 ∧ s0 + 3 < 15 := by
  dsimp only [spinStart]
  refine ⟨?_, ?_, ?_, ?_⟩ <;> omega

/-- Exactly two windows straddle plane 10, where the physical spin step halves. -/
theorem spin_window_crossing (cell : ℕ) :
    (spinStart cell < 10 ∧ 10 < spinStart cell + 3) ↔ cell = 9 ∨ cell = 10 := by
  unfold spinStart
  constructor <;> omega

/-- The `bake` grid over the reals, with steps 0.15 and 0.075 meeting at spin 0.6. -/
noncomputable def spinNode (i : ℕ) : ℝ :=
  if i ≤ 10 then ((i : ℝ) - 6) * (3 / 20) else 3 / 5 + ((i : ℝ) - 10) * (3 / 40)

/-- Offsets from the second plane in units of the current cell's physical width. -/
noncomputable def spinNodes (cell : ℕ) : ℝ × ℝ × ℝ × ℝ :=
  let s0 := spinStart cell
  let step := spinNode (cell + 1) - spinNode cell
  let offset (i : ℕ) := (spinNode (s0 + i) - spinNode (s0 + 1)) / step
  (offset 0, offset 1, offset 2, offset 3)

theorem spin_nodes_9 : spinNodes 9 = (-1, 0, 1, 3 / 2) := by
  norm_num [spinNodes, spinNode, show spinStart 9 = 8 by rfl]

theorem spin_nodes_10 : spinNodes 10 = (-2, 0, 1, 2) := by
  norm_num [spinNodes, spinNode, show spinStart 10 = 9 by rfl]

/-- The reciprocal denominators of `spin_window` and the weighted sum for one component. -/
noncomputable def spinWindow (nodes : ℝ × ℝ × ℝ × ℝ) (t : ℝ) (f : ℝ → ℝ) : ℝ :=
  let (a, b, c, d) := nodes
  let ka := 1 / ((a - b) * (a - c) * (a - d))
  let kb := 1 / ((b - a) * (b - c) * (b - d))
  let kc := 1 / ((c - a) * (c - b) * (c - d))
  let kd := 1 / ((d - a) * (d - b) * (d - c))
  (t - b) * (t - c) * (t - d) * ka * f a +
    (t - a) * (t - c) * (t - d) * kb * f b +
    (t - a) * (t - b) * (t - d) * kc * f c +
    (t - a) * (t - b) * (t - c) * kd * f d

/-- `t = index - s0 - 1` need not be in `[0, 1]` in the first and last cells. -/
noncomputable def spinStencil (cell : ℕ) (t : ℝ) (f : ℝ → ℝ) : ℝ :=
  if cell = 9 ∨ cell = 10 then spinWindow (spinNodes cell) t f else cubic t f

/-- All branches reproduce any polynomial of degree at most three in the local coordinate. -/
theorem spin_reproduces_cubic (cell : ℕ) (t a b c d : ℝ) :
    spinStencil cell t (fun x ↦ a * x ^ 3 + b * x ^ 2 + c * x + d) =
      a * t ^ 3 + b * t ^ 2 + c * t + d := by
  unfold spinStencil
  split
  · rename_i h
    rcases h with rfl | rfl
    · rw [spin_nodes_9]
      dsimp only [spinWindow]
      ring
    · rw [spin_nodes_10]
      dsimp only [spinWindow]
      ring
  · exact reproduces_cubic t a b c d

def planeSize : ℕ := 69 * 36

def sampleCount : ℕ := planeSize * 20 * 15

/-- The HZKERR01 header followed by pairs of signed 16-bit components. -/
def byteCount : ℕ := 8 + 4 * sampleCount

theorem atlas_size : sampleCount = 745200 ∧ byteCount = 2980808 := ⟨rfl, rfl⟩

/-- Sample index of the start of slice `j`, with spin and inclination offsets `ds`, `da`. -/
def rowStart (x y s a ds da j : ℕ) : ℕ :=
  let base := ((s + ds) * 20 + a) * planeSize + (y * 69 + x - 1)
  base + da * planeSize + j * 69

/-- The subtraction is guarded and the whole four-sample slice stays in its intended row. -/
theorem row_slice {x : ℕ} (y s a ds da j : ℕ) (hx : 1 ≤ x) (hx' : x ≤ 66) :
    let row := ((s + ds) * 20 + (a + da)) * planeSize + (y + j) * 69
    1 ≤ y * 69 + x ∧ rowStart x y s a ds da j = row + (x - 1) ∧
      rowStart x y s a ds da j + 4 ≤ row + 69 := by
  dsimp only [rowStart, planeSize]
  refine ⟨?_, ?_, ?_⟩ <;> omega

/-- Each 4×4 stencil at four spins and two inclinations fits, including its last byte. -/
theorem stencil_bounds {x y s0 a ds da j i : ℕ}
    (hx : 1 ≤ x) (hx' : x ≤ 66) (hy : y ≤ 32) (hs : s0 ≤ 11) (ha : a ≤ 18)
    (hds : ds < 4) (hda : da < 2) (hj : j < 4) (hi : i < 4) :
    s0 + ds < 15 ∧ a + da < 20 ∧ y + j < 36 ∧ x - 1 + i < 69 ∧
      rowStart x y s0 a ds da j + i < sampleCount ∧
      8 + 4 * (rowStart x y s0 a ds da j + i) + 4 ≤ byteCount := by
  have hrow := (row_slice y s0 a ds da j hx hx').2.2
  dsimp only [byteCount, sampleCount, planeSize] at hrow ⊢
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_⟩ <;> omega

end Horizon.Atlas
