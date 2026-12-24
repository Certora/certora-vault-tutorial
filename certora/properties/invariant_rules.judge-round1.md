REJECT

## Blocking

B1. **Half of the property has no rule, is not in `partial`, and is false for one variant.** `vault_solvency_shares_le_assets` also says: "No deposit variant mints more shares than the assets it adds to Vault.assets." No rule here or in a sibling module asserts it. Preserving `shares <= assets` does not imply it: 5/10 -> 8/11 (3 shares for 1 asset) keeps `solvent`. `process_deposit_with_fee_exact` breaks it: it mints `shares_to_user > 0` and adds 0 to `Vault.assets` (F1; deposits cex: supply 1 -> 3, Vault.assets 2 -> 2). `rule_solvent_deposit_with_fee_exact` is green only because the function writes neither counter. The module therefore reports a fully proved property that the program violates.
   Required: one rule per deposit variant, assuming `solvent`, asserting `e.shares_to_user <= post.assets - pre.assets` (on the operation, or on the handler with the supply difference). Three should verify; the `with_fee_exact` one goes in `expected_failures` under F1. Until it runs, `partial` must state the omission and that F1 violates it.

## Checklist

1. Code under test: no issue. Seven rules drive the program's handlers; `rule_solvent_collect_fee` drives `vault_collect_fee` because `processor/collect_fee.rs` is not compiled, and the commentary says so. Math stand-in is the program's own certora variant with exact integers. The token model does not affect the asserted counters, except the balance `update_reward` reads, which is arbitrary. PDA stand-in returns any address or an error: no issue.
2. Vacuity / assumptions: no issue. The only assumption is the induction hypothesis. `rule_sanity` was `basic`. Violated rules in sibling modules (`rule_vault_owner_checked_*`) show that every deposit variant and slash can return success.
   Writers listed in `invariants.rs` match the code (mint_shares, burn_shares, add_token, del_token callers); none is missing.
3. Assertion strength: exact for the first sentence of the property; B1 for the second.
4. Coverage: all handlers named have a step. B1.
5. Loops: no `optimistic_loop`, no trip-count assumption. No issue.
6. Satisfy rules: none. No issue.
7. clog: pre and post are logged. No issue.
8. Expected failures: none declared; one is missing (B1).
9. Granularity: no issue.

## Notes (commentary)

- N1. `partial` is empty although `process_collect_fee` is in the property's handler list and only its state transition was driven; repeat the caveat there.
- N2. Say that no instruction creates a vault, so the base case covers `Vault::new()` only and the invariant is assumed of any vault created outside the crate.
