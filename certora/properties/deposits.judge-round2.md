ACCEPT

## Earlier points
- B1: resolved. Exact shares (old rate), exact assets and the fall in the user's balance are asserted; "no other account changes" is in `partial`.
- B2: resolved. Fee received, shares from net at the old rate, and `fee_amount` unchanged are asserted.
- B3: resolved. `a[1].key != a[2].key` is assumed in the fee macro and listed in the commentary.
- B4: resolved. Commentary and `partial` say fee account == user account is not checked.
- B5: resolved. Two rules show a fee deposit succeeds only at a rate of at most 10000; error-versus-panic is in `partial`.
- B6: resolved in `partial`.
- B7: resolved. The F9 rule is mapped and `partial` says so.
- B8: resolved. The skip is replaced by the two maximum-in rules plus `partial`; `OBS` is corrected.
- B9: resolved. The fee macro asserts both counters grow.

## Checklist
1. Code under test: no issue. Expected values are computed with the program's own conversions on a copy of the pre-state.
2. Assumptions: no issue. The new `.unwrap()`s on expected values repeat computations the handler already completed, so they prune nothing. The new account assumption has its own rule for the excluded case.
3. Assertion strength: no issue.
4. Coverage: no issue; omissions are in `partial`, apart from the notes.
5. Loops: no `optimistic_loop`. No issue.
6. Satisfy rules: unchanged; probe has its control. No issue.
7. clog: no issue.
8. Expected failures: the 16 violated rules of run 3 equal the 16 marked; all genuine, none overstated.
9. Granularity: no issue.

## Notes
- Commentary: the saved deposits counterexamples date from run 2. The rules' failing assertions still apply, but `rule_deposit_with_fee_exact_books_what_moved` has since gained an assumption, so the values quoted may differ from those at the run 3 link.
- Commentary: `partial` could add that monotonicity (a) is proved on the conversion, not on the fee variants' net amount, and that the fee-account rule drives `deposit_with_fee` only.
- Commentary: F8's 4750 bps example can be read as rounding; the 10% example now in `findings.py` is clearer and is missing from the commentary.
