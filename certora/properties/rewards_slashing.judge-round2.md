ACCEPT

## Earlier points
- S1 resolved in substance. The rule assumes `solvent` and fee_bps <= 10000. The new counterexample (shares 0, assets 0, fee_amount 1, balance 3) is solvent. `pre_state`, the commentary and findings.py say that a non-zero fee_amount can only come from vault creation or a later version, and that the issue is latent. Severity stays informational.
- S2 resolved. New rule_slash_survives_update_reward is VERIFIED at handler level; its synced-vault and other-destination assumptions are in `partial` and the commentary.
- Notes on gross_assets_backed and the accounting-only scope resolved.

## Checklist
1. Code under test: no issue. 2. Vacuity/assumptions: no issue; sanity basic on. 3. Assertion strength: no issue. 4. Coverage: all 11 properties mapped, gaps declared. 5. Loops: no issue. 6. Satisfy rules: no issue. 7. clog: no issue. 8. Expected failures: F5 and F11 genuine; F13 real behaviour, latent, disclosed. rewards_slashing.3.res (8 VERIFIED, 3 VIOLATED) matches the status file. 9. Granularity: no issue.

## Notes (not blocking)
- Commentary: F13's `kind` is still "genuine issue" (gen_status.py hardcodes it). The report must keep the word latent beside it.
- Commentary: name the fee_bps <= 10000 assumption. It only narrows a rule that fails, so it hides nothing.
