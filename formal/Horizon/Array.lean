module

public import Mathlib.Analysis.SpecialFunctions.Trigonometric.Inverse

import Mathlib.Tactic.Ring

/-!
# OBSERVATORY and ORACLE: projected baselines and real-sky visibilities

These radio modes are separate from the numbered HZ-001 through HZ-015 experiments.
`crates/radio/src/array.rs` (`frame`, `track`, `visibility`) uses one jointly visible pair
per scan: the reversed baseline gives the conjugate, not a second independent datum.
The identities concern the noiseless finite Fourier sum, before `observe` adds noise.
They explain the reflection in `model.rs::Atlas::predict` without assuming exact interpolation.
`model.rs::render` normalizes the compact flux; `eht.rs::comparison` independently normalizes
measured and model amplitudes. No phase calibration of real EHT data enters the comparison.
-/

@[expose] public section

namespace Horizon.Baselines

/-- Earth-centred, Earth-fixed station coordinates in metres. -/
structure Station where
  x : ℝ
  y : ℝ
  z : ℝ

/-- East and north projections at Greenwich hour angle in hours and declination in radians. -/
noncomputable def project (hour dec : ℝ) (a : Station) : ℝ × ℝ :=
  let h := hour * (2 * Real.pi) / 24
  (a.x * Real.sin h + a.y * Real.cos h,
   a.x * (-Real.sin dec * Real.cos h) + a.y * (Real.sin dec * Real.sin h) +
     a.z * Real.cos dec)

/-- Directed baseline in Gλ. The GHz and Gλ factors of one billion cancel. -/
noncomputable def baseline (hour dec ghz : ℝ) (a b : Station) : ℝ × ℝ :=
  let first := project hour dec a
  let second := project hour dec b
  let scale := ghz / 299792458
  ((second.1 - first.1) * scale, (second.2 - first.2) * scale)

/-- Reflect both spatial frequencies through the origin. -/
noncomputable def reflect (uv : ℝ × ℝ) : ℝ × ℝ := (-uv.1, -uv.2)

theorem baseline_reverse (hour dec ghz : ℝ) (a b : Station) :
    baseline hour dec ghz b a = reflect (baseline hour dec ghz a b) := by
  apply Prod.ext <;> simp only [baseline, reflect] <;> ring

theorem baseline_frequency_scale (hour dec ghz k : ℝ) (a b : Station) :
    baseline hour dec (k * ghz) a b =
      (k * (baseline hour dec ghz a b).1, k * (baseline hour dec ghz a b).2) := by
  apply Prod.ext <;> simp only [baseline] <;> ring

/-- Pixel centre in radians (east right, north up) and real integrated flux in Jy. -/
structure Pixel where
  x : ℝ
  y : ℝ
  flux : ℝ

noncomputable def phase (uv : ℝ × ℝ) (p : Pixel) : ℝ :=
  -(2 * Real.pi * 10 ^ 9) * (uv.1 * p.x + uv.2 * p.y)

/-- Real and imaginary quadratures of the unnormalized forward DFT, in Jy. -/
noncomputable def visibility (uv : ℝ × ℝ) : List Pixel → ℝ × ℝ
  | [] => (0, 0)
  | p :: ps =>
    let tail := visibility uv ps
    (p.flux * Real.cos (phase uv p) + tail.1, p.flux * Real.sin (phase uv p) + tail.2)

noncomputable def conjugate (z : ℝ × ℝ) : ℝ × ℝ := (z.1, -z.2)

/-- No symmetry of the image, or even positivity of its real fluxes, is required. -/
theorem visibility_hermitian (uv : ℝ × ℝ) (ps : List Pixel) :
    visibility (reflect uv) ps = conjugate (visibility uv ps) := by
  induction ps with
  | nil => simp [visibility, conjugate]
  | cons p ps ih =>
    have hp : phase (reflect uv) p = -phase uv p := by
      simp only [phase, reflect]
      ring
    apply Prod.ext
    · simp only [visibility, ih, hp, Real.cos_neg, conjugate]
    · simp only [visibility, ih, hp, Real.sin_neg, conjugate]
      ring

theorem visibility_reverse (hour dec ghz : ℝ) (a b : Station) (ps : List Pixel) :
    visibility (baseline hour dec ghz b a) ps =
      conjugate (visibility (baseline hour dec ghz a b) ps) := by
  rw [baseline_reverse, visibility_hermitian]

noncomputable def totalFlux (ps : List Pixel) : ℝ := (ps.map Pixel.flux).sum

theorem visibility_zero (ps : List Pixel) : visibility (0, 0) ps = (totalFlux ps, 0) := by
  unfold totalFlux
  induction ps with
  | nil => simp [visibility]
  | cons p ps ih => simp [visibility, phase, ih]

/-- Dividing by the original nonzero total as in `render` gives a unit zero-spacing response. -/
theorem normalized_visibility_zero (ps : List Pixel) (h : totalFlux ps ≠ 0) :
    visibility (0, 0) (ps.map fun p ↦ { p with flux := p.flux / totalFlux ps }) = (1, 0) := by
  have scale (qs : List Pixel) (t : ℝ) :
      totalFlux (qs.map fun q ↦ { q with flux := q.flux / t }) = totalFlux qs / t := by
    unfold totalFlux
    induction qs with
    | nil => simp
    | cons q qs ih => simp only [List.map_cons, List.sum_cons, ih, add_div]
  rw [visibility_zero, scale, div_self h]

/-- Apply the count ratio and the shortest bin's amplitude sum to one series at a time. -/
noncomputable def normalizedBin (sum : ℝ) (count : ℕ) (shortSum : ℝ) (shortCount : ℕ) : ℝ :=
  sum * (((shortCount : ℝ) / count) / shortSum)

theorem normalized_front (sum : ℝ) (count : ℕ) (hs : sum ≠ 0) (hc : count ≠ 0) :
    normalizedBin sum count sum count = 1 := by
  have hn : (count : ℝ) ≠ 0 := Nat.cast_ne_zero.mpr hc
  rw [normalizedBin, div_self hn, one_div, mul_inv_cancel₀ hs]

end Horizon.Baselines
