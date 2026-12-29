module

public import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.NormNum
import Mathlib.Tactic.Ring

/-!
# Camera keyframes

Exact-real model of `Shot::load` and `Shot::interpolate` in `crates/scene/src/lib.rs`.
The horizon is a parameter: `crates/physics/src/lib.rs` supplies `horizon` (the Kerr radius
in HZ-013). The velocity condition is the open disk from `Camera::is_valid`, not a claim
about rounding in the loader's additional single-precision check.
-/

@[expose] public section

namespace Horizon.Scene

/-- Camera weight on the closed phase interval, including the two early returns. -/
noncomputable def smoothstep (t : ℝ) : ℝ := t ^ 2 * (3 - 2 * t)

noncomputable def mix (u x y : ℝ) : ℝ := (1 - u) * x + u * y

/-- Reconstruct the radius from the new horizon and the two original clearances. -/
noncomputable def radius (horizon : ℝ → ℝ) (t a b r s : ℝ) : ℝ :=
  horizon (mix (smoothstep t) a b) + mix (smoothstep t) (r - horizon a) (s - horizon b)

theorem smoothstep_endpoints : smoothstep 0 = 0 ∧ smoothstep 1 = 1 := by
  norm_num [smoothstep]

theorem smoothstep_bounds {t : ℝ} (ht : 0 ≤ t) (ht' : t ≤ 1) :
    0 ≤ smoothstep t ∧ smoothstep t ≤ 1 := by
  unfold smoothstep
  constructor
  · exact mul_nonneg (sq_nonneg t) (by linarith only [ht'])
  · rw [← sub_nonneg, show 1 - t ^ 2 * (3 - 2 * t) = (1 - t) ^ 2 * (1 + 2 * t) by ring]
    exact mul_nonneg (sq_nonneg _) (by linarith only [ht])

private theorem mix_between {u : ℝ} (hu : 0 ≤ u ∧ u ≤ 1) (x y : ℝ) :
    min x y ≤ mix u x y ∧ mix u x y ≤ max x y := by
  have mono {a b c d : ℝ} (ha : a ≤ c) (hb : b ≤ d) : mix u a b ≤ mix u c d :=
    add_le_add (mul_le_mul_of_nonneg_left ha (sub_nonneg.mpr hu.2))
      (mul_le_mul_of_nonneg_left hb hu.1)
  have fixed (z : ℝ) : mix u z z = z := by unfold mix; ring
  constructor
  · simpa only [fixed] using mono (min_le_left x y) (min_le_right x y)
  · simpa only [fixed] using mono (le_max_left x y) (le_max_right x y)

/-- The loader allows either spin sign, including a sign change between keyframes. -/
theorem spin_bound {t a b : ℝ} (ht : 0 ≤ t) (ht' : t ≤ 1)
    (ha : |a| ≤ 998 / 1000) (hb : |b| ≤ 998 / 1000) :
    |mix (smoothstep t) a b| ≤ 998 / 1000 := by
  obtain ⟨ha₀, ha₁⟩ := abs_le.mp ha
  obtain ⟨hb₀, hb₁⟩ := abs_le.mp hb
  have h := mix_between (smoothstep_bounds ht ht') a b
  exact abs_le.mpr ⟨(le_min ha₀ hb₀).trans h.1, h.2.trans (max_le ha₁ hb₁)⟩

/-- Any common clearance survives even if the horizon is larger at an intermediate spin. -/
theorem radius_preserves_margin (horizon : ℝ → ℝ) {t a b r s m : ℝ}
    (ht : 0 ≤ t) (ht' : t ≤ 1) (hr : horizon a + m ≤ r) (hs : horizon b + m ≤ s) :
    horizon (mix (smoothstep t) a b) + m ≤ radius horizon t a b r s := by
  have h : m ≤ mix (smoothstep t) (r - horizon a) (s - horizon b) := by
    apply le_trans _ (mix_between (smoothstep_bounds ht ht') _ _).1
    exact le_min (by linarith only [hr]) (by linarith only [hs])
  unfold radius
  linarith only [h]

/-- `Shot::load` admits clearances down to 0.05 minus 10⁻¹², still strictly exterior. -/
theorem loaded_radius_exterior (horizon : ℝ → ℝ) {t a b r s : ℝ}
    (ht : 0 ≤ t) (ht' : t ≤ 1) (hr : horizon a + 1 / 20 - 1 / 10 ^ 12 ≤ r)
    (hs : horizon b + 1 / 20 - 1 / 10 ^ 12 ≤ s) :
    horizon (mix (smoothstep t) a b) + 1 / 20 - 1 / 10 ^ 12 ≤ radius horizon t a b r s ∧
      horizon (mix (smoothstep t) a b) < radius horizon t a b r s := by
  rw [add_sub_assoc] at hr hs
  have h := radius_preserves_margin horizon ht ht' hr hs
  have hm : (0 : ℝ) < 1 / 20 - 1 / 10 ^ 12 := by norm_num
  exact ⟨by rw [add_sub_assoc]; exact h, lt_of_lt_of_le (lt_add_of_pos_right _ hm) h⟩

private theorem speed_sq_convex {u : ℝ} (hu : 0 ≤ u ∧ u ≤ 1) (v₀ v₁ w₀ w₁ : ℝ) :
    mix u v₀ v₁ ^ 2 + mix u w₀ w₁ ^ 2 ≤ mix u (v₀ ^ 2 + w₀ ^ 2) (v₁ ^ 2 + w₁ ^ 2) := by
  calc
    _ = mix u (v₀ ^ 2 + w₀ ^ 2) (v₁ ^ 2 + w₁ ^ 2) -
        u * (1 - u) * ((v₀ - v₁) ^ 2 + (w₀ - w₁) ^ 2) := by unfold mix; ring
    _ ≤ _ := sub_le_self _ (mul_nonneg (mul_nonneg hu.1 (sub_nonneg.mpr hu.2))
      (add_nonneg (sq_nonneg _) (sq_nonneg _)))

/-- Azimuthal `v` and radial `w` remain jointly subluminal, not just componentwise. -/
theorem velocity_subluminal {t v₀ v₁ w₀ w₁ : ℝ} (ht : 0 ≤ t) (ht' : t ≤ 1)
    (h₀ : v₀ ^ 2 + w₀ ^ 2 < 1) (h₁ : v₁ ^ 2 + w₁ ^ 2 < 1) :
    mix (smoothstep t) v₀ v₁ ^ 2 + mix (smoothstep t) w₀ w₁ ^ 2 < 1 := by
  have hu := smoothstep_bounds ht ht'
  calc
    _ ≤ mix (smoothstep t) (v₀ ^ 2 + w₀ ^ 2) (v₁ ^ 2 + w₁ ^ 2) := speed_sq_convex hu _ _ _ _
    _ ≤ max (v₀ ^ 2 + w₀ ^ 2) (v₁ ^ 2 + w₁ ^ 2) := (mix_between hu _ _).2
    _ < 1 := max_lt h₀ h₁

/-- Time uses the raw phase, including when the second clock reading is earlier. -/
theorem time_between {t : ℝ} (ht : 0 ≤ t) (ht' : t ≤ 1) (x y : ℝ) :
    min x y ≤ x + (y - x) * t ∧ x + (y - x) * t ≤ max x y := by
  rw [show x + (y - x) * t = mix t x y by unfold mix; ring]
  exact mix_between ⟨ht, ht'⟩ x y

end Horizon.Scene
