# invariant_rules: commentary (round 1 draft, not yet proved)

Module: `programs/vault/src/certora/specs/invariant_rules.rs`. Predicate: `vault_solvent` in
`specs/invariants.rs`.

## What each rule drives

| Rule | Drives |
|---|---|
| `vault_solvent_base_new` | `crate::state::Vault::new`, the program's only constructor |
| `vault_solvent_step_process_deposit` | `crate::processor::process_deposit` |
| `vault_solvent_step_process_deposit_exact` | `crate::processor::process_deposit_exact` |
| `vault_solvent_step_process_deposit_with_fee` | `crate::processor::process_deposit_with_fee` |
| `vault_solvent_step_process_deposit_with_fee_exact` | `crate::processor::process_deposit_with_fee_exact` |
| `vault_solvent_step_process_redeem_shares` | `crate::processor::process_redeem_shares` |
| `vault_solvent_step_process_update_reward` | `crate::processor::process_update_reward` |
| `vault_solvent_step_process_slash` | `crate::processor::process_slash` |
| `math_standin_mul_div_floor_matches_native` | `crate::utils::math::math_native::mul_div_floor` against `math_certora::mul_div_floor` |
| `math_standin_mul_div_ceil_matches_native` | `crate::utils::math::math_native::mul_div_ceil` against `math_certora::mul_div_ceil` |

The writers of `Vault::shares` and `Vault::assets`, followed up to the handlers, are listed on the
predicate. Every handler in the build has a step, including `process_deposit_with_fee_exact`,
which writes neither field.

## Assumptions

- Each step assumes `vault_solvent` on the vault the handler is given, and nothing else. No
  account shape is assumed: a handler run on an account too short to hold a `Vault` panics in the
  program's own `bytemuck::from_bytes`, and the predicate reads the account the same way.
- The base case has no "before". It is not a handler, because no instruction creates a `Vault`
  (`CreateVault` is named in the instruction enum and not implemented). That the vault a real
  initializer writes is solvent is assumed, not proved; this is recorded as the property's
  `partial`.

## The two `math_standin_*` rules

They support no single property. Under the `certora` feature the program computes
`mul_div_floor` and `mul_div_ceil` with `math_certora` (one `NativeInt::muldiv`), not with the
shipped `math_native` (u128 `checked_mul` and division). Every rule in every component runs on
the former. These two rules check that the two versions return the same result on every input,
after the source edit recorded in `certora/analysis/source_edits.json` made them agree on a zero
divisor. If either fails or times out, every verdict in the run that passes through a conversion
is a verdict about the stand-in arithmetic only, and the report must say so.

## Summaries

None.

## Token model

`process_*` handlers reach the token stand-ins in `specs/invariants/token_mocks.rs`. The
invariant reads only the vault record, so the steps do not depend on what the stand-ins compute,
only on their not failing.
