module

public import Mathlib.Analysis.SpecialFunctions.Trigonometric.Inverse
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.LinearCombination
import Mathlib.Tactic.Ring

/-!
# Camera rays and source evolution (HZ-015)

Real-arithmetic identities for `physics/src/lib.rs::direction`,
`physics/src/ray.rs::Orbit::launch` and `optics/src/transfer.rs::integrate`.
The HZ-015 readouts in `web/src/experiments.rs::{measurements, probe, live_values}`
use a purely azimuthal boost and phases converted to degrees only after division.
These results concern the launch and readout formulas, not numerical ray integration.
-/

@[expose] public section

namespace Horizon.Camera

/-- Rotating two coordinates preserves their sum of squares. -/
theorem rotation_sq (α x y : ℝ) :
    (Real.cos α * x - Real.sin α * y) ^ 2 + (Real.sin α * x + Real.cos α * y) ^ 2 =
      x ^ 2 + y ^ 2 := by
  linear_combination (x ^ 2 + y ^ 2) * Real.sin_sq_add_cos_sq α

/-- Squared length in the orthonormal (outward, down, right) camera frame. -/
noncomputable def normSq (d : ℝ × ℝ × ℝ) : ℝ :=
  d.1 ^ 2 + d.2.1 ^ 2 + d.2.2 ^ 2

/-- Pitch in the radial-polar plane, then yaw in the radial-azimuthal plane. -/
noncomputable def pitchYaw (pitch yaw r θ φ : ℝ) : ℝ × ℝ × ℝ :=
  let b := Real.cos pitch * r - Real.sin pitch * θ
  (Real.cos yaw * b + Real.sin yaw * φ, Real.sin pitch * r + Real.cos pitch * θ,
    Real.cos yaw * φ - Real.sin yaw * b)

/-- The two aiming rotations preserve the length of any input ray. -/
theorem pitchYaw_normSq (pitch yaw r θ φ : ℝ) :
    normSq (pitchYaw pitch yaw r θ φ) = r ^ 2 + θ ^ 2 + φ ^ 2 := by
  dsimp only [normSq, pitchYaw]
  linear_combination rotation_sq pitch r θ +
    rotation_sq yaw φ (Real.cos pitch * r - Real.sin pitch * θ)

/-- For any nonzero homogeneous pinhole vector, roll leaves the normalizer unchanged
and the normalized, aimed backward sight line has unit length. -/
theorem direction_unit (roll pitch yaw r x y : ℝ) (h : 0 < r ^ 2 + x ^ 2 + y ^ 2) :
    let θ := -(x * Real.sin roll + y * Real.cos roll)
    let φ := x * Real.cos roll - y * Real.sin roll
    let n := Real.sqrt (r ^ 2 + θ ^ 2 + φ ^ 2)
    normSq (pitchYaw pitch yaw (r / n) (θ / n) (φ / n)) = 1 := by
  intro θ φ n
  have hs : r ^ 2 + θ ^ 2 + φ ^ 2 = r ^ 2 + x ^ 2 + y ^ 2 := by
    dsimp only [θ, φ]
    linear_combination rotation_sq roll x y
  have hp : 0 < r ^ 2 + θ ^ 2 + φ ^ 2 := h.trans_eq hs.symm
  have hn : n ^ 2 = r ^ 2 + θ ^ 2 + φ ^ 2 := Real.sq_sqrt hp.le
  rw [pitchYaw_normSq, div_pow, div_pow, div_pow, ← add_div, ← add_div, hn, div_self hp.ne']

/-- Carter's Q at launch, using the regular transverse variable `ell` with Lz = ell sin θ. -/
noncomputable def launchQ (θ pθ ell a E : ℝ) : ℝ :=
  pθ ^ 2 + Real.cos θ ^ 2 * (ell ^ 2 - (a * E) ^ 2)

/-- The separated radial constant K agrees with the sum of squares used at launch.
Neither division by sin θ nor normalization by the energy at infinity is needed. -/
theorem launchK_eq (θ pθ ell a E : ℝ) :
    launchQ θ pθ ell a E + (ell * Real.sin θ - a * E) ^ 2 =
      pθ ^ 2 + (ell - a * E * Real.sin θ) ^ 2 := by
  unfold launchQ
  linear_combination (ell ^ 2 - (a * E) ^ 2) * Real.sin_sq_add_cos_sq θ

/-- K is nonnegative even when Q is negative. -/
theorem launchK_nonneg (θ pθ ell a E : ℝ) :
    0 ≤ launchQ θ pθ ell a E + (ell * Real.sin θ - a * E) ^ 2 := by
  rw [launchK_eq]
  exact add_nonneg (sq_nonneg _) (sq_nonneg _)

/-- At signed subluminal velocity, the transverse deflection has sine β and cosine 1/γ. -/
theorem transverse_aberration (β : ℝ) (hlo : -1 < β) (hhi : β < 1) :
    let γ := (Real.sqrt (1 - β ^ 2))⁻¹
    Real.sin (Real.arcsin β) = β ∧ γ * Real.cos (Real.arcsin β) = 1 := by
  intro γ
  have h : 0 < 1 - β ^ 2 := by
    nlinarith only [mul_pos (sub_pos.mpr hhi) (sub_pos.mpr hlo)]
  refine ⟨Real.sin_arcsin hlo.le hhi.le, ?_⟩
  rw [Real.cos_arcsin]
  exact inv_mul_cancel₀ (Real.sqrt_pos.2 h).ne'

/-- Before wrapping, the source phase lag in radians is Ω times the lookback.
The sampled disk ring has inverse angular rate r √r + a, assumed positive. -/
theorem phase_lag (time delay inverseRate : ℝ) (hRate : 0 < inverseRate) :
    time / inverseRate - (time - delay) / inverseRate = delay / inverseRate ∧
      ((time - delay) / inverseRate < time / inverseRate ↔ 0 < delay) := by
  constructor
  · ring
  · rw [div_lt_div_iff_of_pos_right hRate]
    constructor <;> (intro h; linarith)

end Horizon.Camera
