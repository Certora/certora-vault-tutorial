ACCEPT

All 18 rules are VERIFIED in `certora/logs/inv2.out`, matching `last_full_job.verdicts`. The writer lists are complete, the induction is valid, and `expected_failures` is empty. No blocking issue.

1. **Code under test: no issue.** The bases drive `crate::state::Vault::new`. Fourteen steps drive the seven compiled handlers through their loaders; `update_reward` only adapts a signature. The two `*_collect_fee` steps drive `crate::operations::vault_collect_fee`, and the commentary says that its handler is not compiled. The predicates use the program's own getters. The four SPL stand-ins write only token accounts and mints, never the vault, so they cannot hide a change to the fields the invariants read. The calls they drop (balance too low, overflow) are ones SPL Token fails.
2. **Vacuity and over-assumption: no issue.**
   - Writers, checked by grep: `shares` is assigned only in `mint_shares` and `burn_shares`, `assets` only in `add_token` and `del_token`, `fee_amount` only in `clear_fee_amount`. The callers are those listed in `invariants.rs`. Every `get_mut` is in a handler with a step or in the uncompiled `process_collect_fee`.
   - Each step assumes only its own invariant and the account sizes, so the induction does not lean on an unproved fact.
   - Every handler's success is reachable under stronger assumptions: `*_requires_program_owned_vault` (protocol) is VIOLATED after a successful call for all seven.
   - The vault's exact length is a bare assumption, stated in the commentary with what it leaves out.
3. **Assertion against property: no issue.** The same predicate is read back from the account's data after the call.
4. **Coverage: no issue.** Both titles are mapped with all seven named handlers, a base and the collect-fee operation. Nothing is skipped. See the notes for `partial`.
5. **Loops: no issue.** `loop_iter` 2, no `optimistic_loop`, no trip-count assumption.
6. **Satisfy rules: no issue.** None.
7. **`clog!`: no issue.** The counts and the stored fee are logged before each assertion.
8. **Expected failures: no issue.** None marked, none violated. By reading, both invariants hold: deposits round shares down and `deposit_exact` books at least one asset per share, redeem and slash end in `check_invariant`, a reward only raises assets, and nothing raises `fee_amount`.
9. **Granularity: no issue.** One macro, one invariant per rule.

**Blocking issues:** none.

**Non-blocking suggestions (report text only)**
- Commentary: `no_fee_is_stored` has no `partial` entry, although it has the same limit as `vault_solvency_all_instructions`: `collect_fee` is checked on the operation only. Repeat it there.
- Commentary: put the limit of both base cases in `partial` too. "A new vault" means `Vault::new`; no instruction creates a vault, so a deployment that writes other initial values is outside the proof. Today only the commentary says this.
- The commentary's warning that these invariants are blind to `process_deposit_with_fee_exact` recording nothing and to `process_deposit_exact` receiving less than it records is correct and should stay in the report.
