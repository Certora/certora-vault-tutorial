ACCEPT

Read against job 75932168 (red3: 14 rules, all VERIFIED). Its snapshot has the current `redeem.rs`, `invariants*` and program source. `redeem.rs` is unchanged since round 1.

## Round 1 blocking issue
- **B1: resolved.** The `partial` of `full_redemption_leaves_no_residue` says the payout bound is assumed by the stand-in and false after `process_deposit_exact`, and that the excess shares after `process_deposit_with_fee_exact` cannot be redeemed, naming both violated protocol rules. The commentary no longer says "No findings" and explains both states. The report's property table carries the same text.

The round 1 suggestions for the status file were applied too: panic, zero amount and stand-in caveats; the pro-rata rule mapped to the exact effects; a `partial` for the split rule.

## Points of judge.md
1. **Code under test: no issue.** Every rule drives `process_redeem_shares`.
2. **Vacuity and over-assumption: no issue.** Remaining assumptions are program checks, proved invariants, or stated in `partial`.
3. **Assertion strength: no issue.**
4. **Coverage: no issue.** All ten titles are mapped or skipped; the skip is accepted.
5. **Loops: no issue.** `loop_iter` 2, no optimistic loop.
6. **Satisfy rules: no issue.** The probe's stand-in caveat is now stated.
7. **`clog!`: no issue.**
8. **Expected failures: none marked.** The properties that rest on a stand-in say so.
9. **Granularity: no issue.**

## Report finding F2: accurate, critical is right
- 6 shares / 15 assets, `process_deposit_exact(12)`: floor(12 x 6 / 15) = 4 shares, 10 assets booked, 4 tokens paid. Redeeming 4 of 10 shares of 25 assets pays 10. The vault then records 15 and holds 9.
- Four rounds of 1000 on 1000 shares / 2000 tokens: each pays 500 for 500 shares and redeems 1000. The balance goes 2000, 1500, 1000, 500, 0, while the record stays at 1000 / 2000.
- `process_update_reward` does then fail on the subtraction until the balance is made up.

## Non-blocking
None.
