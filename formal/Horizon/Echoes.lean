module

public import Horizon.Units
public import Mathlib.Analysis.Real.Sqrt
public import Mathlib.Analysis.SpecialFunctions.Trigonometric.Basic
import Mathlib.Tactic.Linarith
import Mathlib.Tactic.NormNum
import Mathlib.Tactic.Ring

/-!
# HZ-001: two arrivals on one static clock

`crates/physics/src/flash.rs` (`redshift_factor`, `solve_pair`, `arrival`) supplies the
geometry and clock formulas. `crates/cli/src/main.rs` (`one_flash`) converts the delay to
seconds and checks the analytic bounds. The Fermat mean-value identity and the behavior of
impact along the turning branch are hypotheses, not conclusions about numerical quadrature.
-/

@[expose] public section

namespace Horizon.Echoes

open Horizon.Units

/-- Proper time per unit of coordinate time at the static observer, radius 6. -/
noncomputable def observerLapse : ℝ := Real.sqrt (1 - 2 / 6)

/-- Both rays have the same static emitter at radius 12 and the same receiver. -/
noncomputable def frequencyRatio : ℝ := Real.sqrt (1 - 2 / 12) / observerLapse

/-- Signed proper delay in gravitational time units, with B measured relative to A. -/
noncomputable def delay (tA tB : ℝ) : ℝ := (tB - tA) * observerLapse

noncomputable def lagSeconds (massSolar tA tB : ℝ) : ℝ := delay tA tB * tg massSolar

noncomputable def radians (degrees : ℝ) : ℝ := degrees * (Real.pi / 180)

theorem observerLapse_pos : 0 < observerLapse := by
  unfold observerLapse
  exact Real.sqrt_pos.mpr (by norm_num)

/-- Subtracting readings cancels the arbitrary zero of the observer's clock. -/
theorem delay_on_one_clock (origin tA tB : ℝ) :
    (origin + tB * observerLapse) - (origin + tA * observerLapse) = delay tA tB := by
  unfold delay
  ring

/-- The common frequency shift is a blueshift. -/
theorem frequencyRatio_blueshift : frequencyRatio ^ 2 = 5 / 4 ∧ 1 < frequencyRatio := by
  unfold frequencyRatio
  constructor
  · unfold observerLapse
    rw [div_pow, Real.sq_sqrt (by norm_num : (0 : ℝ) ≤ 1 - 2 / 12),
      Real.sq_sqrt (by norm_num : (0 : ℝ) ≤ 1 - 2 / 6)]
    norm_num
  · rw [lt_div_iff₀ observerLapse_pos, one_mul]
    unfold observerLapse
    exact Real.sqrt_lt_sqrt (by norm_num) (by norm_num)

/-- With dimensionless geometry held fixed, seconds scale linearly with mass. -/
theorem lagSeconds_mul (scale massSolar tA tB : ℝ) :
    lagSeconds (scale * massSolar) tA tB = scale * lagSeconds massSolar tA tB := by
  unfold lagSeconds
  rw [tg_mul]
  ring

/-- Chronology, not the labels A and B, determines the sign. -/
theorem lagSeconds_pos {massSolar tA tB : ℝ} (hm : 0 < massSolar) (ht : tA < tB) :
    0 < delay tA tB ∧ 0 < lagSeconds massSolar tA tB := by
  have hd : 0 < delay tA tB := mul_pos (sub_pos.mpr ht) observerLapse_pos
  exact ⟨hd, mul_pos hd (tg_pos hm)⟩

/-- On the selectable interval [145°, 179.9°], B sweeps the larger part of one turn. -/
theorem complementary_sweeps {d : ℝ} (hmin : 145 ≤ d) (hmax : d ≤ 1799 / 10) :
    0 < radians d ∧ radians d < radians (360 - d) ∧
    radians d + radians (360 - d) = 2 * Real.pi ∧
    radians (360 - d) - radians d = radians (360 - 2 * d) := by
  have hunit : 0 < Real.pi / 180 := div_pos Real.pi_pos (by norm_num)
  unfold radians
  refine ⟨mul_pos (by linarith) hunit, mul_lt_mul_of_pos_right (by linarith) hunit, ?_, ?_⟩
  · ring
  · ring

/-- Assume the mean-value form of dT/dφ = |b| on one branch, with decreasing impact.
Then chronology follows, and the clock-corrected secant lies between the endpoint impacts. -/
theorem fermat_secant {φA φB tA tB : ℝ} {impact : ℝ → ℝ} (hφ : φA < φB)
    (hpos : 0 < impact φB) (hdecr : StrictAntiOn impact (Set.Icc φA φB))
    (hfermat : ∃ ξ ∈ Set.Ioo φA φB, tB - tA = impact ξ * (φB - φA)) :
    tA < tB ∧ impact φB < delay tA tB / ((φB - φA) * observerLapse) ∧
    delay tA tB / ((φB - φA) * observerLapse) < impact φA := by
  obtain ⟨ξ, hξ, ht⟩ := hfermat
  have hi : ξ ∈ Set.Icc φA φB := ⟨hξ.1.le, hξ.2.le⟩
  have lower : impact φB < impact ξ := hdecr hi ⟨hφ.le, le_rfl⟩ hξ.2
  have upper : impact ξ < impact φA := hdecr ⟨le_rfl, hφ.le⟩ hi hξ.1
  have hstep := sub_pos.mpr hφ
  have heq : delay tA tB / ((φB - φA) * observerLapse) = impact ξ := by
    apply (div_eq_iff (mul_pos hstep observerLapse_pos).ne').mpr
    unfold delay
    rw [ht, mul_assoc]
  rw [heq]
  refine ⟨sub_pos.mp ?_, lower, upper⟩
  rw [ht]
  exact mul_pos (hpos.trans lower) hstep

/-- For HZ-001, bracket the endpoint impacts by the photon-sphere and grazing values.
The 20° sweep difference then gives the strict proper-delay bounds used by `one_flash`. -/
theorem hz001_delay_bounds {tA tB : ℝ} {impact : ℝ → ℝ}
    (hmin : 3 * Real.sqrt 3 ≤ impact (radians 190))
    (hmax : impact (radians 170) ≤ 6 / observerLapse)
    (hdecr : StrictAntiOn impact (Set.Icc (radians 170) (radians 190)))
    (hfermat : ∃ ξ ∈ Set.Ioo (radians 170) (radians 190),
      tB - tA = impact ξ * (radians 190 - radians 170)) :
    Real.pi * Real.sqrt 2 / 3 < delay tA tB ∧ delay tA tB < 2 * Real.pi / 3 := by
  have hgap : radians 190 - radians 170 = Real.pi / 9 := by unfold radians; ring
  have hstep : 0 < radians 190 - radians 170 := by
    rw [hgap]
    exact div_pos Real.pi_pos (by norm_num)
  have hpos : 0 < impact (radians 190) :=
    lt_of_lt_of_le (mul_pos (by norm_num) (Real.sqrt_pos.mpr (by norm_num))) hmin
  obtain ⟨_, hl, hu⟩ := fermat_secant (sub_pos.mp hstep) hpos hdecr hfermat
  have hden := mul_pos hstep observerLapse_pos
  have hr : Real.sqrt 3 * observerLapse = Real.sqrt 2 := by
    unfold observerLapse
    rw [← Real.sqrt_mul (by norm_num : (0 : ℝ) ≤ 3)]
    norm_num
  constructor
  · apply lt_of_eq_of_lt _ ((lt_div_iff₀ hden).mp (lt_of_le_of_lt hmin hl))
    rw [hgap, ← hr]
    ring
  · calc
      delay tA tB < 6 / observerLapse * ((radians 190 - radians 170) * observerLapse) :=
        (div_lt_iff₀ hden).mp (lt_of_lt_of_le hu hmax)
      _ = (6 / observerLapse * observerLapse) * (Real.pi / 9) := by rw [hgap]; ring
      _ = 2 * Real.pi / 3 := by rw [div_mul_cancel₀ _ observerLapse_pos.ne']; ring

end Horizon.Echoes
