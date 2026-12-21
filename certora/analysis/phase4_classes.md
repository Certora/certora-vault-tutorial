# Phase 4: property classes, per component

For each class of `property-classes.md`: the property it produced, or one line on why the
component does not expose that surface. Properties that two or more components stated were
merged into the `protocol` component and are named there.

Rounds: round 1 drafted 28 properties. Round 2 removed two reframed duplicates
(`deposit_shares_proportional_rounded_down` and `redeem_pays_at_most_proportional_claim` are the
inequality of `no_dilution_except_slash`, term for term) and added two that round 1 missed
(`redeem_pays_proportional_claim_rounded_down`, `deposit_never_takes_more_than_offered`).
Round 3 added nothing.

## deposits (`process_deposit`, `process_deposit_exact`)

| Class | Result |
|---|---|
| Value conservation | `deposit_takes_exactly_what_it_credits`; `vault_consistent_with_token_accounts` (protocol) |
| Who absorbs a change in value over time | `reward_not_capturable_by_late_depositor` (reward_slash): a deposit prices shares on recorded assets, which lag the asset account's balance until the next sync |
| What going first is worth | `first_depositor_inflation_not_profitable` |
| Which way each division rounds | `no_dilution_except_slash` (protocol) for the vault's side; `depositor_rounding_loss_at_most_one_atom` (protocol) for the depositor's side |
| The empty state and the first participant | `deposit_possible_with_no_shares_outstanding` (protocol) |
| Who the attacker is allowed to be | No privileged action in this component. Adversarial rules use an unprivileged depositor |
| Fees, splits and intermediaries | No fee on this path |
| Lifecycle | The vault has no states, no pause and no close: nothing to connect |
| What must not be blocked | `deposit_possible_with_no_shares_outstanding` (protocol) |
| How stale a value may be | Same surface as "who absorbs a change in value": `reward_not_capturable_by_late_depositor` |
| What a callee can do with the accounts | The only callee is the SPL Token program, which is trusted to behave as specified; the vault account is written before the CPIs and not read again after them |
| Two roles, one account | `vault_asset_account_not_usable_as_user_account` (protocol) |
| Who signed | `user_operations_require_signature` (protocol) |
| Who owns the account | `vault_account_owned_by_program` (protocol). Token accounts and mints are not deserialized by the program; only their keys are compared |
| Which account it is | `accounts_match_vault_record` (protocol) |
| Where a PDA comes from | No property: the derivation is `create_program_address`, a syscall the prover leaves unconstrained (cryptography is excluded by `reference/properties.md`). The identity of both PDAs is covered by key equality in `accounts_match_vault_record` |
| Which program a CPI calls | `token_cpi_targets_spl_token_program` (protocol) |
| Closing and resizing | No handler closes or resizes an account |
| Arithmetic a release build does not check | `overflow-checks = true` in `[profile.release]`, and every operation on totals is `checked_*`: an overflow fails the transaction. No property |
| Accounts the instruction does not declare | Handlers read a fixed number of accounts by position and ignore the rest; no `remaining_accounts` |

## fee_deposits (`process_deposit_with_fee`, `process_deposit_with_fee_exact`)

| Class | Result |
|---|---|
| Value conservation | `fee_deposit_takes_exactly_what_it_credits`; `vault_consistent_with_token_accounts` (protocol) |
| Who absorbs a change in value over time | Same surface as deposits; stated once, at `process_deposit`, in `reward_not_capturable_by_late_depositor` |
| What going first is worth | Same sequence as deposits; `first_depositor_inflation_not_profitable` states it for the fee-less handlers, and `depositor_rounding_loss_at_most_one_atom` (protocol) bounds the victim's loss at all four |
| Which way each division rounds | `fee_never_exceeds_configured_rate` (depositor's side), `fee_not_undercharged` (fee recipient's side), `no_dilution_except_slash` (protocol) |
| The empty state and the first participant | `deposit_possible_with_no_shares_outstanding` (protocol) |
| Who the attacker is allowed to be | The fee rate and the fee account are set by whoever initialized the vault, a trusted party; no handler changes them |
| Fees, splits and intermediaries | `fee_deposit_takes_exactly_what_it_credits` (sum of the parts equals what was paid), `nonzero_fee_rate_charges_nonzero_fee` (a fee cannot be skipped), `zero_fee_rate_matches_feeless_deposit`, `deposit_never_takes_more_than_offered` (protocol) |
| Lifecycle | None, as for deposits |
| What must not be blocked | `fee_computation_never_blocks_valid_deposit`; `deposit_possible_with_no_shares_outstanding` (protocol) |
| How stale a value may be | The fee rate is read from the vault account in the same instruction; not stale |
| What a callee can do with the accounts | As for deposits |
| Two roles, one account | `vault_asset_account_not_usable_as_user_account` (protocol). Depositor's account equal to the fee account only pays the fee to the depositor's own account, which the vault's initializer would have had to configure |
| Who signed | `user_operations_require_signature` (protocol) |
| Who owns the account | `vault_account_owned_by_program` (protocol) |
| Which account it is | `accounts_match_vault_record` (protocol), which includes the fee token account |
| Where a PDA comes from | No property, for the reason given under deposits. These two handlers do not re-derive the PDAs at all and rely on key equality |
| Which program a CPI calls | `token_cpi_targets_spl_token_program` (protocol) |
| Closing and resizing | None |
| Arithmetic a release build does not check | Checked arithmetic and `overflow-checks = true`. No property |
| Accounts the instruction does not declare | None |

## redemption (`process_redeem_shares`)

| Class | Result |
|---|---|
| Value conservation | `redeem_pays_exactly_what_it_records`; `vault_consistent_with_token_accounts` (protocol); `vault_solvent` (shared invariant) |
| Who absorbs a change in value over time | A redemption pays at recorded assets, so a holder who redeems before a sync leaves the unrecorded reward to the others: no one else is harmed, no property. A holder who redeems before a slash leaves the loss to the others: the order of the two is decided off chain, and the README states no intended attribution, so no property is stated |
| What going first is worth | `deposit_then_redeem_returns_no_more_than_deposited` |
| Which way each division rounds | `no_dilution_except_slash` (protocol) for the vault's side; `redeem_pays_proportional_claim_rounded_down` for the redeemer's side |
| The empty state and the first participant | Redeeming the last shares is covered by `vault_solvent` and `no_dilution_except_slash`; the state it leaves (no shares) is the subject of `deposit_possible_with_no_shares_outstanding` (protocol) |
| Who the attacker is allowed to be | No privileged action |
| Fees, splits and intermediaries | No fee on redemption |
| Lifecycle | None |
| What must not be blocked | `share_holder_can_redeem` |
| How stale a value may be | Covered under "who absorbs a change in value" |
| What a callee can do with the accounts | As for deposits |
| Two roles, one account | `vault_asset_account_not_usable_as_user_account` (protocol) |
| Who signed | `user_operations_require_signature` (protocol). That the signer controls the share account burned is the token program's check, not the program's |
| Who owns the account | `vault_account_owned_by_program` (protocol) |
| Which account it is | `accounts_match_vault_record` (protocol) |
| Where a PDA comes from | No property, as above |
| Which program a CPI calls | `token_cpi_targets_spl_token_program` (protocol) |
| Closing and resizing | None |
| Arithmetic a release build does not check | Checked. No property |
| Accounts the instruction does not declare | None |

## reward_slash (`process_update_reward`, `process_slash`)

| Class | Result |
|---|---|
| Value conservation | `slash_moves_exactly_the_recorded_amount`, `reward_sync_sets_assets_to_account_balance`, `vault_consistent_with_token_accounts` (protocol), `vault_solvent` (shared invariant) |
| Who absorbs a change in value over time | `reward_not_capturable_by_late_depositor` |
| What going first is worth | Same sequence: `reward_not_capturable_by_late_depositor` |
| Which way each division rounds | Neither handler divides |
| The empty state and the first participant | `deposit_possible_with_no_shares_outstanding` (protocol): a sync on a vault with no shares is what produces the state |
| Who the attacker is allowed to be | `only_slash_admin_can_slash`. The reward sync is permissionless by design (comment in `process_update_reward`) |
| Fees, splits and intermediaries | None |
| Lifecycle | None |
| What must not be blocked | A sync fails only when the asset account holds less than recorded assets, which `vault_consistent_with_token_accounts` rules out. No separate property |
| How stale a value may be | The sync reads the balance in the same instruction. What staleness costs between syncs is `reward_not_capturable_by_late_depositor` |
| What a callee can do with the accounts | As for deposits |
| Two roles, one account | A slash whose destination is the vault's own asset account moves nothing and lowers recorded assets, which the next sync restores: no one is harmed, no property |
| Who signed | `only_slash_admin_can_slash` |
| Who owns the account | `vault_account_owned_by_program` (protocol) |
| Which account it is | `accounts_match_vault_record` (protocol); `reward_and_slash_leave_shares_unchanged` |
| Where a PDA comes from | No property, as above |
| Which program a CPI calls | `token_cpi_targets_spl_token_program` (protocol), at `process_slash`. The sync makes no token-program call that moves value |
| Closing and resizing | None |
| Arithmetic a release build does not check | Checked. No property |
| Accounts the instruction does not declare | None |

## protocol

The properties two or more components stated, each kept once over every handler its members
named: `vault_consistent_with_token_accounts`, `no_dilution_except_slash`,
`accounts_match_vault_record`, `user_operations_require_signature`,
`vault_account_owned_by_program`, `token_cpi_targets_spl_token_program`,
`vault_asset_account_not_usable_as_user_account`, `depositor_rounding_loss_at_most_one_atom`,
`deposit_possible_with_no_shares_outstanding`, `deposit_never_takes_more_than_offered`.

## invariant_rules (shared invariants)

Chosen: `vault_solvent` (shares <= assets). One account's fields, written by every handler but
`process_deposit_with_fee_exact`, and the other properties lean on it: it keeps the conversions
away from a zero divisor whenever shares are outstanding and fixes the direction each of them
rounds.

There is no base case to prove at a handler: no instruction creates a `Vault` (`CreateVault` is
named in the instruction enum and not implemented). The base case is stated over `Vault::new()`,
the program's own constructor, and that the vault a real initializer writes is solvent is an
assumption about that initializer.

Considered and not made shared invariants:

- `vault.shares == supply of the share mint` and `vault.assets <= balance of the asset account`.
  Expected not to be inductive at every writer (`process_deposit_with_fee_exact` mints shares and
  moves assets without writing the vault), and a shared invariant may not have a failing step. It
  is reported in its own right as `vault_consistent_with_token_accounts` (protocol), and nothing
  assumes it.
- `fee_bps <= 10000`. No handler writes it and no instruction creates the vault, so there is
  neither a step nor a base case; and no rule needs to assume it, because the fee handlers reject
  a larger rate themselves.
- `assets_mint != shares_mint`. Checked on every load of the vault (`Vault::validate`), so a rule
  never needs to assume it.
- `shares == 0 implies assets == 0`. Not maintained: a reward sync on a vault with no shares
  breaks it. That state is the subject of `deposit_possible_with_no_shares_outstanding`.

## Not in the build

`process_collect_fee` is not compiled (see `application.json`), so the classes were not worked
for it. Its questions (who may collect, does the collected amount equal the accrued fee, can it
be collected twice) have no handler to be checked at. `Vault.fee_amount` is never written by any
compiled handler.
