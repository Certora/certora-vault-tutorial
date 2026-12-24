# Vault program: formal verification report

> This report describes the vault before F1 and F2 were fixed. See [fix-verification.md](fix-verification.md) for the current state. `certora/harness.patch` now applies to the fixed code. The harness for the original code, with `findings_replay.rs`, is in commit 2822f98.

**User funds are at risk in the vault as written.** Two high-severity issues let an ordinary user end up with another user's deposit: `deposit_with_fee_exact` never records the deposit (F1), and the first depositor can inflate the share price (F2).

The Certora Solana Prover checked 125 rules: 95 verified and 30 violated. Every violated rule is explained by a finding below. The rules cover 73 properties: 6 hold in full, 31 hold for the part that could be checked, 26 are violated and 10 were skipped.

| # | Finding | Severity | Who can trigger it |
|---|---|---|---|
| F1 | Shares bought with deposit_with_fee_exact are never recorded, and the deposit goes to other holders | high | anyone |
| F2 | First-depositor inflation attack on plain deposits | high | anyone |
| F3 | A donation to a vault with no shares blocks all booked deposits | medium | anyone |
| F4 | A just-in-time deposit takes rewards earned by others | medium | anyone |
| F5 | A holder can redeem ahead of a slash and leave the loss to the others | medium | anyone |
| F6 | Plain deposits skip the configured fee | medium | anyone |
| F7 | deposit_exact rounds the price down, against existing holders | low | anyone |
| F8 | A configured fee can round to zero, and deposit_with_fee_exact charges less than deposit_with_fee | low | anyone |
| F9 | deposit_with_fee_exact accepts deposits that buy nothing | informational | only the caller loses |
| F10 | No handler checks that the vault account belongs to the program | informational | anyone |
| F11 | Slash and deposit accept the vault's own token account on the other side | informational | a trusted party |
| F12 | Vault settings are not validated: a 100% fee blocks fee deposits, and the fee account may be the vault account | informational | a trusted party |
| F13 | Latent: update_reward would count pending fees as rewards | informational | a trusted party |
| F14 | Slash does not check that the mint passed is the vault's asset mint | informational | a trusted party |

F1 to F4 and F7 were also reproduced by running the unmodified program code (`programs/vault/tests/findings_replay.rs`).

## What the results do not cover

- The token helpers in spl_token_utils.rs are empty: they move no tokens, and the balance reader returns 0. In the build as written, update_reward fails on any vault with assets. All token results below are about a model of the token program.
- The crate has no entrypoint, no instruction that creates a vault, and process_collect_fee is not compiled (it is missing from processor/mod.rs). None of this could be verified.
- No deposit takes a minimum number of shares and redeem takes no minimum payout. The exact deposits do bound what the user pays.
- The PDA checks on the vault accounts are made by some handlers and skipped by others: redeem, update_reward and both fee deposits skip them, and slash checks only the PDA and not the stored key.
- Nothing in the program checks the mint, owner, delegate or freeze authority of the vault token account and the shares mint. Whoever creates the vault has to get them right.
- PDA derivation is not modelled, so no rule shows that a PDA check works.
- Token transfers assume the token program behaves as specified. Delegates are not modelled, nor are token extensions such as transfer fees.
- The backing rules assume that vault creation sets the vault token account up correctly.
- Under the `certora` feature the program's `require!` macros stop the path instead of returning an error. A rule therefore shows what is true after a success, not which error a rejection returns.
- Destructors (`Rc::drop_slow`, `drop_in_place`) are treated as external calls.
- Loops are unrolled twice (`loop_iter` 2), and `optimistic_loop` was not used, so a loop that runs longer fails its rule instead of being skipped.

## Findings anyone can trigger

### F1. Shares bought with deposit_with_fee_exact are never recorded, and the deposit goes to other holders

**Severity:** high

vault_deposit_assets_with_fee_exact computes the shares and assets but never calls mint_shares or add_token. The user pays and receives share tokens, while Vault.shares and Vault.assets stay unchanged. The next update_reward, which needs no signer, books the deposit as reward for the recorded shares. The recorded holders can then redeem it, after which the depositor's redemption fails. A first depositor cannot redeem at all.

**Evidence.** Prover: shares 4, assets 6; deposit_with_fee_exact(5) takes 4 atoms; update_reward; the holder of the 4 recorded shares redeems 10 instead of 6. Native replay: 1000/1000, a 500 deposit, the earlier holders leave with 1500, the depositor's redemption errors.

**Who acts.** Depositor and earlier holder, both ordinary users; update_reward has no signer.

**Fix.** Call vault.mint_shares(shares_to_user) and vault.add_token(assets_to_vault), as vault_deposit_assets_exact does.

**Rules.** `rule_deposit_with_fee_exact_books_what_moved`, `rule_shares_bought_with_fee_exact_redeemable`, `rule_fee_exact_deposit_not_claimable_by_others`, `rule_zero_fee_equivalent_exact`, `rule_backed_deposit_with_fee_exact`, `rule_mints_at_most_assets_deposit_with_fee_exact`

### F2. First-depositor inflation attack on plain deposits

**Severity:** high

An attacker deposits a little into an empty vault, donates tokens to the vault account and calls update_reward. The next plain deposit takes the victim's full amount but rounds their shares down, and the attacker redeems part of it. There is no minimum-shares argument with which the victim could refuse.

**Evidence.** Prover: empty vault, seed 2, donation 10, victim deposits 8 and gets 1 share worth 6; the attacker spends 12 and redeems 13. Native replay: the attacker spends 1,000,001 and gets 1,500,000 from a victim deposit of 2,000,000.

**Who acts.** Attacker and victim, both ordinary users.

**Fix.** Add a min_shares argument to every deposit, and virtual shares/assets or a locked minimum deposit at creation. The exact variants passed the same attack rule.

**Rules.** `rule_inflation_no_profit_deposit`

### F3. [Availability] A donation to a vault with no shares blocks all booked deposits

**Severity:** medium

With shares = 0 and assets > 0 the share price is computed as 0 shares per asset, so every deposit computes 0 shares and is refused. Anyone reaches the state by sending 1 atom to an unused or fully exited vault and calling update_reward. Only the slash admin can undo it, by slashing the donated assets.

**Evidence.** Prover: with shares 0 and assets > 0 no plain deposit succeeds (unreachable probe; its control and the path into the state are both reachable). Native replay: deposit, deposit_exact and deposit_with_fee all fail after a 1-atom donation; a slash of 1 atom restores the vault.

**Who acts.** Any token holder; update_reward has no signer.

**Fix.** Price deposits 1:1 whenever shares = 0, or use virtual shares.

**Rules.** `rule_deposit_earns_shares_when_no_shares_exist`, `rule_probe_deposit_succeeds_when_no_shares_exist`

### F4. A just-in-time deposit takes rewards earned by others

**Severity:** medium

Deposits are priced from Vault.assets, which excludes tokens that arrived since the last update_reward. A user can deposit, call update_reward and redeem at once, and collect a share of rewards that accrued before they joined.

**Evidence.** Prover: shares 9, assets 12, 13 unbooked; a deposit of 8 redeems 13. Native replay: with 1000 staked and 1000 of reward waiting, a 9000 deposit leaves with 9900.

**Who acts.** Any depositor; update_reward has no signer.

**Fix.** Book the vault token balance at the start of every deposit and redemption, or release rewards over time.

**Rules.** `rule_no_profit_from_unsynced_rewards`

### F5. A holder can redeem ahead of a slash and leave the loss to the others

**Severity:** medium

Redemption is immediate, so a holder who sees a slash coming can leave at the old price. The slash is then spread over fewer shares.

**Evidence.** Prover: shares 9, assets 12; one holder redeems 8 shares, then 1 atom is slashed: the last share is worth 1 instead of 11/9.

**Who acts.** Any holder; the slash admin behaves honestly.

**Fix.** Add a redemption delay, or a way to pause redemptions while a slash is pending.

**Rules.** `rule_slash_not_escapable_by_redeeming_first`

### F6. Plain deposits skip the configured fee

**Severity:** medium

deposit and deposit_exact are open on a vault with a deposit fee and charge nothing, so the fee is optional. The loss falls on the fee recipient.

**Evidence.** Prover: fee_bps 1, process_deposit succeeds.

**Who acts.** Any depositor.

**Fix.** Refuse the fee-free variants when fee_bps > 0, unless a fee-free path is intended.

**Rules.** `rule_plain_deposit_refused_when_fee_configured`

### F7. deposit_exact rounds the price down, against existing holders

**Severity:** low

The assets charged for the shares are rounded down, so each deposit can underpay by up to one atom. The holders pay for it, and it adds up over repeated deposits. It matters mainly for low-decimal tokens or very small vaults; elsewhere transaction fees exceed the gain.

**Evidence.** Prover: two deposits and one exit gain 1 atom. Native replay: on a 200-share, 300-asset vault, 200 deposits cost 200 atoms and redeem for 250.

**Who acts.** Any depositor.

**Fix.** Round the charged assets up with the existing, unused ceil helper.

**Rules.** `rule_share_price_deposit_exact`, `rule_repeated_exact_deposits_no_profit`

### F8. A configured fee can round to zero, and deposit_with_fee_exact charges less than deposit_with_fee

**Severity:** low

The fee is rounded down, so a small deposit pays none and a large one can be split. The exact variant charges the rate on the net amount rather than the gross. The loss falls on the fee recipient.

**Evidence.** Prover: fee_bps 6, a deposit of 4 pays 0. With fee_bps 4750, the exact variant charges 1 on 3 net where deposit_with_fee charges 2. By arithmetic, at 10% and a 1:1 price an amount of 1000 pays 90 instead of 100.

**Who acts.** Any depositor.

**Fix.** Round the fee up, and use one fee base for both variants.

**Rules.** `rule_configured_fee_never_zero`, `rule_fee_exact_charges_the_same_fee`

### F10. No handler checks that the vault account belongs to the program

**Severity:** informational

VaultInfo's comment says the owner is checked, but the code does not. A caller can pass a look-alike vault with counters, mints and admins of their choosing. No loss is demonstrated: the runtime rejects a write to an account the program does not own, which stops most handlers, but deposit_with_fee_exact never writes the vault. The severity depends on the signer seeds of the token CPIs, which are not written yet; without a check there it could be critical.

**Evidence.** Prover: every handler succeeds with a vault account of another owner.

**Who acts.** Any caller chooses the accounts.

**Fix.** Require vault_info.owner == program id, and add an account discriminator.

**Rules.** `rule_vault_owner_checked_deposit`, `rule_vault_owner_checked_deposit_exact`, `rule_vault_owner_checked_deposit_with_fee`, `rule_vault_owner_checked_deposit_with_fee_exact`, `rule_vault_owner_checked_redeem_shares`, `rule_vault_owner_checked_update_reward`, `rule_vault_owner_checked_slash`

## Findings that need a trusted party

### F11. Slash and deposit accept the vault's own token account on the other side

**Severity:** informational  
**Needs:** slash admin or owner/delegate of the vault token account: must pass the vault account as destination, or sign as the source's authority

A slash to the vault's own account lowers Vault.assets while the tokens stay, and update_reward then returns them. The deposit check against a self-transfer is commented out in process_deposit; the token program still requires the account's owner or delegate to sign, and a PDA owner cannot.

**Evidence.** Prover: both handlers succeed with the two accounts equal.

**Who acts.** Slash admin for slash; owner of the vault token account for deposit.

**Fix.** Require different keys in SlashContext, and restore the commented-out check.

**Rules.** `rule_slash_rejects_vault_as_destination`, `rule_deposit_rejects_vault_as_source`

### F12. Vault settings are not validated: a 100% fee blocks fee deposits, and the fee account may be the vault account

**Severity:** informational  
**Needs:** whoever creates the vault: must set fee_bps to 10000, or the fee account to the vault token account

FeeBps accepts 10000, which leaves nothing to deposit. If the fee account is the vault's token account, fees become rewards for holders.

**Evidence.** Prover: bps 10000, amount 8, net 0; and deposit_with_fee succeeds with the two accounts equal.

**Who acts.** Vault creator.

**Fix.** Cap the fee below 100% and check the fee account at creation.

**Rules.** `rule_accepted_fee_leaves_net`, `rule_fee_account_is_not_the_vault_account`

### F13. Latent: update_reward would count pending fees as rewards

**Severity:** informational  
**Needs:** whoever creates the vault, or a later version of the program: must make fee_amount non-zero

update_reward books the whole token balance and ignores fee_amount. No instruction raises fee_amount today, so this is latent.

**Evidence.** Prover: shares 0, assets 0, fee_amount 1, balance 3: update_reward books 3. A non-zero fee_amount can only come from vault creation or a later program version.

**Who acts.** No signer on update_reward.

**Fix.** Subtract fee_amount from the balance, or remove the unused field.

**Rules.** `rule_update_reward_excludes_pending_fees`

### F14. Slash does not check that the mint passed is the vault's asset mint

**Severity:** informational  
**Needs:** slash admin: must pass the wrong mint

Every other handler that takes the mint compares it with the one stored in the vault. A checked token transfer would refuse a mint that does not match the accounts, so no loss is shown.

**Evidence.** Prover: process_slash succeeds with another mint.

**Who acts.** Slash admin.

**Fix.** Compare assets_mint with vault.assets_mint in SlashContext.

**Rules.** `rule_slash_uses_vault_asset_mint`

## Findings where only the caller loses

### F9. deposit_with_fee_exact accepts deposits that buy nothing

**Severity:** informational

The other variants refuse a deposit that yields 0 shares. This one reports success with 0 shares, 0 assets and 0 fee, so nothing is lost but a caller may believe they deposited.

**Evidence.** Prover: shares 1, assets 2, amount 1.

**Who acts.** The depositor.

**Fix.** Fixed by F1's fix, because mint_shares refuses 0.

**Rules.** `rule_nonzero_deposit_with_fee_exact`

## Properties

### Deposits and fees

Deposits book what they take, price shares fairly and charge the configured fee. [Prover job](https://prover.certora.com/output/60724/ed523d1731a341daa2cb1e847c6ed8f7)

| Property | Sort | Outcome | Rules | Not covered |
|---|---|---|---|---|
| deposit_with_fee_exact_updates_counters | attack_vector | BAD | `rule_deposit_with_fee_exact_books_what_moved` BAD (F1)<br>`rule_shares_bought_with_fee_exact_redeemable` BAD (F1)<br>`rule_fee_exact_deposit_not_claimable_by_others` BAD (F1) |  |
| donation_inflation_first_deposit | attack_vector | BAD | `rule_inflation_no_profit_deposit` BAD (F2)<br>`rule_inflation_no_profit_deposit_exact` GOOD<br>`rule_exact_deposit_loss_at_most_one` GOOD | The attack is run against deposit and deposit_exact victims. The fee variants price shares with the same functions but are not run in the sequence. |
| jit_deposit_cannot_capture_unsynced_rewards | attack_vector | BAD | `rule_no_profit_from_unsynced_rewards` BAD (F4) | Checked for the plain deposit. |
| user_stated_bounds_on_deposit_and_redeem | attack_vector | GOOD (partial) | `rule_exact_deposit_takes_at_most_amount` GOOD<br>`rule_fee_exact_deposit_takes_at_most_amount` GOOD | Only the maximum-in bound of the two exact variants. No deposit takes a minimum number of shares and redeem takes no minimum payout, so those bounds do not exist to be checked. |
| exact_deposit_bounds | safety_property | BAD | `rule_exact_deposit_takes_at_most_amount` GOOD<br>`rule_fee_exact_deposit_takes_at_most_amount` GOOD<br>`rule_exact_deposit_loss_at_most_one` GOOD<br>`rule_inflation_no_profit_deposit_exact` GOOD<br>`rule_repeated_exact_deposits_no_profit` BAD (F7) | The 1-atom bound is not checked for deposit_with_fee_exact, whose post-deposit rate does not include the deposit. |
| deposit_shares_monotone_no_split_gain | safety_property | GOOD (partial) | `rule_deposit_shares_monotone` GOOD<br>`rule_deposit_split_no_gain` GOOD<br>`rule_conversion_round_trip_no_gain` GOOD | Monotonicity is proved on the conversion, not on the fee variants. The split is checked for the plain deposit. |
| deposit_rejects_vault_assets_account_as_source | attack_vector | BAD | `rule_deposit_rejects_vault_as_source` BAD (F11)<br>`rule_deposit_exact_rejects_vault_as_source` GOOD<br>`rule_deposit_with_fee_rejects_vault_as_source` GOOD<br>`rule_deposit_with_fee_exact_rejects_vault_as_source` GOOD |  |
| deposit_live_when_shares_zero_assets_positive | safety_property | BAD | `rule_deposit_earns_shares_when_no_shares_exist` BAD (F3)<br>`rule_probe_donation_reaches_no_shares_state` GOOD<br>`rule_probe_deposit_succeeds_when_no_shares_exist` BAD (F3)<br>`rule_probe_control_when_no_shares_exist` GOOD | Only the state named in the property is checked, for the plain deposit's accounting. |
| fee_account_distinct_and_of_assets_mint | attack_vector | BAD | `rule_fee_account_is_not_the_vault_account` BAD (F12) | Checked for deposit_with_fee. The mint of the fee account is never read by the program and is not checked. |
| fee_bypass_via_plain_deposit | attack_vector | BAD | `rule_plain_deposit_refused_when_fee_configured` BAD (F6) | Checked for deposit; deposit_exact has no fee check either. |
| deposit_moves_exact_tokens | safety_property | GOOD (partial) | `rule_deposit_books_what_moved` GOOD<br>`rule_deposit_exact_books_what_moved` GOOD<br>`rule_probe_deposit_handler_succeeds` GOOD | Against the token model; the deployed helpers are no-op stubs. That no other account changes is not stated. |
| zero_shares_or_assets_rejected | safety_property | BAD | `rule_nonzero_deposit` GOOD<br>`rule_nonzero_deposit_exact` GOOD<br>`rule_nonzero_deposit_with_fee` GOOD<br>`rule_nonzero_deposit_with_fee_exact` BAD (F9) |  |
| deposit_with_fee_split_conserves_amount | safety_property | GOOD (partial) | `rule_fee_split_conserves_amount` GOOD | The vault, fee and user accounts are assumed to be three different accounts. The fee account equal to the vault account is F12; the fee account equal to the user account is not checked. |
| deposit_arithmetic_overflow_errors | safety_property | GOOD (partial) | `rule_deposit_books_what_moved` GOOD<br>`rule_deposit_exact_books_what_moved` GOOD<br>`rule_deposit_with_fee_books_what_moved` GOOD | No wrap on success, for three variants. deposit_with_fee_exact updates no counter, so it has no overflow check (F1). That the failure is an error and not a panic, and that a failed call changes nothing, is not checked. |
| accepted_fee_bps_keeps_fee_deposits_live | safety_property | BAD | `rule_accepted_fee_leaves_net` BAD (F12) |  |
| deposit_monotone_counters | safety_property | BAD | `rule_deposit_books_what_moved` GOOD<br>`rule_deposit_exact_books_what_moved` GOOD<br>`rule_deposit_with_fee_books_what_moved` GOOD<br>`rule_deposit_with_fee_exact_books_what_moved` BAD (F1) |  |
| configured_fee_never_zero | safety_property | BAD | `rule_configured_fee_never_zero` BAD (F8) | Checked for deposit_with_fee; the exact variant uses the same floor. |
| fee_bps_bound_and_fee_computation_total | safety_property | GOOD (partial) | `rule_fee_total_and_bounded` GOOD<br>`rule_fee_rate_bounded_deposit_with_fee` GOOD<br>`rule_fee_rate_bounded_deposit_with_fee_exact` GOOD | That a bad rate gives an error and not a panic is not checked. |
| zero_fee_equivalence | safety_property | BAD | `rule_zero_fee_equivalent` GOOD<br>`rule_zero_fee_equivalent_exact` BAD (F1) | Compared where both succeed. |
| fee_exact_fee_base_consistent | safety_property | BAD | `rule_fee_exact_charges_the_same_fee` BAD (F8) |  |
| exact_variants_mint_same_shares | safety_property | BAD | `rule_exact_mints_same_shares` GOOD<br>`rule_fee_exact_mints_same_shares` GOOD<br>`rule_exact_deposit_takes_at_most_amount` GOOD<br>`rule_fee_exact_deposit_takes_at_most_amount` GOOD<br>`rule_nonzero_deposit_with_fee_exact` BAD (F9) | Shares are compared where both succeed. deposit_with_fee_exact also accepts amounts that deposit_with_fee refuses (F9). |

### Redemptions

A holder can redeem every share, for a fair amount and no more. [Prover job](https://prover.certora.com/output/60724/40628949a22f47fc9a9dd7eb52c5d3a2)

| Property | Sort | Outcome | Rules | Not covered |
|---|---|---|---|---|
| deposit_then_redeem_round_trip_no_profit | safety_property | GOOD (partial) | `rule_round_trip_deposit` GOOD<br>`rule_round_trip_deposit_exact` GOOD<br>`rule_round_trip_deposit_with_fee` GOOD<br>`rule_round_trip_redeem_then_deposit` GOOD<br>`rule_full_exit_then_deposit_no_asset_gain` GOOD | deposit_with_fee_exact is excluded: its shares cannot be redeemed (F1). Redeeming and depositing the proceeds does not always give at most the shares burnt: after a full exit the price restarts at 1:1 (4 shares worth 6 come back as 6 shares), with no gain in assets, which rule_full_exit_then_deposit_no_asset_gain shows. The effect on other holders is in rule_share_price_* (protocol). |
| every_holder_can_redeem_all_shares | safety_property | GOOD (partial) | `rule_every_holding_redeemable` GOOD<br>`rule_probe_redeem_can_err` GOOD<br>`rule_probe_redeem_handler_succeeds` GOOD<br>`rule_full_exit_empties_vault` GOOD | Holds only while Vault.shares equals the mint supply, which deposit_with_fee_exact breaks. Accounting only: account checks and the token transfer are not covered. |
| split_redemption_not_more_profitable | safety_property | GOOD (partial) | `rule_split_redemption_no_gain` GOOD | The split. That more assets never lower a payout is not stated. |
| redeem_burns_exactly_amount_shares | safety_property | GOOD (partial) | `rule_redeem_burns_exactly_and_pays_pro_rata` GOOD | That no other share account changes is not stated. |
| redeem_payout_rounded_down_and_conserved | safety_property | GOOD | `rule_redeem_burns_exactly_and_pays_pro_rata` GOOD |  |
| redeem_amount_bounded_by_vault_shares | safety_property | GOOD (partial) | `rule_redeem_bounded_by_vault_and_holder` GOOD | The holder's own balance check is the token program's, taken from the model. |
| redeem_rejects_aliased_account_roles | safety_property | GOOD (partial) | `rule_redeem_rejects_vault_as_destination` GOOD | The destination pair. shares_mint against assets_mint is in rule_accounts_tied_redeem_shares (protocol). The other pairs rely on the token program refusing mismatched mints. |
| redeem_rejects_vault_assets_as_user_destination | safety_property | GOOD | `rule_redeem_rejects_vault_as_destination` GOOD |  |
| no_panic_in_vault_helpers_and_degenerate_states | safety_property | GOOD (partial) | `rule_redeem_from_empty_vault_refused` GOOD | Only the empty-vault redemption is checked. Panics are outside what the rules see. By reading, VaultInfo panics on account data shorter than a Vault; the transaction then fails and changes nothing. |
| redeem_payout_at_least_amount_when_solvent | safety_property | GOOD | `rule_payout_between_amount_and_assets` GOOD |  |
| convert_shares_to_assets_branches_agree | safety_property | GOOD | `rule_shares_to_assets_is_floor` GOOD<br>`rule_redeem_from_empty_vault_refused` GOOD |  |

### Rewards and slashing

Rewards are booked from the real balance, and only the slash admin can slash. [Prover job](https://prover.certora.com/output/60724/da675ad7c7f444f98b8563c4fb246373)

| Property | Sort | Outcome | Rules | Not covered |
|---|---|---|---|---|
| slash_loss_not_escapable_by_front_running | attack_vector | BAD | `rule_slash_not_escapable_by_redeeming_first` BAD (F5) |  |
| update_reward_uses_actual_token_amount | safety_property | GOOD (partial) | `rule_update_reward_books_the_real_balance` GOOD | Against the model. The deployed spl_token_account_amount is a stub that returns 0. |
| gross_assets_backed | invariant | BAD | `rule_update_reward_excludes_pending_fees` BAD (F13) | The mapped rule is the one that fails (F13). fee_amount never grows (config rules), so with a vault created at fee_amount = 0 this is the asset half of vault_counters_backed_by_token_state. |
| slash_requires_slash_admin_signature | safety_property | GOOD | `rule_slash_only_by_slash_admin` GOOD |  |
| update_reward_assets_monotone_shares_fixed | safety_property | GOOD | `rule_update_reward_books_the_real_balance` GOOD |  |
| update_reward_and_slash_only_touch_assets | safety_property | GOOD (partial) | `rule_update_reward_books_the_real_balance` GOOD<br>`rule_slash_moves_exact_amount` GOOD | Configuration fields are covered by rule_config_fixed_update_reward and rule_config_fixed_slash in protocol. |
| update_reward_excludes_pending_fees | safety_property | BAD | `rule_update_reward_excludes_pending_fees` BAD (F13) |  |
| slash_moves_exact_amount | safety_property | BAD | `rule_slash_moves_exact_amount` GOOD<br>`rule_slash_rejects_vault_as_destination` BAD (F11)<br>`rule_slash_survives_update_reward` GOOD | The last sentence is checked for a vault whose assets equal its balance before the slash, and a destination other than the vault account. |
| slash_rejects_vault_as_destination | safety_property | BAD | `rule_slash_rejects_vault_as_destination` BAD (F11) |  |
| update_reward_live_when_consistent | safety_property | GOOD (partial) | `rule_update_reward_live` GOOD<br>`rule_probe_update_reward_can_err` GOOD | Accounting only: account checks and the token transfer are not covered. |
| slash_live_within_solvency_bound | safety_property | GOOD (partial) | `rule_slash_live_within_solvency` GOOD<br>`rule_probe_slash_can_err` GOOD | Accounting only: account checks and the token transfer are not covered. |

### Fee collection

Only the admin can collect, once, exactly what is pending. The handler itself is not part of the program. [Prover job](https://prover.certora.com/output/60724/d3183197788e440e89482106c67652b7)

| Property | Sort | Outcome | Rules | Not covered |
|---|---|---|---|---|
| collect_fee_idempotent_second_call_zero | safety_property | GOOD (partial) | `rule_collect_fee_twice_pays_once` GOOD<br>`rule_collect_fee_pays_pending_and_clears` GOOD<br>`rule_collect_fee_changes_only_fee_amount` GOOD | The state transition. The handler and its transfer are not compiled. |
| fee_amount_matches_fee_flows | invariant | GOOD (partial) | `rule_collect_fee_pays_pending_and_clears` GOOD | The other instructions never change fee_amount: rule_config_fixed_* in protocol. |
| collect_fee_only_vault_admin | safety_property | GOOD (partial) | `rule_collect_fee_only_admin_and_vault_accounts` GOOD | The account loader; the handler that calls it is not compiled. |
| collect_fee_vault_info_writable | safety_property | SKIPPED |  | Enforced by the Solana runtime, which rejects a transaction that changes a read-only account. The program has no check of its own to verify. |
| collect_fee_transfers_exact_pending_and_clears | safety_property | GOOD (partial) | `rule_collect_fee_pays_pending_and_clears` GOOD | The amount computed and the clearing. The transfer is in a handler that is not compiled. |
| collect_fee_vault_accounting_unchanged | safety_property | GOOD (partial) | `rule_collect_fee_changes_only_fee_amount` GOOD | The Vault fields. The mint supply and share accounts are not covered, and the handler is not compiled. |
| collect_fee_liveness | safety_property | SKIPPED |  | process_collect_fee is not compiled into the program, so the admin has no way to call it. Reported as an observation. |
| collect_fee_no_lamport_or_owner_change | safety_property | SKIPPED |  | Dropped: no code in the program writes lamports, owners or data lengths, so the statement has no failure to look for. |

### Protocol-wide

Accounts are the right ones, settings do not change, and the books match the tokens. [Prover job](https://prover.certora.com/output/60724/e986947b7aff48568b47eedc5b5055ba)

| Property | Sort | Outcome | Rules | Not covered |
|---|---|---|---|---|
| redeem_only_burns_authorised_shares | attack_vector | GOOD (partial) | `rule_accounts_tied_redeem_shares` GOOD | That the authority signed. That it owns the share account is enforced by the token program, not this code. |
| update_reward_live_when_balance_below_assets | safety_property | GOOD (partial) | `rule_assets_backed_deposit` GOOD<br>`rule_assets_backed_deposit_exact` GOOD<br>`rule_assets_backed_deposit_with_fee` GOOD<br>`rule_assets_backed_deposit_with_fee_exact` GOOD<br>`rule_assets_backed_redeem_shares` GOOD<br>`rule_backed_update_reward` GOOD<br>`rule_backed_slash` GOOD | Shows the bad state is not reached by these handlers. collect_fee is not compiled. |
| vault_token_accounts_pinned | safety_property | SKIPPED |  | The program never reads the mint, owner, authority, delegate or freeze fields of any token account, and has no creation instruction that could pin them. Nothing to drive; the report lists it as an assumption on whoever creates the vault. |
| token_movements_only_in_assets_mint | safety_property | BAD | `rule_accounts_tied_deposit` GOOD<br>`rule_accounts_tied_deposit_exact` GOOD<br>`rule_accounts_tied_deposit_with_fee` GOOD<br>`rule_accounts_tied_deposit_with_fee_exact` GOOD<br>`rule_accounts_tied_redeem_shares` GOOD<br>`rule_slash_uses_vault_asset_mint` BAD (F14) | The keys of the mint and token program accounts. The transfers themselves are stubs. |
| pda_signer_seeds_scoped | safety_property | SKIPPED |  | There are no signer seeds in the code: the token helpers are empty stubs. The one part that exists, that the token program passed is the SPL Token program, is proved by rule_accounts_tied_* under token_movements_only_in_assets_mint. |
| redeem_does_not_pass_vault_info_to_cpis | safety_property | SKIPPED |  | The program's token helpers are empty stubs with no CPI, signer seeds or bump arguments, so there is no code to check. Reported as an observation. |
| vault_counters_backed_by_token_state | invariant | BAD | `rule_backed_deposit` GOOD<br>`rule_backed_deposit_exact` GOOD<br>`rule_backed_deposit_with_fee` GOOD<br>`rule_backed_deposit_with_fee_exact` BAD (F1)<br>`rule_backed_redeem_shares` GOOD<br>`rule_backed_update_reward` GOOD<br>`rule_backed_slash` GOOD | The asset half holds for every handler (for deposit_with_fee_exact see rule_assets_backed_deposit_with_fee_exact). The share half fails for deposit_with_fee_exact (F1), so shares = supply is not a program-wide invariant. Checked against a model of the token program. In the code as written the helpers move nothing, which violates the last sentence of the property. |
| share_price_never_decreases_except_by_slash | safety_property | BAD | `rule_share_price_deposit` GOOD<br>`rule_share_price_deposit_exact` BAD (F7)<br>`rule_share_price_deposit_with_fee` GOOD<br>`rule_share_price_deposit_with_fee_exact` GOOD<br>`rule_share_price_redeem_shares` GOOD<br>`rule_share_price_update_reward` GOOD | Over the vault's own counters. The rule for deposit_with_fee_exact passes only because that handler leaves the counters unwritten (F1). collect_fee is covered in fee_collection. |
| stored_bumps_canonical_and_signer_seeds_bound | invariant | SKIPPED |  | There is no instruction that sets the bumps, no signer seeds in the code, and the prover does not model PDA derivation. That the stored fields never change is covered by vault_configuration_fields_immutable. |
| vault_configuration_fields_immutable | invariant | GOOD (partial) | `rule_config_fixed_deposit` GOOD<br>`rule_config_fixed_deposit_exact` GOOD<br>`rule_config_fixed_deposit_with_fee` GOOD<br>`rule_config_fixed_deposit_with_fee_exact` GOOD<br>`rule_config_fixed_redeem_shares` GOOD<br>`rule_config_fixed_update_reward` GOOD<br>`rule_config_fixed_slash` GOOD | collect_fee is covered by rule_collect_fee_changes_only_fee_amount in fee_collection. |
| vault_info_owned_typed_and_sized | safety_property | BAD | `rule_vault_owner_checked_deposit` BAD (F10)<br>`rule_vault_owner_checked_deposit_exact` BAD (F10)<br>`rule_vault_owner_checked_deposit_with_fee` BAD (F10)<br>`rule_vault_owner_checked_deposit_with_fee_exact` BAD (F10)<br>`rule_vault_owner_checked_redeem_shares` BAD (F10)<br>`rule_vault_owner_checked_update_reward` BAD (F10)<br>`rule_vault_owner_checked_slash` BAD (F10) | The ownership part. Vault has no type tag to check, and the size check is `len >= size_of`. |
| deposit_variants_enforce_same_account_checks | safety_property | GOOD (partial) | `rule_accounts_tied_deposit` GOOD<br>`rule_accounts_tied_deposit_exact` GOOD<br>`rule_accounts_tied_deposit_with_fee` GOOD<br>`rule_accounts_tied_deposit_with_fee_exact` GOOD | The property does not hold. process_deposit alone lacks the self-transfer check (rule_deposit_rejects_vault_as_source in deposits is violated, the other three variants pass). By reading, the two fee variants skip the PDA checks the other two make; the prover does not model PDA derivation. |
| deposit_pulls_only_from_signer | safety_property | GOOD (partial) | `rule_accounts_tied_deposit` GOOD<br>`rule_accounts_tied_deposit_exact` GOOD<br>`rule_accounts_tied_deposit_with_fee` GOOD<br>`rule_accounts_tied_deposit_with_fee_exact` GOOD | That the authority signed. That the token program refuses a non-owner is an assumption of the model. |
| redeem_vault_info_writable_and_persisted | safety_property | SKIPPED |  | Enforced by the Solana runtime, which rejects a transaction that changes a read-only account. The program has no check of its own to verify. |
| vault_assets_account_validated_identically_everywhere | safety_property | BAD | `rule_accounts_tied_deposit` GOOD<br>`rule_accounts_tied_deposit_exact` GOOD<br>`rule_accounts_tied_deposit_with_fee` GOOD<br>`rule_accounts_tied_deposit_with_fee_exact` GOOD<br>`rule_accounts_tied_redeem_shares` GOOD<br>`rule_accounts_tied_update_reward` GOOD<br>`rule_slash_uses_vault_asset_mint` BAD (F14) | The stored-key half. The PDA half is not modelled. By reading: redeem, update_reward and the fee deposits skip the PDA check, and slash checks only the PDA. |
| shares_mint_validated_identically_everywhere | safety_property | GOOD (partial) | `rule_accounts_tied_deposit` GOOD<br>`rule_accounts_tied_deposit_exact` GOOD<br>`rule_accounts_tied_deposit_with_fee` GOOD<br>`rule_accounts_tied_deposit_with_fee_exact` GOOD<br>`rule_accounts_tied_redeem_shares` GOOD | The stored-key half. By reading, the PDA half does not hold: redeem and both fee deposits never check the shares mint against its PDA. |
| vault_creation_establishes_consistent_baseline | safety_property | SKIPPED |  | The crate has no instruction that creates a Vault. |
| deposit_changes_only_counters | safety_property | GOOD (partial) | `rule_config_fixed_deposit` GOOD<br>`rule_config_fixed_deposit_exact` GOOD<br>`rule_config_fixed_deposit_with_fee` GOOD<br>`rule_config_fixed_deposit_with_fee_exact` GOOD | The Vault fields; that no other token account changes is not stated. |
| deposit_rejects_uninitialised_vault | safety_property | GOOD (partial) | `rule_accounts_tied_deposit` GOOD<br>`rule_accounts_tied_deposit_exact` GOOD<br>`rule_accounts_tied_deposit_with_fee` GOOD<br>`rule_accounts_tied_deposit_with_fee_exact` GOOD | An all-zero vault is refused because assets_mint must differ from shares_mint. Single default keys are not refused by any check. |
| all_handlers_reachable_via_dispatch | safety_property | SKIPPED |  | The crate has no entrypoint and no dispatcher, and processor/collect_fee.rs is not compiled. Read off the source; nothing to drive. |
| redeem_changes_only_shares_and_assets_fields | safety_property | GOOD (partial) | `rule_config_fixed_redeem_shares` GOOD | The Vault fields. |

### Solvency invariant

The vault never records more shares than assets. Other rules rely on it. [Prover job](https://prover.certora.com/output/60724/cd8a60ee95ee44cc966680c23adeb9d5)

| Property | Sort | Outcome | Rules | Not covered |
|---|---|---|---|---|
| vault_solvency_shares_le_assets | invariant | BAD | `rule_base_empty_vault` GOOD<br>`rule_solvent_deposit` GOOD<br>`rule_solvent_deposit_exact` GOOD<br>`rule_solvent_deposit_with_fee` GOOD<br>`rule_solvent_deposit_with_fee_exact` GOOD<br>`rule_solvent_redeem_shares` GOOD<br>`rule_solvent_update_reward` GOOD<br>`rule_solvent_slash` GOOD<br>`rule_solvent_collect_fee` GOOD<br>`rule_mints_at_most_assets_deposit` GOOD<br>`rule_mints_at_most_assets_deposit_exact` GOOD<br>`rule_mints_at_most_assets_deposit_with_fee` GOOD<br>`rule_mints_at_most_assets_deposit_with_fee_exact` BAD (F1) | The solvency half holds for every writer; the half on minted shares fails for deposit_with_fee_exact (F1). collect_fee is driven at its state transition. |

## Changes made for the verification

The verified build is the program plus `certora/harness.patch`; the repository's own source and tutorial rules are unchanged. The patch replaces the tutorial's rule layout, which the tool requires.

- `programs/vault/src/processor/spl_token_utils.rs`: the five existing mock_fn attributes point at specs/invariants/model.rs instead of mocks/processor.rs. Reason: setup rebuilds the harness layout; the stand-ins keep only executions the SPL Token program accepts (owner signs, mints match). Reaches: every rule that drives a handler.
- `programs/vault/src/state.rs`: mock_fn on create_vault_assets_account_address and create_vault_shares_mint_address: arbitrary address or an error. Reason: the Prover does not model PDA derivation. Reaches: deposit, deposit_exact and slash handlers; no rule states a PDA match.
- `programs/vault/src/utils/math.rs`: math_certora::mul_div_floor returns Err on a zero divisor. Reason: matches checked_div in the deployed math_native; previously the result was arbitrary. Reaches: every rule that converts shares and assets.
- `programs/vault/src/lib.rs`: mod certora is gated on the certora feature. Reason: the new harness does not compile without its dependencies; no effect on the program. Reaches: nothing.
- `Cargo.toml`: cvlr 0.4.1 -> 0.6.4. certora-cvlr setup supports only cvlr 0.6.4; optional, verification-only dependency.
- `Cargo.toml`: cvlr-solana 0.4.4 -> 0.4.7. certora-cvlr setup supports only cvlr-solana 0.4.7; optional, verification-only dependency.
- `programs/vault/Cargo.toml`: one `certora_unit_*` feature per rule module.
- `programs/vault/src/certora/envs/`: the inlining and summary files setup generates.

## Property sources

All 73 properties come from one run of the hosted property generator (run id in `certora/propgen/run.json`). None was dropped without a record: skipped ones are listed above with the reason. Some extra rules were added next to them. A separate reviewer judged each rule module; the verdicts are in `certora/properties/*.judge-round*.md`. Five of the six modules were sent back in round 1, and all six were accepted in round 2. The counterexamples are in `certora/counterexamples/`.

## Re-running

```bash
git apply certora/harness.patch
```

```bash
certora-cvlr prove . --component <deposits|redemption|rewards_slashing|fee_collection|protocol|invariant_rules>
```
