# Contributing to `rat38`

`rat38` is the wide exact-rational lane of the BALANCED38 research family. It
is a 0.x research preview; the API may change. It is built on the published
`wide_b38` 0.2.0 and is **not** the published `balanced38` / `libb38` pair.
The Lean `Rat38` lane is a model, not a refinement of this Rust code.

## Welcome

- Exact-arithmetic tests: boundary values, refusals, gcd reduction, wide
  values, and independent `fractions.Fraction` comparisons.
- Documentation and reproducible receipts.
- Counterexamples to any stated property.

## Rules

- No normal dependency beyond `wide_b38`. The wide integer lane is the base.
- Do not claim a speed, demand or commercial advantage without measured
  evidence.
- Do not mix the Lean model with the Rust implementation in a claim.
- Any arithmetic change needs tests and a receipt: command, environment,
  result and the exact value.
- Keep the refusals intact: zero denominator, negative denominator, division
  by zero, non-canonical spelling.

## Security

Report vulnerabilities privately as described in `SECURITY.md`, not in a
public issue.

## Conduct

See `CODE_OF_CONDUCT.md`. Governance is in `GOVERNANCE.md`.
