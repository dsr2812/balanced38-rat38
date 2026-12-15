# Changelog

## 0.3.0 — 15 December 2026

- **Breaking:** `RatError` gains the named variant `NoRationalRoot` (returned
  by `checked_sqrt` for negative or non-square values); exhaustive matches
  must add the arm. The enum is not `#[non_exhaustive]`.
- New `checked_pow(exponent: i32)`: exact binary exponentiation; `0^0 = 1/1`;
  a negative exponent takes the reciprocal first (zero to a negative power is
  refused with `DivisionByZero`) and is a runtime extension beyond the Lean
  `Nat` power model.
- New `checked_floor`, `checked_ceil`, `checked_trunc` returning
  `Result<WideBalanced38, RatError>` (Euclidean quotient; total on the
  rationals apart from wide limits/allocation).
- New `checked_sqrt`: exact nonnegative rational square root; zero maps to
  zero; negative or non-square values are refused with `NoRationalRoot`; no
  approximation.
- Built on `wide_b38` 0.3.0; no new dependency; existing operations and
  refusals are unchanged. 26 unit + 6 integration + 1 doctest (33 tests).

## 0.2.0 — 15 December 2026

- Pre-cancelled `checked_add` / `checked_sub`: remove the denominator gcd
  before combining numerators; the remaining common factor divides that gcd.
- Cross-cancelled `checked_mul` / `checked_div`: divide out shared
  numerator/denominator factors before multiplying; results stay reduced,
  with zero and division-by-zero behaviour unchanged.
- `checked_cmp` uses the common denominator factor (or compares numerators
  directly when denominators are equal) instead of full cross-products.
- `from_wides` returns `0/1` for zero and handles a unit numerator without a
  gcd call.
- Built on `wide_b38` 0.3.0 (`try_gcd` and fast division/multiplication
  paths); exact results and refusals are unchanged. 23 unit + 4 integration +
  1 doctest (28 tests).

## 0.1.1 — 14 December 2026

- README badges: CI, crates.io, docs.rs, MIT. No code changes.

## 0.1.0 — 14 December 2026

- Wide exact rationals over `wide_b38` 0.2.0: `Rat38 { num, den }`,
  positive gcd-reduced denominator, zero `0/1`.
- Strict digit door, strict compact text form, `Default`, `Hash`,
  `checked_abs`, `checked_recip`, `is_integer`, `integer`.
- 18 unit + 4 integration + 1 doctest; independent Python `Fraction` lane
  19,420/0.
- Research preview; the Lean `Rat38` lane is a model, not a refinement.
