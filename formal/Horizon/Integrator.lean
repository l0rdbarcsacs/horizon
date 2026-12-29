module

public import Mathlib.Basic.Real.Basic
import Mathlib.Tactic.Ring

/-!
# One ray step and its dense output (HZ-006, HZ-007, HZ-011)

Scalar identities for `integrate`, `Segment::at`, `crossing` and `Clock::advance` in
`crates/optics/src/transfer.rs`. The force samples are components of the three vector
accelerations; no independence of the four coordinates is assumed. The normalized step
fraction is `t`, so tangents with respect to `t` include a factor of the step size `h`.
These real polynomial identities give neither truncation nor global error bounds and do
not model floating-point rounding.
-/

@[expose] public section

namespace Horizon.Integrator

/-- One component of the cubic stored for event location and clock sampling. -/
structure Segment where
  start : ℝ
  tangent : ℝ
  quadratic : ℝ
  cubic : ℝ

/-- Horner evaluation as in `Segment::at`. -/
noncomputable def Segment.eval (p : Segment) (t : ℝ) : ℝ :=
  p.start + (p.tangent + (p.quadratic + p.cubic * t) * t) * t

/-- The normalized slope used by the Newton correction in `crossing`. -/
noncomputable def Segment.slope (p : Segment) (t : ℝ) : ℝ :=
  p.tangent + t * (2 * p.quadratic + 3 * t * p.cubic)

/-- Exact Taylor expansion: after subtracting the tangent the remainder contains `d²`. -/
theorem Segment.expansion (p : Segment) (t d : ℝ) :
    p.eval (t + d) = p.eval t + p.slope t * d +
      d ^ 2 * (p.quadratic + (3 * t + d) * p.cubic) := by
  unfold Segment.eval Segment.slope
  ring

/-- Initial data and the three sampled accelerations for a Runge–Kutta–Nyström step. -/
structure Step where
  q : ℝ
  v : ℝ
  h : ℝ
  k1 : ℝ
  k2 : ℝ
  k3 : ℝ

/-- Position component at which the second force is sampled. -/
noncomputable def Step.stage2 (s : Step) : ℝ :=
  s.q + s.v * s.h * (1 / 2) + s.k1 * (1 / 8 * s.h ^ 2)

/-- Trial endpoint for the third force, distinct from the accepted endpoint in general. -/
noncomputable def Step.stage3 (s : Step) : ℝ :=
  s.q + s.v * s.h + s.k2 * (1 / 2 * s.h ^ 2)

/-- Position correction beyond the initial tangent. -/
noncomputable def Step.bend (s : Step) : ℝ :=
  (s.k1 + s.k2 * 2) * (s.h ^ 2 / 6)

/-- Velocity increment over the full step. -/
noncomputable def Step.change (s : Step) : ℝ :=
  (s.k1 + s.k2 * 4 + s.k3) * (s.h / 6)

/-- Cubic constructed before testing for a crossing. -/
noncomputable def Step.path (s : Step) : Segment :=
  ⟨s.q, s.v * s.h, s.bend * 3 - s.change * s.h, s.change * s.h - s.bend * 2⟩

/-- The cubic matches both accepted positions and both scaled velocities, for any forces. -/
theorem Step.endpoints (s : Step) :
    s.path.eval 0 = s.q ∧ s.path.slope 0 = s.v * s.h ∧
    s.path.eval 1 = s.q + (s.v * s.h + s.bend) ∧
    s.path.slope 1 = (s.v + s.change) * s.h := by
  simp only [Segment.eval, Segment.slope, Step.path]
  exact ⟨by ring, by ring, by ring, by ring⟩

/-- Equal samples, as obtained for acceleration identically `a` on the step. -/
noncomputable def constantStep (q v h a : ℝ) : Step := ⟨q, v, h, a, a, a⟩

/-- Uniformly accelerated motion after an elapsed parameter interval `u`. -/
noncomputable def uniform (q v a u : ℝ) : ℝ := q + v * u + a * u ^ 2 / 2

/-- Constant acceleration makes both force sampling positions exact. -/
theorem constant_stages (q v h a : ℝ) :
    (constantStep q v h a).stage2 = uniform q v a (h / 2) ∧
    (constantStep q v h a).stage3 = uniform q v a h := by
  simp only [Step.stage2, Step.stage3, constantStep, uniform]
  constructor <;> ring

/-- The accepted position and velocity agree with the uniform solution at `h`. -/
theorem constant_step (q v h a : ℝ) :
    q + (v * h + (constantStep q v h a).bend) = uniform q v a h ∧
    v + (constantStep q v h a).change = v + a * h := by
  simp only [Step.bend, Step.change, constantStep, uniform]
  constructor <;> ring

/-- At every fraction, the dense output reproduces the uniform position and tangent. -/
theorem constant_segment (q v h a t : ℝ) :
    (constantStep q v h a).path.eval t = uniform q v a (h * t) ∧
    (constantStep q v h a).path.slope t = (v + a * (h * t)) * h := by
  simp only [Segment.eval, Segment.slope, Step.path, Step.bend, Step.change, constantStep, uniform]
  constructor <;> ring

/-- One component of `Clock::advance` given its three sampled rates. -/
noncomputable def advance (h t left mid right : ℝ) : ℝ :=
  ((left + right) * 5 + mid * 8) * (h * t * (1 / 18))

/-- The factored expression implements the three exact Gauss–Legendre weights. -/
theorem advance_weights (h t left mid right : ℝ) :
    advance h t left mid right = h * t * (5 / 18 * left + 8 / 18 * mid + 5 / 18 * right) := by
  unfold advance
  ring

/-- A constant rate integrates exactly even over a partial step, regardless of node positions. -/
theorem advance_constant (h t rate : ℝ) : advance h t rate rate rate = h * t * rate := by
  rw [advance_weights]
  ring

end Horizon.Integrator
