ACCEPT

## Earlier point
- B1: resolved. `rule_mints_at_most_assets_*` asserts `pre assets + shares_to_user <= post assets` for each deposit variant. Run 3: three verified, `deposit_with_fee_exact` violated and marked under F1; `partial` states it.

## Checklist
1. Code under test: no issue. The new rules drive the program's own deposit operations.
2. Assumptions: only `solvent`, which the module proves. No issue.
3. Assertion strength: matches the property's second sentence. No issue.
4. Coverage: every handler named has a step; collect_fee's narrowing is now in `partial`. No issue.
5. Loops: no `optimistic_loop`. No issue.
6. Satisfy rules: none. No issue.
7. clog: vault, amount and effect logged. No issue.
8. Expected failure: genuine. Counterexample read: 0/0 vault, amount 1797, 1797 shares issued, Vault.assets stays 0. An empty vault is an ordinary state. The quoted pre_state matches.
9. Granularity: no issue.

## Notes
- Commentary: the mint rules are stated on the operation's effect (`shares_to_user`), not on the mint supply.
- Commentary: no instruction creates a vault, so the base case covers `Vault::new()` only.
