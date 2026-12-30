module

public import Mathlib.Analysis.SpecialFunctions.Log.Basic
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.NormNum

/-!
# ORACLE: calibrated visibility inference

ORACLE is separate from the HZ-001 through HZ-015 guided experiments. These exact-real
contracts model `decode`, `prepare`, `Likelihood::chi2`, `Likelihood::refine` and
`sample_steps` in `crates/radio/src/oracle.rs`, with `Source::validate` and
`Observation::validate` from `crates/radio/src/lib.rs`. The shortlist uses `variance`,
`chi_square` and `initialize` in `tools/oracle/src/search.rs`.

Before sampling, `refine` starts from the `grid` incumbent. Its bounds assume a center in
the prior cube and allow any real step, independently of `linearize` and the Cholesky solve.
They do not establish IEEE arithmetic behavior, physical or surrogate accuracy, global
optimality or MCMC convergence.
-/

@[expose] public section

namespace Horizon.Oracle

/-- Solar masses relative to the target's positive nominal mass. -/
noncomputable def decodeMass (scale x : ℝ) : ℝ := (7 / 10 + 6 / 10 * x) * scale

/-- Signed dimensionless spin. -/
noncomputable def decodeSpin (y : ℝ) : ℝ := 18 / 10 * (y - 1 / 2)

/-- Decimal endpoint used for 15°, not an assertion of exact trigonometric equality. -/
noncomputable def cosAt15 : ℝ := 9659258262890683 / 10 ^ 16

/-- Decimal endpoint used for 85°. -/
noncomputable def cosAt85 : ℝ := 8715574274765814 / 10 ^ 17

/-- The orientation coordinate interpolates in cosine before the inverse cosine and clamp. -/
noncomputable def decodeCos (z : ℝ) : ℝ := cosAt15 - (cosAt15 - cosAt85) * z

/-- The closed prior cube maps into the prescribed mass, spin and cosine ranges. -/
theorem decode_bounds {scale x y z : ℝ} (hs : 0 < scale)
    (hx : 0 ≤ x ∧ x ≤ 1) (hy : 0 ≤ y ∧ y ≤ 1) (hz : 0 ≤ z ∧ z ≤ 1) :
    (7 / 10 * scale ≤ decodeMass scale x ∧ decodeMass scale x ≤ 13 / 10 * scale) ∧
    (-9 / 10 ≤ decodeSpin y ∧ decodeSpin y ≤ 9 / 10) ∧
    cosAt85 ≤ decodeCos z ∧ decodeCos z ≤ cosAt15 := by
  have hspan : 0 ≤ cosAt15 - cosAt85 := by norm_num [cosAt15, cosAt85]
  unfold decodeMass decodeSpin decodeCos
  refine ⟨⟨?_, ?_⟩, ⟨?_, ?_⟩, ?_, ?_⟩
  · exact mul_le_mul_of_nonneg_right (by linarith only [hx.1]) hs.le
  · exact mul_le_mul_of_nonneg_right (by linarith only [hx.2]) hs.le
  · linarith only [hy.1]
  · linarith only [hy.2]
  · linarith only [mul_le_mul_of_nonneg_left hz.2 hspan]
  · exact sub_le_self _ (mul_nonneg hspan hz.1)

/-- Thermal variance plus the assumed 0.015 Jy atlas error in quadrature. -/
noncomputable def variance (sigma : ℝ) : ℝ := sigma ^ 2 + (15 / 1000) ^ 2

/-- Even zero thermal RMS leaves a strictly positive denominator. -/
theorem variance_pos (sigma : ℝ) : 0 < variance sigma := by
  unfold variance
  exact add_pos_of_nonneg_of_pos (sq_nonneg sigma) (by norm_num)

/-- Observed minus predicted visibility, with the thermal RMS of either component. -/
structure Residual where
  re : ℝ
  im : ℝ
  sigma : ℝ

/-- Exact per-row score used to rescore the accelerator's proposals. -/
noncomputable def contribution (r : Residual) : ℝ :=
  (r.re ^ 2 + r.im ^ 2) / variance r.sigma

/-- The score is nonnegative and agrees with the sampler's inverse-variance weighting. -/
theorem contribution_spec (r : Residual) :
    0 ≤ contribution r ∧
    contribution r = 1 / variance r.sigma * (r.re ^ 2 + r.im ^ 2) := by
  unfold contribution
  constructor
  · exact div_nonneg (add_nonneg (sq_nonneg _) (sq_nonneg _)) (variance_pos _).le
  · rw [div_eq_mul_inv, one_div, mul_comm]

/-- Complete the score from a running sum without any early exits. -/
noncomputable def finishChi2 (acc : ℝ) (rows : List Residual) : ℝ :=
  rows.foldl (fun total r ↦ total + contribution r) acc

/-- At every prefix of an accepted evaluation the strict early-exit test must be false. -/
theorem cutoff_safe (rows : List Residual) (acc cutoff : ℝ)
    (accepted : finishChi2 acc rows ≤ cutoff) : acc ≤ cutoff := by
  induction rows generalizing acc with
  | nil => exact accepted
  | cons r rest ih =>
    exact (le_add_of_nonneg_right (contribution_spec r).1).trans
      (ih (acc + contribution r) accepted)

/-- One coordinate of the projected step after `n` midpoint backtracks toward the center. -/
noncomputable def refineTrial (center delta : ℝ) : ℕ → ℝ
  | 0 => min 1 (max 0 (center + delta))
  | n + 1 => (refineTrial center delta n + center) / 2

/-- Both the initial projection and every subsequent midpoint stay in the prior interval. -/
theorem refineTrial_bounds {center : ℝ} (hc : 0 ≤ center ∧ center ≤ 1) (delta : ℝ) (n : ℕ) :
    0 ≤ refineTrial center delta n ∧ refineTrial center delta n ≤ 1 := by
  induction n with
  | zero => exact ⟨le_min zero_le_one (le_max_left _ _), min_le_left _ _⟩
  | succ n ih =>
    rw [refineTrial]
    exact ⟨by linarith only [ih.1, hc.1], by linarith only [ih.2, hc.2]⟩

/-- Each strict comparison preserves the cube and cannot worsen the incumbent's χ².
`cost` is the full real-valued χ², not the local quadratic model. With incumbent χ² as
cutoff, `cutoff_safe` already rules out early rejection of a strict improvement. -/
theorem refine_step (cost : (Fin 3 → ℝ) → ℝ) (center delta : Fin 3 → ℝ)
    (hc : ∀ i, 0 ≤ center i ∧ center i ≤ 1) (n : ℕ) :
    let trial := fun i ↦ refineTrial (center i) (delta i) n
    let chosen := if cost trial < cost center then trial else center
    cost chosen ≤ cost center ∧ ∀ i, 0 ≤ chosen i ∧ chosen i ≤ 1 := by
  dsimp only
  split
  next h => exact ⟨h.le, fun i ↦ refineTrial_bounds (hc i) (delta i) n⟩
  next => exact ⟨le_rfl, hc⟩

/-- Twice the log proposal-density ratio for the independence kernel of width 1.25. -/
noncomputable def correction (oldDistSq newDistSq : ℝ) : ℝ :=
  (newDistSq - oldDistSq) / (5 / 4) ^ 2

/-- For an open-interval draw, the cutoff compares against the capped likelihood ratio
multiplied by the proposal correction inside the cap. -/
theorem independence_accept_iff (oldCost newCost oldDistSq newDistSq : ℝ)
    {u : ℝ} (hu : 0 < u ∧ u < 1) :
    newCost ≤ oldCost + correction oldDistSq newDistSq - 2 * Real.log u ↔
    u ≤ min 1 (Real.exp ((oldCost - newCost) / 2) *
      Real.exp (correction oldDistSq newDistSq / 2)) := by
  rw [le_min_iff, ← Real.exp_add, ← Real.log_le_iff_le_exp hu.1]
  constructor
  · intro h
    exact ⟨hu.2.le, by linarith only [h]⟩
  · rintro ⟨_, h⟩
    linarith only [h]

/-- Shortlist scores here are physical χ² values, not the network's rankings. -/
noncomputable def bestCost (incumbent : ℝ) (scores : List ℝ) : ℝ :=
  scores.foldl (fun cost score ↦ if score < cost then score else cost) incumbent

/-- A shortlist of any quality cannot worsen the exact incumbent score. -/
theorem bestCost_le_incumbent (incumbent : ℝ) (scores : List ℝ) :
    bestCost incumbent scores ≤ incumbent := by
  induction scores generalizing incumbent with
  | nil => exact le_rfl
  | cons score rest ih =>
    change bestCost (if score < incumbent then score else incumbent) rest ≤ incumbent
    by_cases h : score < incumbent
    · rw [ite_eq_left h]
      exact (ih score).trans h.le
    · rw [ite_eq_right h]
      exact ih incumbent

/-- Four chains retain every post-warmup step, including repeats. Each measured row
supplies two real components and the model fits three parameters. -/
theorem sample_counts {draws rows : ℕ} (hd : 128 ≤ draws ∧ draws ≤ 8192)
    (hr : 3 ≤ rows ∧ rows ≤ 2048) :
    4 * (192 + draws) - 4 * 192 = 4 * draws ∧
    512 ≤ 4 * draws ∧ 4 * draws ≤ 32768 ∧ 64 ≤ draws / 2 ∧
    3 ≤ 2 * rows - 3 ∧ 2 * rows - 3 ≤ 4093 := by
  refine ⟨?_, ?_, ?_, ?_, ?_, ?_⟩ <;> omega

end Horizon.Oracle
