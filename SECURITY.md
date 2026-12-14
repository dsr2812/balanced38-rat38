# Security policy

`rat38` 0.1.x is a 0.x research preview. It is not a cryptographic library and
makes no constant-time or side-channel claim.

## Reporting

Report a suspected vulnerability privately to the maintainer rather than in a
public issue. Include the version, a minimal value, the exact command and the
observed result. We will acknowledge and investigate; no bounty is offered.

## Scope

- Arithmetic correctness and refusal behaviour.
- Panics, allocation failures, or a silent wrap.
- A dependency or packaging defect.
- Claims that the code is something it is not (for example, a Lean refinement
  or a proof of primality).

The Lean `Rat38` lane is a model, not a refinement of this Rust code.
