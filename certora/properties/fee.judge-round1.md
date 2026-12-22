REJECT

Read against job 01bc9558. The submitted snapshot (`fee.rs`, `invariants*`, program source) is identical to the working tree, `rule_sanity` is `basic`, `optimistic_loop` is off. The 17 rules are well formed and the five VIOLATED verdicts are real. The rejection is about what the mapping claims, not about a wrong rule.

## Blocking

**B1. `fee_base_and_rounding_consistent`: two of its clauses are dropped silently, and one is false in the program.** The property is mapped to `fee_variants_charge_same_fee` only and has no `partial` entry.
- *"The fee rounds in the vault's favour, so splitting one deposit into many small ones never lowers the total fee."* No rule in any component states this. It is false: `FeeBps::apply` uses `mul_div_floor` (`apply_ceil` exists and is unused).
  - Plain, `fee_bps` 100: one deposit of 100 pays fee 1; two of 50 pay 0 + 0.
  - Exact, price one, `fee_bps` 100: one deposit of 200 pays floor(198 x 1%) = 1; two of 100 pay floor(99 x 1%) = 0 each.
  - Any signer can do it. The gain is less than one base unit per deposit.
  - `fee_deposit_charges_rate_and_mints_for_rest` even proves the rounding down, but nothing tells the reader that this contradicts a property.
- *"In each path, the user's total debit equals the net credited to Vault.assets plus the fee transferred, and is <= amount."* Not mapped and not mentioned. The rules exist under other titles. For the exact variant the first half is false, because `Vault.assets` is credited nothing (`fee_deposit_exact_credits_tokens_received`).

Fix:
1. Add a split rule per variant. Drive the operation (`vault_deposit_assets_with_fee`, `vault_deposit_assets_with_fee_exact`) with `a + b` on one havoced vault, and with `a` then `b` on a second with equal counts and rate, under the proved `shares_within_assets`. Assume `a + b` fits in 64 bits, log all three fees, assert `fee_a + fee_b >= fee_ab`. Restricting to `shares == assets` isolates the fee rounding from the share rounding; say so if done. Record both as expected failures: genuine issue, any signer, with the numbers of the new counterexamples.
2. Map `fee_deposit*_sends_fee_to_fee_account`, `fee_deposit*_takes_at_most_offered` and `fee_deposit*_credits_tokens_received` to this property as well.
3. If the split rule is not written, the least that is honest is a `partial` entry saying the clause is unchecked and false by reading, with the example above, and the same in the commentary's findings.

**B2. `fee_amount_tracks_fee_tokens` has no `partial` entry, and its rules cover part of it.**
- Both rules assume `assume_separate_fee_account!`. Without it the property fails: with `fee_token_account == vault_assets_account` the fee stays in the vault's account and `fee_amount` is not raised, so it is recorded in neither place. That case is seen only under `fee_account_distinct_from_vault_assets`.
- The `collect_fee` clauses (lowers `fee_amount` by exactly what it pays, pays only recorded fees out of `vault_assets_account`) are not covered here. The first is `collect_fee_pays_stored_fee_once`, on the operation; the transfer has no compiled handler.

Fix (text only): add a `partial` stating both, and map `collect_fee_pays_stored_fee_once`.

**B3. Wrong number in an expected failure.** `fee_deposit_exact_requires_separate_fee_account` says `process_deposit_with_fee_exact(3) succeeds`. Its counterexample (`fee2...exact_requires_separate_fee_account.cex`) has `amount: 0`; the 3 is copied from the plain variant. A deposit of 3 would also succeed, so the finding stands, and I would not have rejected for this alone. Fix (text only): write 0, and add that by reading any amount passes, since nothing compares the two keys (at 0 nothing is transferred).

## Points of judge.md

1. **Code under test: no issue.** Handler rules reach the real loaders and handlers. The other two rules call the program's own operations, and the commentary says so. The four `mock_fn` stand-ins move amounts through `cvlr_solana::token`, so balance assertions are not hollow. The amounts come from the program. `FEE_DEPOSIT` matches `DepositWithFeeContext::load`.
2. **Vacuity and over-assumption: no issue beyond B2.** The two shared invariants are proved. `assume_user_is_not_vault!` repeats a check of both handlers. `assume_separate_fee_account!` is not enforced by the program and is disclosed in the commentary, with violated rules reporting it. `fee_variants_charge_same_fee` compares under the property's own condition; its counterexample shows the condition is satisfiable.
3. **Assertion strength: B1.** `fee <= paid` in `takes_at_most_offered` follows from `paid == net + fee`; it says little beyond `sends_fee_to_fee_account`. `fee_deposit_exact_keeps_fee_out_of_assets` is hollow, and the commentary says so.
4. **Coverage: B1, B2.** All ten titles are mapped or skipped. Skips:
   - `fee_account_state_cannot_block_fee_deposits`: accepted. Closed, frozen and re-created accounts are SPL Token state the model lacks. By reading, the zero-fee transfer is indeed unconditional.
   - `accrued_fees_collectible`: accepted. `collect_fee.rs` is not declared in `processor/mod.rs`.
5. **Loops: no issue.** `loop_iter` 2, no optimistic loop, no trip-count assumption.
6. **Satisfy rules: none.**
7. **`clog!`: no issue that changes a verdict.** `fee_deposit_exact_records_shares_minted` does not log recorded assets, so the price in its counterexample cannot be read.
8. **Expected failures: kinds and actors right; one number wrong (B3).** Checked by hand:
   - `credits_tokens_received`: 3600 in, balance 0 to 3600, assets 0 to 0. `{0, 0}` is `Vault::new`. Fee 0 fits a rate of at most 2 bps. Genuine.
   - `records_shares_minted`: amount 12, user 195 to 197, shares stay 4. Consistent with, for example, fee 0 and 17 to 24 assets. Genuine; `mint_shares` is never called.
   - `requires_separate_fee_account` (both): nothing compares the keys. Genuine, and it needs the vault's configurer, as stated. For the plain variant, update_reward does then count the fee as reward.
   - `variants_charge_same_fee`: rate 2^10 + 31 = 1055. Plain: floor(10 x 1055 / 10000) = 1, net 9, floor(9 x 8 / 9) = 8 shares. Exact: 8 shares, floor(8 x 9 / 8) = 9 assets, fee floor(9 x 1055 / 10000) = 0. Correct. "About rate x rate of the amount" is right: 1,000,000 at 10% gives 100,000 against 90,000.
9. **Granularity: no issue.**

## Non-blocking suggestions (text)

- `fee_account_distinct_from_vault_assets`, `partial`: "is checked in the protocol component" should say that `fee_deposit*_refuses_fee_account_as_user` are VIOLATED there.
- `fee_deposit_rejects_fee_bps_above_100_percent`: say that "no token movement and no Vault change" on failure is the runtime's rollback, as redeem does.
- `deposit_with_fee_exact_effects`: "No other token account changes" is not asserted; add it to `partial`.
- The commentary's findings omit the two skipped properties that fail by reading (the unconditional fee transfer, no way to collect). Name them. `process_collect_fee`, even if compiled, pays from the vault's asset account and not from the fee account.
- "Which accounts may share a key is left open": accounts with equal keys still have separate data in the model, whereas on chain they are one account. Say so.
