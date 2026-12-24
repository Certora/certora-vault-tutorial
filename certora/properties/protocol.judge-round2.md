ACCEPT

Checked from the files on disk: specs/protocol.rs, status, commentary, findings.py, protocol.3.res and the saved counterexamples.

## Round 1 points

- R1 resolved. Five `rule_assets_backed_*` rules assume only `assets <= balance` and the genuine-account facts, and all are VERIFIED. With `rule_backed_update_reward` and `rule_backed_slash` they cover every compiled handler, and the update_reward property maps to them. Commentary and partial say that shares = supply is not a program-wide invariant.
- R2 resolved. The partial says the property does not hold and names the self-transfer and PDA differences. The token program key is asserted in `accounts_tied!` at the right index for each handler (7 or 8), and verifies.
- R3 resolved. The shares-mint partial states the missing PDA checks. The slash mint check is now a rule, VIOLATED, reported as F14 and mapped to the assets-account property.
- R4 resolved. The partial says the fee_exact share-price rule passes only because of F1.
- R5 resolved. Each failed rule has its own pre-state, and the numbers match the counterexamples: F1 0/0 with 833 minted, failing on the share assertion while the asset assertion holds; F7 10/12 to 14/16 (168 > 160).
- R6 resolved. The signer-seeds skip names the part that is proved, and OBS lists the unchecked token account and mint fields.

## Checklist

1. Code under test: no issue. New rules drive program handlers.
2. Vacuity and assumptions: no issue. The bare assumptions are stated in the commentary, including unmodelled delegates.
3. Assertion strength: no issue.
4. Coverage and skips: no issue.
5. Loops: no issue.
6. Satisfy rules: no issue, none here.
7. clog: no issue. The new rules log what they compare.
8. Expected failures: no issue. F14 is genuine by reading: SlashContext::validate never reads assets_mint. Informational is right, and its reason says no loss is shown. F10 discloses the runtime write protection.
9. Granularity: no issue; the asset side has its own verdicts.

## Commentary notes

- `vault_counters_backed_by_token_state`: "the asset half holds for every handler" rests, for fee_exact, on `rule_assets_backed_deposit_with_fee_exact`. Cite it in the partial.
- F14: "every other handler" should read "every other handler that takes the mint"; update_reward takes none.
