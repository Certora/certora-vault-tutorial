# reward_slash: commentary (round 1 draft, not yet proved)

Module: `programs/vault/src/certora/specs/reward_slash.rs`.

## What each rule drives

| Rule | Drives |
|---|---|
| `only_slash_admin_can_slash` | `crate::processor::process_slash` |
| `slash_moves_exactly_the_recorded_amount` | `crate::processor::process_slash` |
| `reward_and_slash_leave_shares_unchanged_process_update_reward` | `crate::processor::process_update_reward` |
| `reward_and_slash_leave_shares_unchanged_process_slash` | `crate::processor::process_slash` |
| `reward_sync_sets_assets_to_account_balance` | `crate::processor::process_update_reward` |
| `reward_not_capturable_by_late_depositor` | `crate::operations::vault_deposit_assets`, `vault_update_reward`, `vault_redeem_shares` |

## Assumptions

- The five handler rules: none.
- `reward_not_capturable_by_late_depositor`: `vault_solvent` on the pre-state, the shared
  invariant (`invariant_rules::vault_solvent_base_new` and the seven `vault_solvent_step_*`
  rules). The pending reward reaches the vault as `vault_update_reward(vault, recorded assets +
  pending reward)`, the value `process_update_reward` passes when the asset account holds
  recorded assets plus the reward.

## Notes for the judge

- `only_slash_admin_can_slash` reads the recorded slash admin before the call; no handler writes
  that field.
- `slash_moves_exactly_the_recorded_amount` makes no assumption that the destination differs
  from the vault's asset account. With equal keys the stand-in moves nothing while recorded
  assets go down, so the rule is expected to say something about that case.

## What the rules do not establish

`reward_not_capturable_by_late_depositor` is driven on the accounting functions (see `partial`).

## Token model

As in `deposits.commentary.md`.

## Summaries

None.

## Requests to the barrier

None.
