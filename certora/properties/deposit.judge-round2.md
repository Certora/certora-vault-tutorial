ACCEPT

All five blocking issues of round 1 are resolved. The status verdicts match `certora/logs/dep5.out` for all 60 rules, every VIOLATED rule is marked, and every rule is mapped to a property.

## Round 1 blocking issues

- **B1, B2: resolved.** The reward-capture macro assumes a separate fee account and `held + funds` within `u64`. The new counterexamples can occur: 6/9 with 12 deposited gives 8 of 14 shares; 6/10 gives 7 of 13 shares for 7 tokens; 6/13 with 14 gives 3 of 9; the fee-exact one gives 1 share while 7 stay recorded, and 1/7 of the balance comes back.
- **B3: resolved.** Both exact variants now name the division by zero in `convert_shares_to_assets(0)`.
- **B4, B5: resolved.** `partial` states the unchecked bound, the redeem-before-slash clause and the account-check clause, and what it says by reading is true.

## Points of judge.md

1. **Code under test.** No issue.
2. **Vacuity and over-assumption.** No blocking issue. The new assumptions are stated in the commentary. See C1.
3. **Assertion strength.** No issue.
4. **Coverage.** No issue. All titles are mapped, and gaps are in `partial`.
5. **Loops.** No issue.
6. **Satisfy rules.** No issue. The controls are reached, and the liveness text now says "only in the model".
7. **`clog!`.** No issue.
8. **Expected failures.** No issue. Recomputed: donation 4/4 + 32, deposit 12 -> 1 share worth 9; 13/13 + 7, deposit 6 -> 3 shares worth 4; 11/11 + 124,402,979, deposit 16,777,206 -> 1 share worth 11,765,016, loss 5,012,190 (30%); 7/7 + 2,499,994, deposit 1,000,000 -> 2 shares worth 777,778 (22%); empty update 1/1, deposit 1 -> 2 back.
9. **Granularity.** No issue.

## Report findings

- **F3: accurate.** The holder of the 11 shares ends with 11/12 of 141,180,196, a gain of 5,012,189 after rounding. Medium is fair.
- **F4: accurate.** The depositor's gain is exactly 8/14 of the reward. Medium is fair.
- **F5: accurate.** Only a slash to zero assets reopens the vault. Medium is fair.
- **F6: numbers and severity accurate.** See C3 and C4.
- **F8: accurate.** 12 at 14/15 is quoted 11 and gets 6 at 14/26. Low is fair.
- **F9: accurate**, and rightly a design question.
- **F14: accurate.** The guard in `mint_shares` closes it once F1 is fixed. Informational is fair.

## Non-blocking, text only

- **C1. Commentary:** `deposit_exact_gains_nothing_from_empty_update` is VERIFIED partly because of F2. When the deposit books more than it transfers, the balance is below the recorded assets, `process_update_reward` fails, and the rule drops that run. Say that it does not show the variant safe; see `deposit_exact_then_redeem_never_profits`.
- **C2. Commentary:** `donation_strands_assets_in_empty_vault` starts with the tokens already in the account and runs only `process_update_reward`. The status says it performs the transfer.
- **C3. Report, F6:** "for 4" is the amount booked. Until F2 is fixed, `process_deposit_exact` takes 3 tokens for those 3 shares.
- **C4. Report, F6 and F2:** `deposit_exact_never_dilutes_holders` counts tokens received, so it also fails because of F2, and fixing F6 alone does not close it. List it under F2 too, as the protocol commentary does.
- **C5. Report, F3:** the fix "offer only exact deposits" needs F1 and F2 fixed first. Say so.
- **C6. Status, `deposit_exact_honours_earlier_quote`:** the counterexample starts with 13 tokens held against 15 recorded. Say so instead of "books the balance as it is".
