ACCEPT

Checked against job 778a7455 (`certora/logs/inv3.out`): all 18 rules VERIFIED, equal to the status file, nothing marked expected-to-fail. The job's source snapshot has the same `invariant_rules.rs`, `invariants.rs`, `invariants/*` and program sources as the working tree, and it ran with `rule_sanity: basic`.

1. Code under test: no issue; rules unchanged since round 1.
2. Vacuity and over-assumption: no issue. The writer lists are still complete, and each step assumes only its own invariant and the account sizes.
3. Assertion against property: no issue.
4. Coverage: no issue. Both titles now state in `partial` that the base case is `Vault::new` and that `collect_fee` is checked on the operation, as suggested in round 1.
5. Loops: no issue.
6. Satisfy rules: none.
7. `clog!`: no issue.
8. Expected failures: none, none needed.
9. Granularity: no issue.

**Blocking issues:** none.

**Non-blocking suggestions:** none for this module. Notes on the report are in `reward_slash.judge-round2.md`.
