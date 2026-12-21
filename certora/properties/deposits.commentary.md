# deposits: commentary (round 1 draft, not yet proved)

Module: `programs/vault/src/certora/specs/deposits.rs`.

## What each rule drives

| Rule | Drives |
|---|---|
| `deposit_takes_exactly_what_it_credits_process_deposit` | `crate::processor::process_deposit` |
| `deposit_takes_exactly_what_it_credits_process_deposit_exact` | `crate::processor::process_deposit_exact` |
| `deposit_takes_exactly_what_it_credits_process_deposit_distinct_accounts` | `crate::processor::process_deposit` |
| `first_depositor_inflation_not_profitable_deposit` | `crate::operations::vault_deposit_assets`, `vault_update_reward`, `vault_redeem_shares` |
| `first_depositor_inflation_not_profitable_deposit_exact` | `crate::operations::vault_deposit_assets_exact`, `vault_update_reward`, `vault_redeem_shares` |

## Assumptions

- `deposit_takes_exactly_what_it_credits_*`: none. The strict rule at `process_deposit` includes
  the case where the depositor's asset account has the vault asset account's key, which that
  handler does not refuse (the check is commented out in the source). The
  `_distinct_accounts` rule is an additional rule, not a replacement: it assumes the two keys
  differ and says what remains true with that one case set aside. If the strict rule is violated
  only through that case, the two verdicts together say so.
- `first_depositor_inflation_not_profitable_*`: the vault starts with zero shares and zero
  assets, which is what "first depositor" means. The attacker's donation reaches the vault as
  `vault_update_reward(vault, recorded assets + donation)`, the value `process_update_reward`
  passes when the asset account's balance is recorded assets plus the donation.

## What the rules do not establish

`first_depositor_inflation_not_profitable` is driven on the accounting functions, not on the four
handlers (see `partial` in the status file).

## Token model

Balances and supply are read with `cvlr_solana::token` getters, the same functions the
stand-ins in `specs/invariants/token_mocks.rs` write through. The stand-ins move amounts and
check no authority, owner, mint or frozen state; a transfer whose source and destination have
the same key moves nothing; a transfer from a source that holds too little is dropped from the
analysis instead of failing. Two nondet accounts can carry the same key while holding separate
data, which the Solana runtime never produces.

## Summaries

None.

## Requests to the barrier

None.
