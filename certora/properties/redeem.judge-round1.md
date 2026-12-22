REJECT

Read against job 8693a818. The submitted snapshot (`redeem.rs`, `invariants*`, program source) is identical to the working tree, `rule_sanity` is `basic`, `optimistic_loop` is off. All 14 rules are sound for what they state. One blocking issue, in the status and commentary text: no rule change and no prover run is needed.

## Blocking

**B1. `full_redemption_leaves_no_residue`: its `partial` leaves out a clause that the stand-in assumes and that is false in the program.** The property says that in any state reached through deposits, update_reward and slash, redeeming the whole outstanding supply pays exactly `Vault.assets` and "the payout never exceeds the vault_assets_account balance". The `partial` says only "One redemption of the whole recorded supply, not a sequence of partial ones."
- `redeem_of_last_shares_empties_vault` neither logs nor asserts the balance. `spl_token_transfer` *assumes* the source holds the amount, so executions where the payout exceeds the balance are dropped. This is the same by-construction effect the `partial` of `redeem_rejects_amount_above_supply_or_balance` does disclose.
- Those executions are reachable, by this harness's own findings (`deposit_exact_stays_backed`, protocol). Example: 10 shares, 20 assets, 20 tokens held (a deposit of 10, then a reward of 10). `process_deposit_exact(20)` mints 10 shares, books 20 assets and moves 10 tokens: 20 shares, 40 assets, 30 held. Redeeming all 20 shares asks for 40 of 30, and SPL Token fails it.
- "Whole outstanding supply" is not the recorded count after `process_deposit_with_fee_exact` (`fee_deposit_exact_keeps_supply_equal_to_shares`, protocol: supply 2, shares 1). The excess cannot be redeemed.

As it stands the report shows the property as holding for one full redemption, beside "No findings in this component", while two other components prove states where it fails.

Fix: extend the `partial` along these lines: "Starts from any vault satisfying the invariants whose token account covers the payout; the stand-in drops the others, so 'the payout never exceeds the balance' is assumed, not shown. It is false after process_deposit_exact (protocol, deposit_exact_stays_backed). After process_deposit_with_fee_exact the supply exceeds the recorded shares and the excess cannot be redeemed (protocol, fee_deposit_exact_keeps_supply_equal_to_shares)." In the commentary, extend "No findings in this component" to say that full redemption fails in those two states and where each is reported.

## Points of judge.md

1. **Code under test: no issue.** Every rule drives `process_redeem_shares` through `RedeemSharesContext::load`. `REDEEM` matches the loader's order. The split rule's reference is the program's own `convert_shares_to_assets`. The stand-ins move burn and transfer amounts, so balance assertions are not hollow.
2. **Vacuity and over-assumption: B1, otherwise no issue.** The shared invariants are proved. `redeem_within_shares_never_errs` assumes only what the loader or handler checks, plus `0 < amount <= shares`. By hand: floor(s x A / S) <= A for s <= S, and S - s <= A - floor(s x A / S) when S <= A, so no error is left. Without `amount > 0` it failed at shares 0, assets 3 (red1), a case the property's own zero-supply sibling covers.
3. **Assertion strength: no issue.** The pro-rata pair paid x S <= a x A < (paid + 1) x S is exactly the floor. The price rule is the cross-multiplied inequality. `paid >= amount` and the split comparison match the properties' words.
4. **Coverage: B1.** All ten titles are mapped or skipped. The skip of `redeem_vault_info_writable` is accepted: the program does not check, and the runtime rejects a changed read-only account. (A redemption of 0 changes nothing and is not rejected; worth a clause.)
5. **Loops: no issue.** `loop_iter` 2, no optimistic loop.
6. **Satisfy rules: acceptable.** `redeem_of_whole_supply_possible` calls without `.unwrap()` and stands beside an assertion rule. `redeem_beyond_shares_errs` is a control only: any loader error reaches it, so it does not show that excess shares cause the error. `redeem_refuses_more_than_recorded_or_owned` shows that.
7. **`clog!`: no issue.** Values used by the assertions are logged.
8. **Expected failures: none marked.** Apart from B1, I found no property that fails and is presented as passing. `redeem_requires_shares_owner_or_delegate` rests on SPL Token's burn, and its `partial` says so correctly.
9. **Granularity: no issue.**

## Non-blocking suggestions (text)

- `holder_can_always_redeem_pro_rata`, `partial`: add that a panic would be pruned (by reading, the path has none of its own), that `amount == 0` is excluded, and that the success shown by `redeem_of_whole_supply_possible` crosses the stand-ins and so is no witness for SPL Token accepting the calls.
- `redeem_shares_exact_effects`: map `redeem_pays_pro_rata_rounded_down` to it too; that rule proves the formula for X. Add that "no other token account changes" is not asserted.
- `split_redemption_no_gain` has no `partial`; the assumptions `shares > 0` and `a + b` within 64 bits are only in the commentary. Repeat them there.
- The commentary's list of what `redeem_within_shares_never_errs` assumes omits `assets_mint != shares_mint`.
- "Which accounts may share a key is left open": accounts with equal keys still have separate data in the model, whereas on chain they are one account. Say so.
