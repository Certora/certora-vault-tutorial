ACCEPT

The rules and verdicts stand. The two Commentary items below change only `partial` text in the status, not rules, skips or settings; apply them before publishing.

## Commentary to apply

C1. `collect_fee_idempotent_second_call_zero` has no `partial`. The rule shows that the second `vault_collect_fee` computes 0. Say that the handler and its transfer are not compiled, and that "changes nothing" follows from `rule_collect_fee_pays_pending_and_clears` and `rule_collect_fee_changes_only_fee_amount`; add those to the mapping.

C2. `collect_fee_vault_accounting_unchanged` has no `partial`. The rule covers the Vault fields in the state transition. The property also speaks of the shares mint supply and all share accounts, which belong to the uncompiled handler and are not shown. Equal conversions follow from equal shares and assets.

Without these, the two properties read as fully established for `process_collect_fee`, while their neighbours carry the caveat.

## Checklist

1. Code under test: no issue. The rules drive the program's own `CollectFeeContext::load` and `vault_collect_fee`, and the commentary names the narrowing. processor/mod.rs indeed does not declare collect_fee. No harness copy of the handler was written.
2. Vacuity and assumptions: no issue. The rules assume nothing about the vault beyond success of the call. rule_sanity is basic in the submitted run.conf. The transition has no failing path.
3. Assertion strength: no issue beyond C1 and C2. All nine configuration fields, shares and assets are compared. The loader rule asserts signer, admin key, vault assets key and assets mint.
4. Coverage and skips: no issue. All 8 properties are mapped or skipped.
   - `fee_amount_matches_fee_flows`: the part left to protocol exists there (`rule_config_fixed_*`, one per handler, all VERIFIED) and asserts fee_amount equality.
   - writable skip: accepted; the program has no is_writable check and the runtime rejects the write.
   - liveness skip: accepted; the handler is not callable, and findings.py OBS reports it.
   - lamports/owner skip: accepted; no code writes them.
5. Loops: no issue. No optimistic loop and no assumed bound.
6. Satisfy rules: no issue, none here.
7. clog: no issue. The loader and changes-only rules log nothing, but they verify.
8. Expected failures: no issue, none marked and all four rules are VERIFIED. No failing property was reformulated to pass; that pending fees are booked as reward is F13 in rewards_slashing.
9. Granularity: no issue.

## Notes

- Commentary: the token model, PDA stand-in and 256-bit arithmetic listed as "on the path" are not reached by any of these four rules.
