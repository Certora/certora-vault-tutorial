# Phase 4 — property classes, per component

For each class: the property it produced, or why the component does not expose that surface.
Program-wide claims that several components stated were merged into the `protocol` component;
they are listed under `protocol` and referenced from the components that stated them.

Rounds: two drafting rounds per component; the third pass ("what did I miss?") added nothing, which
is the stop signal.

## deposits (process_deposit, process_deposit_exact)

| class | result |
|---|---|
| Value conservation | `deposit_mints_at_most_proportional_shares`; merged: `recorded_shares_equal_mint_supply`, `recorded_assets_backed_by_vault_token_account`, `recorded_assets_track_token_movement` (protocol) |
| Who absorbs a change in value over time | Deposit is a single step; the deposit-then-reward sequence is `reward_not_capturable_by_just_in_time_deposit` (vault_maintenance) |
| What going first is worth | merged: `deposit_rounding_loss_bounded` (protocol, the inflation attack) |
| Which way each division rounds | `deposit_mints_at_most_proportional_shares`, `deposit_shares_not_short_beyond_rounding`; round trip: `deposit_then_redeem_gives_no_profit` (redemption) |
| Empty state / first participant | `deposit_can_succeed` cases (b) empty vault and (c) zero shares with positive assets; `deposit_mints_at_most_proportional_shares` (1:1 on the empty vault) |
| Who the attacker is allowed to be | Deposits are open to anyone; no privileged effect. Signer: merged `user_fund_movements_require_signer` (protocol) |
| Fees, splits, intermediaries | No fee on this path (fee_deposits) |
| Lifecycle | The vault has no states (no pause, no close); the one state nothing leaves is covered by `deposit_can_succeed` (c) |
| What must not be blocked | `deposit_can_succeed` |
| How stale a value may be | Deposit prices against recorded assets that can lag the token balance: `reward_not_capturable_by_just_in_time_deposit` (vault_maintenance) |
| What a callee can do | The only callee is the SPL Token program, a trusted native program; no account it could rewrite is re-read |
| Two roles, one account | `deposit_rejects_vault_assets_account_as_source` |
| Who signed | merged: `user_fund_movements_require_signer` (protocol) |
| Who owns the account | merged: `vault_account_owned_by_program` (protocol) |
| Which account it is | merged: `handlers_accept_only_the_vaults_own_accounts` (protocol) |
| Where a PDA comes from | No property: the vault assets account and shares mint are checked against `create_program_address` with the bump stored in the vault. The derivation is a hash the prover does not interpret, and the stored bump is written by the trusted creator. The recorded-key equality is in `handlers_accept_only_the_vaults_own_accounts` |
| Which program a CPI calls | In `handlers_accept_only_the_vaults_own_accounts` (token program id) |
| Closing / resizing | No handler closes or resizes an account |
| Unchecked arithmetic | No property: every operation is `checked_*`, and `[profile.release]` sets `overflow-checks = true` |
| Undeclared accounts | No handler reads `remaining_accounts`; each takes a fixed list |

## fee_deposits (process_deposit_with_fee, process_deposit_with_fee_exact; vault_collect_fee)

| class | result |
|---|---|
| Value conservation | `fee_deposit_conserves_assets`, `fee_deposit_mints_for_net_assets_only`; merged protocol invariants as for deposits |
| Who absorbs a change in value over time | Single step; no deferred settlement |
| What going first is worth | merged: `deposit_rounding_loss_bounded` (protocol) |
| Which way each division rounds | `fee_never_exceeds_configured_rate` (not against the depositor), `fee_not_below_configured_rate` and `fee_charged_whenever_rate_is_set` (not against the fee recipient), `fee_deposit_mints_for_net_assets_only` |
| Empty state / first participant | `fee_deposit_mints_for_net_assets_only` (1:1 on the empty vault) |
| Who the attacker is allowed to be | Fee collection is the admin's; `process_collect_fee` is not in the build, so its authority check cannot be driven by a rule (reported as a coverage gap) |
| Fees, splits, intermediaries | `fee_deposit_total_cost_bounded`, `fee_deposit_conserves_assets`, the three fee-rate properties, `zero_fee_rate_matches_plain_deposit`, `collected_fee_paid_once` |
| Lifecycle | None (no states) |
| What must not be blocked | `fee_deposit_can_succeed` |
| How stale a value may be | Same exposure as deposits; stated once in vault_maintenance |
| What a callee can do | SPL Token only, as for deposits |
| Two roles, one account | Vault assets account as source: both handlers reject it, checked by `recorded_assets_track_token_movement` (protocol). Fee account as the depositor's own account: no property, because only the fee account's owner can authorise a transfer out of it, and that owner paying its fee to itself harms nobody |
| Who signed | merged: `user_fund_movements_require_signer` |
| Who owns the account | merged: `vault_account_owned_by_program` |
| Which account it is | merged: `handlers_accept_only_the_vaults_own_accounts` (includes the fee account) |
| Where a PDA comes from | No property: these handlers compare the passed accounts with the keys recorded in the vault and derive nothing |
| Which program a CPI calls | In `handlers_accept_only_the_vaults_own_accounts` |
| Closing / resizing | None |
| Unchecked arithmetic | None; a fee rate above 10000 bps is refused by `FeeBps::try_from`, and its violation would only make the subtraction fail |
| Undeclared accounts | None |

## redemption (process_redeem_shares)

| class | result |
|---|---|
| Value conservation | `redeem_pays_at_most_proportional_assets`, `redeem_burns_exactly_and_pays_the_redeemer`; merged protocol invariants |
| Who absorbs a change in value over time | Redemption settles in one step at the recorded price. A redeemer who exits before a reward is booked forgoes it; that is the redeemer's own choice (it can call update_reward first), so no property |
| What going first is worth | `deposit_then_redeem_gives_no_profit`; the reward case is in vault_maintenance |
| Which way each division rounds | `redeem_pays_at_most_proportional_assets`, `redeem_not_short_beyond_rounding`, `deposit_then_redeem_gives_no_profit` |
| Empty state / first participant | `redeem_can_exit` (the last holder's full exit); merged `no_assets_without_shares` (protocol) |
| Who the attacker is allowed to be | Open to any share holder; merged `user_fund_movements_require_signer` |
| Fees, splits, intermediaries | No fee on redemption |
| Lifecycle | None |
| What must not be blocked | `redeem_can_exit` |
| How stale a value may be | See "who absorbs" above |
| What a callee can do | SPL Token only |
| Two roles, one account | In `redeem_burns_exactly_and_pays_the_redeemer` (the vault assets account as the payout destination) |
| Who signed | merged: `user_fund_movements_require_signer` |
| Who owns the account | merged: `vault_account_owned_by_program` |
| Which account it is | merged: `handlers_accept_only_the_vaults_own_accounts` |
| Where a PDA comes from | No property: the shares mint is checked against `create_program_address` with the stored bump (see deposits); the vault assets account against the recorded key |
| Which program a CPI calls | In `handlers_accept_only_the_vaults_own_accounts` |
| Closing / resizing | None |
| Unchecked arithmetic | None (`checked_sub`) |
| Undeclared accounts | None |

## vault_maintenance (process_update_reward, process_slash)

| class | result |
|---|---|
| Value conservation | `update_reward_books_the_vault_balance`, `slash_removes_exactly_the_amount`; solvency after a slash is the shared invariant `vault_solvent` |
| Who absorbs a change in value over time | `reward_not_capturable_by_just_in_time_deposit` (who gets a reward that accrued before they deposited) |
| What going first is worth | `reward_not_capturable_by_just_in_time_deposit` |
| Which way each division rounds | Neither handler divides |
| Empty state / first participant | merged: `no_assets_without_shares` (protocol; update_reward on a vault with no shares) |
| Who the attacker is allowed to be | `slash_only_by_slash_admin`. update_reward is permissionless by design; what any caller can do with it is `update_reward_books_the_vault_balance` |
| Fees, splits, intermediaries | None |
| Lifecycle | None |
| What must not be blocked | No property for slash: it is a privileged action that is refused by design when it would break solvency, and nobody but the slash admin is affected. No property for update_reward: it fails only when the token balance is below the recorded assets, which `recorded_assets_backed_by_vault_token_account` excludes |
| How stale a value may be | `reward_not_capturable_by_just_in_time_deposit` |
| What a callee can do | update_reward makes no state-changing CPI; slash calls SPL Token only |
| Two roles, one account | Slash destination equal to the vault assets account: covered by `recorded_assets_track_token_movement` (protocol) and scoped out of `slash_removes_exactly_the_amount` by its own text |
| Who signed | `slash_only_by_slash_admin`; update_reward needs no signer by design |
| Who owns the account | merged: `vault_account_owned_by_program` |
| Which account it is | merged: `handlers_accept_only_the_vaults_own_accounts` |
| Where a PDA comes from | No property, as for deposits (slash checks the vault assets account against the stored-bump derivation) |
| Which program a CPI calls | In `handlers_accept_only_the_vaults_own_accounts` |
| Closing / resizing | None |
| Unchecked arithmetic | None |
| Undeclared accounts | None |

## protocol (merged program-wide properties)

`recorded_shares_equal_mint_supply`, `recorded_assets_backed_by_vault_token_account`,
`recorded_assets_track_token_movement`, `share_price_never_decreases`,
`deposit_rounding_loss_bounded`, `no_assets_without_shares`, `user_fund_movements_require_signer`,
`handlers_accept_only_the_vaults_own_accounts`, `vault_account_owned_by_program`.
Each was stated by two or more of deposits, fee_deposits, redemption and vault_maintenance and
names only handlers its members named.

## invariant_rules (shared invariants)

- `vault_solvent` (shares <= assets): adopted. Obvious to a reader (`Vault::is_solvent`,
  `del_token` re-checks it), and the rounding and no-dilution properties depend on it.
- Not adopted, with the reason:
  - "recorded shares equal the mint supply" and "recorded assets do not exceed the token balance":
    both relate the vault to token accounts, and at least one writer is expected not to preserve
    them (process_deposit_with_fee_exact mints without recording). A shared invariant whose step
    fails cannot be assumed, so both are `invariant`-sort properties of `protocol`, reported in
    their own right.
  - "zero shares implies zero assets": process_update_reward is expected not to preserve it; same
    treatment (`no_assets_without_shares`, protocol).
  - "fee_bps <= 10000": no instruction writes fee_bps and none creates the vault, so there is
    nothing to step; the code refuses a larger rate at every use, so no rule needs to assume it.

## Classes that produced no property for any component

- Lifecycle: the vault has no pause, close or mode switch.
- Closing and resizing an account: no handler does either.
- Arithmetic a release build does not check: all arithmetic is checked and overflow checks are on.
- The accounts the instruction does not declare: no handler uses remaining accounts.
- Where a PDA comes from: the derivation is a hash the prover does not interpret and the bump is
  stored by the trusted creator; the equality with the recorded key is checked instead.
- What a callee can do with the accounts it is given: the only callee is the SPL Token program.

## Corrections made after Phase 4

- Barrier after round 1, `redemption` / `redeem_not_short_beyond_rounding`: the text now says "from a
  vault with outstanding shares (shares_before > 0)". As first written, the floor formula
  `(paid + 1) * shares_before > amount * assets_before` is false at `shares_before = 0`, where the
  only successful redeem is of 0 shares for 0 assets, nothing is owed and nobody is short. The round-1
  rule on the unrestricted text came back VIOLATED exactly there (job
  2a8b1f8d7eab4400bb242c54b48def10: shares 0, assets 0, amount 0, paid 0). That is a degenerate point
  of the formula, not a case judged harmless and narrowed away: the property's claim, "the redeemer
  is not paid less than its shares are worth", has no shares to speak about there. The sibling
  property `deposit_shares_not_short_beyond_rounding` carried the same restriction from the start.
