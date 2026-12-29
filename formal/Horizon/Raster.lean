module

import Lean.Elab.Tactic.Omega

/-!
# Raster geometry and export budgets

`crates/titan/src/gpu.rs` (`Renderer::draw`, `pitch`, `Renderer::pixels`) and
`gpu/shader/src/lib.rs` (`compute`) use the same eight-lane geometry on each axis.
The export formulas come from `Frame::capture` in `crates/web/src/output/download.rs`
and `sample_count`, `Render::dimensions` and `Raster::pixel` in `crates/cli/src/render.rs`.
These are integer bounds on the image grid, not on the ray physics (e.g. the disk
hit in HZ-015), machine arithmetic or floating-point conversions.
-/

@[expose] public section

namespace Horizon.Raster

/-- Number of workgroups along one image axis. -/
def groups (n : Nat) : Nat := (n + 7) / 8

/-- Even a partial final tile covers the axis with at most seven excess lanes. -/
theorem dispatch_bounds (n : Nat) : n ≤ 8 * groups n ∧ 8 * groups n ≤ n + 7 := by
  unfold groups
  omega

/-- Each in-bounds coordinate belongs to one and only one dispatched tile and lane. -/
theorem tile_lane {i n : Nat} (hi : i < n) :
    i / 8 < groups n ∧ i % 8 < 8 ∧ 8 * (i / 8) + i % 8 = i ∧
      ∀ tile lane : Nat, lane < 8 → 8 * tile + lane = i → tile = i / 8 ∧ lane = i % 8 := by
  refine ⟨?_, Nat.mod_lt i (by decide), Nat.div_add_mod i 8, ?_⟩
  · have h := (dispatch_bounds n).1
    omega
  · intro tile lane hl he
    omega

/-- RGBA8 row size rounded up to the 256-byte copy alignment. -/
def pitch (width : Nat) : Nat := 256 * ((4 * width + 255) / 256)

/-- The unpadded slice fits both its row and the complete readback allocation. -/
theorem pitch_safe (width : Nat) :
    256 ∣ pitch width ∧ 4 * width ≤ pitch width ∧ pitch width ≤ 4 * width + 255 ∧
      ∀ row height : Nat, row < height → pitch width * row + 4 * width ≤ pitch width * height := by
  have h : 4 * width ≤ pitch width := by unfold pitch; omega
  refine ⟨⟨(4 * width + 255) / 256, rfl⟩, h, ?_, ?_⟩
  · unfold pitch
    omega
  · intro row height hr
    have hrows : row.succ ≤ height := hr
    have hfit := Nat.mul_le_mul_left (pitch width) hrows
    rw [Nat.mul_succ] at hfit
    omega

/-- Pixel budget shared by portrait and landscape exports. -/
def maxPixels : Nat := 4096 * 2160

/-- `rounded` is the short edge after aspect-ratio rounding, before the final clamp. -/
def shortEdge (long rounded : Nat) : Nat := min (max rounded 1) (maxPixels / long)

/-- Assume the long edge already passed the web size limit. Rounding may give zero. -/
theorem web_cap {long : Nat} (rounded : Nat) (hpos : 0 < long) (hmax : long ≤ 16384) :
    1 ≤ shortEdge long rounded ∧ long * shortEdge long rounded ≤ maxPixels ∧
      shortEdge long rounded * long ≤ maxPixels := by
  have hdiv : 1 ≤ maxPixels / long := by
    apply (Nat.le_div_iff_mul_le hpos).2
    rw [Nat.one_mul]
    exact Nat.le_trans hmax (by decide)
  have hs : 1 ≤ shortEdge long rounded ∧ shortEdge long rounded ≤ maxPixels / long := by
    unfold shortEdge
    omega
  have harea := (Nat.le_div_iff_mul_le hpos).1 hs.2
  refine ⟨hs.1, ?_, harea⟩
  rw [Nat.mul_comm]
  exact harea

/-- A square sample count accepted by the CLI has at most 32 strata on each axis. -/
theorem strata_bounds {samples grid : Nat} (hpos : 1 ≤ samples) (hcap : samples ≤ 1024)
    (hsq : grid * grid = samples) : 1 ≤ grid ∧ grid ≤ 32 := by
  have hzero : grid ≠ 0 := by
    intro hz
    subst grid
    omega
  refine ⟨by omega, Nat.le_of_not_gt ?_⟩
  intro h
  have h33 : 33 ≤ grid := h
  have hlarge := Nat.mul_le_mul h33 h33
  omega

/-- In units of `1 / (2 * grid)` pixels, the sample is strictly inside its own cell. -/
theorem center_in_cell {i grid : Nat} (hi : i < grid) :
    2 * i < 2 * i + 1 ∧ 2 * i + 1 < 2 * (i + 1) ∧ 2 * (i + 1) ≤ 2 * grid := by
  omega

/-- The CLI's 8K UHD preset at the maximum sample count, in rays per frame. -/
theorem eight_k_cost : (7680 : Nat) * 4320 * 1024 = 33_973_862_400 := by decide

end Horizon.Raster
