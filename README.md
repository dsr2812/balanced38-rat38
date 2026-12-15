# `rat38` — wide exact rationals (research crate)

[![CI](https://github.com/dsr2812/balanced38-rat38/actions/workflows/ci.yml/badge.svg)](https://github.com/dsr2812/balanced38-rat38/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/rat38.svg)](https://crates.io/crates/rat38)
[![docs.rs](https://docs.rs/rat38/badge.svg)](https://docs.rs/rat38)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

`Rat38` is a reduced exact fraction `num / den` with `num` and `den` as native
`wide_b38::WideBalanced38` integers. The denominator is strictly positive;
zero is `0/1`; both operands are reduced by their gcd.

**Released 0.2.0** (15 December 2026), MIT, research preview (0.1.0 was the
initial release; 0.1.1 was a README-badge metadata patch, no code changes).
0.2.0 applies pre-cancelled/cross-cancelled reduction to
`checked_add`/`sub`/`mul`/`div` and reduced common-denominator comparison to
`checked_cmp`, over `wide_b38` 0.3.0; the public API and exactness contract
are unchanged. Not the published `balanced38` / `libb38` pair. The Lean
`Rat38` lane is a model, not a refinement of this Rust code.

## Contract

- `from_wides` / `from_i128`: denominator must be positive; zero is `0/1`.
- `from_digits`: strict little-endian digit door; a non-canonical spelling
  (for example a trailing zero) is refused, not trimmed.
- `checked_add/sub/mul/div/neg` and `checked_cmp`: exact; a zero denominator
  and division by zero are refused; no panic and no silent wrap.
- No normal dependency except `wide_b38`; `#![forbid(unsafe_code)]`.

## Text form and convenience

`Display`/`FromStr` use the compact `libb38` spelling for each part:
`"+1/+2"`, `"-3/+4"`, zero is `"0/+1"`. The parser is strict about each
part’s spelling and reduces the fraction to canonical form (`"+2/+4"` yields
`"+1/+2"`).

`Default` is zero; `checked_abs`, `checked_recip`, `is_integer`, `integer`
and `Hash` are provided. `checked_cmp` remains fallible, so `PartialOrd` is
the fallible comparison; there is no infallible `Ord`.

## Build and test

```sh
cargo test --locked --offline -p rat38
```

The differential driver `src/bin/rat38_diff.rs` speaks the same tab-separated
protocol as the 11 December prototype and is used by the independent Python
`Fraction` lane; it is test-only, not a public API.
