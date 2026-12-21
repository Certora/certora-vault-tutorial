# protocol: commentary (round 1 draft, not yet proved)

Module: `programs/vault/src/certora/specs/protocol.rs`. Each property is one macro, instantiated
once per handler it names; the rule's name ends in the handler's name, and that handler is what
the rule drives (`crate::processor::<handler>`). `accounts_match_vault_record` has one rule per
handler and role, so a failure names the role. The `try_*` helpers only pick an arbitrary amount
and call the handler.

## Rules per property

| Property | Rules | Handlers |
|---|---|---|
| `vault_consistent_with_token_accounts` | 7 | all seven |
| `no_dilution_except_slash` | 6 | all but `process_slash` |
| `accounts_match_vault_record` | 20 | all seven, by role |
| `user_operations_require_signature` | 5 | the four deposits, `process_redeem_shares` |
| `vault_account_owned_by_program` | 7 | all seven |
| `token_cpi_targets_spl_token_program` | 6 | all but `process_update_reward` |
| `vault_asset_account_not_usable_as_user_account` | 5 | the four deposits, `process_redeem_shares` |
| `depositor_rounding_loss_at_most_one_atom` | 4 | the four deposits |
| `deposit_possible_with_no_shares_outstanding` | 13 | the four deposits (three probes each), `process_update_reward` |
| `deposit_never_takes_more_than_offered` | 4 | the four deposits |

## Assumptions

- `vault_consistent_with_token_accounts_*`: the property's own precondition on the pre-state
  (recorded assets at most the asset account's balance; recorded shares equal to the supply where
  the handler is given the mint). This is not a shared invariant and nothing else assumes it.
- `deposit_possible_with_no_shares_outstanding_*`: zero recorded shares, and zero or positive
  recorded assets as each probe's name says. The `_control_` rules carry the assumptions of the
  `_synced_` probes with no call.
- Every other rule: none. In particular `no_dilution_except_slash_*` does not assume solvency.

## Notes for the judge

- The rejection properties are stated success-implies (`succeeds_only_if!`): the loader's guards
  panic in the verification build (`utils/guards.rs` under the `certora` feature), so an
  `is_err()` assertion would be vacuous. The condition is evaluated before the call.
- `depositor_rounding_loss_at_most_one_atom_*` values the shares with the program's own
  `Vault::convert_shares_to_assets` on the post-state. The tolerance of one atom is the README's
  ("limits rounding to 1 atom").
- `deposit_possible_with_no_shares_outstanding`: a `_synced_` probe that is unreachable beside
  a reached `_control_` and a reached `_state_reached_by_reward_sync` is an availability
  finding, to be recorded as an expected failure only after reading the result.
- `vault_account_owned_by_program_*`: the loader's comment says "owned by vault program" and
  the code checks no owner. The rule is strict; what the verdict is worth is the report's
  question.

## Token model

As in `deposits.commentary.md`.

## Summaries

None.

## Requests to the barrier

None.
