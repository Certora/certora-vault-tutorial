REJECT

The rules drive program code and the bugs they report are real. The rejection is about what the report would say: two reported counterexamples cannot occur, two reasons name the wrong cause, and two property parts are uncovered without being stated.

## Blocking issues

**B1. `fee_deposit_never_captures_earlier_rewards`: the counterexample cannot happen, and its explanation is wrong.**
- The trace has amount 5, `funds` 2 read *before* the deposit, minted 2, `funds_after` 3. At a price of one, net is 2 and the fee is 3. The user needs 5 tokens and has 2.
- It only works if the fee account has the same key as the user's account. The token model then skips the fee transfer without a balance check. SPL Token checks the balance before its self-transfer shortcut and fails with InsufficientFunds. `2 - 2 + floor(2*20/12) = 3` confirms that no fee moved.
- The status text "funds 2 to 3 (after the deposit was paid from them)" is false.
- The defect itself is real. With `fee_bps` 0, vault 10/10, 18 held: deposit 5, get 5 shares, update to 23 assets / 15 shares, redeem `floor(5*23/15) = 7`. Profit 2.
- Fix: add `assume_separate_fee_account!(accounts, $at)` to `never_captures_earlier_rewards!`, rerun, and take `pre_state` from the new counterexample. List the assumption in the commentary.

**B2. `deposit_exact_never_captures_earlier_rewards`: the counterexample needs more tokens than a mint can issue.**
- The user holds 2^64 - 2 and the vault 3, together 2^64 + 1. An SPL mint's supply is a `u64`.
- The defect is real at small sizes: vault 1/1, 3 held, deposit 1, get 1 share, update to 4 assets / 2 shares, redeem 2. Profit 1.
- Fix: in the same macro assume `(exact(held) + exact(funds)).is_u64()`, rerun with B1, and replace `pre_state`.

**B3. `deposit_exact_possible_without_shares` and `fee_deposit_exact_possible_without_shares`: wrong cause.**
- Both reasons say that `mint_shares` refuses zero. Neither call gets that far. With shares 0 and assets > 0, both operations call `convert_shares_to_assets(0)`, which divides by `num_shares() == 0` in `mul_div_floor` and returns `MathOverflow`.
- `vault_deposit_assets_with_fee_exact` never calls `mint_shares` at all, as the entry for `fee_deposit_exact_rejects_zero` itself says.
- A reader who relaxed the `mint_shares` guard would not fix these two.
- Fix: give the division by zero as the reason for both. The reason is right for `process_deposit` and `process_deposit_with_fee`.

**B4. `user_bounded_slippage_on_deposit_and_redeem`: `partial` is wrong and incomplete.**
- It says the exact variants' "less than one share" bound is covered by `exact_deposits_charge_full_share_value`. That property bounds the other side: it asks that the user is charged *at least* the shares' value (and it is VIOLATED). It does not show that the user's shares are worth what was paid.
- The clause "Redeeming just before a slash must not shift the slash loss onto the holders who stay" has no rule in any module and is not mentioned.
- Fix: drop the false sentence and say that the bound is not checked for the exact variants, or add rules for them. State the redeem-before-slash clause as not checked, or add a rule (redeem, then slash, against slash, then redeem).

**B5. `deposit_variants_agree`: the account-check clause is dropped silently.**
- The property ends "All deposit variants apply the same account checks, including rejecting the vault assets account as the source." `partial` does not mention it, and the mapped rules run on operations, which see no accounts.
- The clause is false in the program: `process_deposit` has its self-transfer check commented out (protocol: `deposit_refuses_vault_as_user`, VIOLATED), and `DepositContext` checks the two PDAs while `DepositWithFeeContext` does not.
- Fix: state in `partial` that this clause is not checked here, name `deposit_refuses_vault_as_user` for the source account, and say that the PDA difference is seen in the source only, because derived addresses are unconstrained in the prover.

## Points of judge.md

1. **Code under test.** No issue. Every rule calls a `process_*` handler, a `vault_*` operation or a `Vault` conversion. The four `mock_fn`s replace only the SPL wrappers, move the amounts they are given, and are disclosed with their cost. Operation-level rules are named as such.
2. **Vacuity and over-assumption.** No blocking issue beyond B1 and B2, which are missing assumptions. `shares_within_assets` and `no_stored_fee` are proved by 18 VERIFIED rules. `supply == shares` is kept by every handler except `process_deposit_with_fee_exact`, as stated (protocol, pro2). The user/vault separation is justified. The commentary's proof for `deposit_exact_keeps_value_after_donation` is right: `(A+a)*s >= a*(S+s)` is `A*s >= a*S`, true for `a = floor(s*A/S)`. The two fee-exact rules verified against an unchanged record carry the needed caveat.
3. **Assertion strength.** No blocking issue. See S4.
4. **Coverage.** B4, B5. The other titles are mapped, and the parts left to `protocol` and `fee` exist there.
5. **Loops.** No issue. `loop_iter` 2, no `optimistic_loop`, termination asserts passed.
6. **Satisfy rules.** The expected-to-fail probes have controls through the same path, and the source confirms the block (cause: B3). See S3.
7. **`clog!`.** No issue. The asserted values are logged.
8. **Expected failures.** B1, B2, B3. I recomputed the others and they match, for example: credits 14/26, 12 -> 6 shares, 11 booked, 6 received; round trip 6/15 -> 4 paid, 10 returned; donation loss 9,616,498 of 10,488,341 (8.3%); fee variant 625,002 of 1,000,003 (37.5%); capture 6/11 with 33 held -> 22 for 12; fee-exact capture 6 -> 12. Actors are right.
9. **Granularity.** No issue. One macro per claim, one instance per handler.

## Non-blocking suggestions

- **S1.** Several `pre_state`s credit the whole price jump to the donation, but most of it was already waiting in the account: `deposit_honours_earlier_quote` donates 1 (43 waiting), `deposit_exact_honours_earlier_quote` 13 (28 waiting), `deposit_keeps_value_after_donation` 1 (77 waiting), `deposit_loses_under_one_percent_to_donation` 15 (15,155,635 waiting). Say so.
- **S2.** `fee_deposit_keeps_value_after_donation` starts underfunded: 17 after a donation of 15 means 2 tokens held against 10 recorded. A fully backed vault with 7 donated gives the same loss; say that.
- **S3.** `deposit_liveness_in_solvent_vault` says the handlers are "shown able to succeed". Add "in the model": the path crosses the token stand-ins and an unconstrained `create_program_address`.
- **S4.** `*_refused_when_fee_configured` asserts refusal, while the property also allows charging the same fee. Say that the source charges none, and that the commented-out check makes this a design question for the team.
- **S5.** `donation_strands_assets_in_empty_vault` runs only `process_update_reward`, from an empty vault whose account already holds tokens. The status and the doc comment say it also performs the transfer.
- **S6.** In the commentary's findings list, `*_keeps_value_after_donation` and `*_loses_under_one_percent_to_donation` also match VERIFIED rules. Name the violated ones.
