ACCEPT

Read against job 8ec767ce (fee4: 19 rules, 12 VERIFIED, 7 VIOLATED). Its snapshot has the current `fee.rs`, `invariants*` and program source. Compared with round 1, `fee.rs` only gained the split macro and its two rules; `invariants/state.rs` changed in a comment only.

## Round 1 blocking issues
- **B1: resolved.** Both split rules exist, drive the program's two operations on twin vaults, and assume only the proved `shares <= assets`, equal counts and rate, and a sum within 64 bits. The debit rules are now mapped, and the `partial` says where the equality fails for the exact variant.
- **B2: resolved.** The `partial` states the separate-account assumption, names the violated rules, and leaves out the uncompiled transfer.
- **B3: resolved.** The amounts are now 12 (plain) and 0 (exact), as in the counterexamples.

## Points of judge.md
1. **Code under test: no issue.** The new rules call `vault_deposit_assets_with_fee` and `vault_deposit_assets_with_fee_exact`; the commentary says they drive operations.
2. **Vacuity and over-assumption: no issue.** Both new rules have concrete counterexamples.
3. **Assertion strength: no issue.** `fee_a + fee_b >= fee_ab` is the property's clause.
4. **Coverage: no issue.** All ten titles are mapped or skipped, with their gaps stated.
5. **Loops: no issue.** Unchanged.
6. **Satisfy rules: none.**
7. **`clog!`: no issue.** Parts, rate, counts, fees and net amounts are logged.
8. **Expected failures: no issue.** New ones recomputed:
   - Plain, 77.5%, 8 shares / 12 assets: 15 pays floor(11.625) = 11; 5 pays 3 and 10 pays 7, so 10.
   - Exact, 0.15%, 5 / 7: 671 takes 669 and pays floor(1.0035) = 1; 668 takes 666 and pays floor(0.999) = 0; 3 takes 2 and pays 0.
   - Kind and actors are right. The other five are unchanged in substance from round 1.
9. **Granularity: no issue.**

## Report findings
- **F1: accurate, critical is right.** 100/100, deposit 50, update to 100/150, redeem 50 for 75: profit 25, leaving 50 recorded shares and 75 tokens. The prover's case (dep5, 1 share / 1 asset, funds 1991 to 1992) takes 1 token. In an empty vault the recorded count stays 0, so the minted shares cannot be redeemed.
- **F7: numbers right, low is right.** One phrase is loose, see below.

F2 is covered in `redeem.judge-round2.md`.

## Non-blocking (text only)
- Commentary: "less than one base unit per deposit" (F7 and the reason of `fee_deposit_exact_split_never_lowers_fee`) is exact for the plain variant. For the exact variant it holds relative to the assets taken. The total fee can fall by more, because splitting can also buy fewer shares: 1 share / 1000 assets at 10%, 2222 takes 2000 and pays 200, while 1110 + 1112 take 1000 and pay 100. That is a smaller deposit, not a gain. Suggested: "by less than one base unit per deposit, for the same assets taken".
- Commentary: the F1 example assumes a fee rate of 0. Say so; a fee reduces the profit.
