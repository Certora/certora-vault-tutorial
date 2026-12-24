REJECT

## Required changes
S1. `rule_update_reward_excludes_pending_fees` (F13): the recorded counterexample is not a state the program can be in. It has shares 2^64-1 > assets 0xfffffffffffffe12, which breaks the proved invariant `solvent`, and fee_bps 2^64-1. It also needs fee_amount = 1, while rule_config_fixed_* show no compiled handler changes fee_amount and the crate has no creation instruction. The status entry says "genuine issue" and its `pre_state` ("one atom of pending fee is booked as assets") does not say how the state arises.
   Fix: (a) add `cvlr_assume!(with_vault(&a[0], solvent))` and rerun, so the counterexample is not insolvent (I expect it still fails, e.g. shares 0, assets 0, fee_amount 1, balance 1); (b) state in `pre_state`, `actors` and the commentary that fee_amount must be non-zero from creation or from a later version, and that no current instruction reaches it; (c) do not label it a plain "genuine issue"; call it latent, as F13's `why` does. Informational severity in findings.py is right.
S2. `slash_moves_exact_amount`: the clause "slash(amount) followed immediately by update_reward leaves Vault.assets == pre-slash assets - amount" has no rule, and there is no `partial` entry. As worded it also needs the balance to equal Vault.assets before the slash; with unbooked tokens update_reward books them and the equality is false.
   Fix: add a `partial` entry saying that it is not run as a sequence, that it follows from rule_slash_moves_exact_amount and rule_update_reward_books_the_real_balance only when the balance was in sync, and that the self-destination breaks it (F11). Or add the sequence rule with that precondition.

## Checklist
1. Code under test: no issue. Rules drive process_update_reward, process_slash, vault_redeem_shares, vault_process_slash and vault_update_reward. Token stand-ins move balances; the deployed balance reader returning 0 is disclosed.
2. Vacuity / assumptions: S1 (a proved invariant not assumed where it matters). `solvent` is otherwise proved with every writer. The self-destination exclusion is stated and has its own rule. slashed <= assets is explained. Sanity basic was on.
3. Assertion strength: no issue apart from S2.
4. Coverage: all 11 properties mapped. S2 is the silent gap.
5. Loops: no issue, optimistic_loop not used.
6. Satisfy rules: no issue, only can-fail probes beside assertion rules.
7. clog: rule_slash_rejects_vault_as_destination logs only the flag; enough to read the failure.
8. Expected failures:
   - rule_slash_not_escapable_by_redeeming_first (F5): genuine. 9/12 is solvent and reachable; redeeming 8 pays 10, and slashing 1 leaves 1 share worth 1 < 11/9. The loss shift is not a rounding artefact (rounding favours the remaining holder). Medium is defensible.
   - rule_slash_rejects_vault_as_destination (F11): genuine. SlashContext has no key comparison, and an SPL self-transfer succeeds as a no-op. Needs the slash admin; informational is right.
   - rule_update_reward_excludes_pending_fees (F13): behaviour real, marking overstated, see S1.
9. Granularity: no issue.

## Notes (not blocking)
- gross_assets_backed: say that the rule mapped to it is the one that fails, and that the equivalence uses only the asset half of rule_backed_*; rule_backed_deposit_with_fee_exact is VIOLATED on the share half (F1).
- "The accounting step." (update_reward_live, slash_live) should say that success of the account checks, PDA match and token transfer is not shown.
- update_reward_assets_monotone: "every Vault field is unchanged" also relies on rule_config_fixed_update_reward (protocol).
