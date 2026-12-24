ACCEPT

## Earlier points
- R1 resolved. `partial` and the commentary state that the share clause is false after a full exit, with the 4/6 values. New rule_full_exit_then_deposit_no_asset_gain is VERIFIED; it drives program operations, assumes only `solvent` and shares > 0, and compares the second exit's payout with the first's.
- R2 resolved. round_trip! now asserts r.assets_to_user <= d.assets_to_vault; all three variants VERIFIED.
- Notes resolved: other share accounts, alias refusal by mint match, monotonicity in assets, the short-account panic and the accounting-only scope are all in `partial`.

## Checklist
1. Code under test: no issue. 2. Vacuity/assumptions: no issue; `solvent` is proved, sanity basic on in the latest run. 3. Assertion strength: no issue beyond the declared parts. 4. Coverage: all 11 properties mapped, gaps declared. 5. Loops: no issue. 6. Satisfy rules: no issue, probes sit beside assertion rules. 7. clog: no issue. 8. Expected failures: none, 16/16 VERIFIED in redemption.3.res, matching the status file. 9. Granularity: no issue.
