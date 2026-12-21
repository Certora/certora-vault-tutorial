# fee_deposits: commentary (round 1 draft, not yet proved)

Module: `programs/vault/src/certora/specs/fee_deposits.rs`.

## What each rule drives

| Rule | Drives |
|---|---|
| `fee_deposit_takes_exactly_what_it_credits_process_deposit_with_fee` | `crate::processor::process_deposit_with_fee` |
| `fee_deposit_takes_exactly_what_it_credits_process_deposit_with_fee_exact` | `crate::processor::process_deposit_with_fee_exact` |
| `fee_never_exceeds_configured_rate_process_deposit_with_fee`, `..._exact` | the same two handlers |
| `fee_not_undercharged_process_deposit_with_fee`, `..._exact` | the same two handlers |
| `nonzero_fee_rate_charges_nonzero_fee_process_deposit_with_fee`, `..._exact` | the same two handlers |
| `zero_fee_rate_matches_feeless_deposit` | `crate::operations::vault_deposit_assets_with_fee` against `vault_deposit_assets` |
| `zero_fee_rate_matches_feeless_deposit_exact` | `crate::operations::vault_deposit_assets_with_fee_exact` against `vault_deposit_assets_exact` |
| `fee_computation_never_blocks_valid_deposit` | `crate::utils::math::FeeBps::try_from` and `FeeBps::apply` |
| `fee_deposit_can_succeed_process_deposit_with_fee`, `..._exact` | the two handlers (reachability probes) |

## Assumptions

- `fee_deposit_takes_exactly_what_it_credits_*`, `fee_never_exceeds_configured_rate_*`: none.
- `fee_not_undercharged_*`, `nonzero_fee_rate_charges_nonzero_fee_*`: the fee account's key
  differs from the depositor's asset account's and from the vault asset account's. Why: the fee
  is read as what arrived in the fee account. If the depositor's account is the fee account, the
  stand-in's self-transfer moves nothing (the fee recipient paying themselves); if the fee
  account is the vault's asset account, a configuration only the vault's initializer can make,
  the amount read is not the fee alone. Not covered: those two configurations.
- `zero_fee_rate_matches_feeless_deposit*`: the vault's `fee_bps` is zero, which is the
  property's own precondition.
- `fee_computation_never_blocks_valid_deposit`: the rate is at most 10000 basis points, the
  property's own precondition. `FeeBps::try_from` enforces it with a guard that panics in the
  verification build.
- `fee_deposit_can_succeed_*`: a positive amount and a non-zero rate.

## The fee, read from token movements

The fee is the increase of the fee account's balance and the credit is the increase of the
vault asset account's balance, so the rate properties are about what the handler moved, not
about the `VaultEffect` its accounting function returned. Everything the depositor paid is
`credited + fee`.

## What the rules do not establish

See `partial` in the status file. No error probe stands beside
`fee_computation_never_blocks_valid_deposit`: a `FeeBps` above 100% cannot be built (the field
is private and `try_from` refuses it), so there is no input on which `apply` returns an error to
probe with.

## Token model

As in `deposits.commentary.md`.

## Summaries

None.

## Requests to the barrier

None.
