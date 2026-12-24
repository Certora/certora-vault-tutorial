REJECT

## Blocking

B1. **`deposit_moves_exact_tokens` is not established.** The rules assert only that differences agree with each other (d assets == d vault balance, d shares == d supply == d user shares). Nothing asserts that the difference equals `amount`, that `user_assets_account` fell by `amount`, or that the shares equal `convert_assets_to_shares(amount)` at the old rate. A handler that took half of `amount` would pass. `partial` mentions only the token model.
   Required, for `process_deposit`: assert `post.assets - pre.assets == amount`, `user_pre - user_post == amount`, and shares minted == `convert_assets_to_shares(amount)` on the pre-state vault. "No other token balance changes" needs a rule or a `partial` entry.

B2. **`deposit_with_fee_split_conserves_amount` is reported complete but is not.** `rule_fee_split_conserves_amount` does not check that shares minted equal `convert_assets_to_shares(net)` at the pre-deposit rate; no rule does. `fee_amount` unchanged is proved only in `protocol` (`rule_config_fixed_deposit_with_fee`) and is not referenced. Required: assert both, or state them in `partial`.

B3. **`rule_deposit_with_fee_books_what_moved` is green for a case that is false on chain.** Its doc comment says the fee account "is assumed to be a third account"; there is no such assumption. With `a[1].key == a[2].key` the harness holds two separate data buffers for one key, so the fee goes to `a[2]`'s copy and the vault balance `a[1]` does not show it. On chain the vault balance would grow by net + fee and `Vault.assets` by net, so the assertion fails (this is F12). Required: `cvlr_assume!(a[1].key != a[2].key)` in `books_what_moved_fee!`, and list it in the commentary.

B4. **False statement on the fee split's exclusions.** The commentary says two coinciding accounts "have their own rule". That holds for vault == fee account only. Fee account == user account (`a[2] == a[5]`, the fee recipient depositing from the fee account) is assumed away and has no rule; there the user's balance falls by net, not by `amount`. Required: correct the sentence and add the case to `partial`.

B5. **`fee_bps_bound_and_fee_computation_total` has no `partial` entry, but its first sentence is not proved.** The rule drives `FeeBps` alone, not either deposit. "Fail with an error, never a panic" cannot be shown, because under `certora` the `require_le!` in `FeeBps::try_from` panics. Required: for both fee deposits, a rule that success implies `fee_bps <= 10000`, plus a `partial` entry saying error-versus-panic is not checked.

B6. **`deposit_arithmetic_overflow_errors` leaves out `deposit_with_fee_exact` silently.** The property says "every deposit variant". That variant does no addition on the counters, so it never returns MathOverflow for an overflow of Vault.shares or Vault.assets (consequence of F1). `partial` also omits "no panic" and "state unchanged on failure". Required: state all three, citing F1 for the first.

B7. **`exact_variants_mint_same_shares` is shown green although its acceptance clause is known to be false.** `deposit_with_fee_exact` accepts amounts `deposit_with_fee` rejects: 1 atom on a 1/2 vault with fee 0 (cex of `rule_nonzero_deposit_with_fee_exact`). "Compared where both succeed" hides this; the "shared zero guards" exception does not apply, as this variant has no guard. Required: map `rule_nonzero_deposit_with_fee_exact` to the property, or say in `partial` that the clause fails by F9.

B8. **The skip reason of `user_stated_bounds_on_deposit_and_redeem` is wrong in part.** It says no handler takes a maximum-in argument. In both exact variants `amount` is one, and `rule_exact_deposit_takes_at_most_amount` and `rule_fee_exact_deposit_takes_at_most_amount` prove it holds. Required: map those two rules, with `partial` saying the minimum-shares and minimum-assets bounds do not exist in any signature. Correct the same sentence in `OBS` of `findings.py`.

B9. **`deposit_monotone_counters` for `deposit_with_fee` rests on an unstated step.** `rule_nonzero_deposit_with_fee` is about the returned effect and the books rule about equal differences; neither asserts that the counters grew. Required: assert `post.shares > pre.shares` and `post.assets > pre.assets` in `books_what_moved_fee!` (the `_exact` instance is already an expected failure) or in `mints_nonzero!`.

## Checklist

1. Code under test: no issue. Every rule drives program functions; `inflation` only sequences them. Economic rules use operations/, which the commentary says. The token model really moves balances. PDA stand-in: no rule asserts a PDA match.
2. Vacuity / assumptions: `solvent` is proved by a step for every writer. `rule_sanity` was `basic`, and success is witnessed for each deposit handler here or by `rule_vault_owner_checked_*`. Missing assumption: B3. Excluded case: B4.
3. Assertion strength: B1, B2, B9.
4. Coverage and skips: B5, B6, B7, B8.
5. Loops: no `optimistic_loop`, no bounded trip count. No issue.
6. Satisfy rules: the unreachable probe has a reachable control and no summary, PDA or CPI on its path; `rule_probe_donation_reaches_no_shares_state` shows the way in. No issue.
7. clog: adequate. No issue.
8. Expected failures: all 16 (the same set as the violated rules) read against their counterexamples and the code; none is an artefact and no severity is overstated.
   - F1, F2, F3, F4, F6, F7, F9: genuine, from states ordinary users can reach. I recomputed the native figures of F1, F2, F4 and F7 and they are right.
   - F8: genuine; see N1 for the example.
   - F11: needs the owner or delegate of the vault token account to sign, which a PDA owner cannot; the marking says so and it is informational.
   - F12: needs a misconfigured vault; marked as trusted party.
9. Granularity: no issue.

## Notes (commentary)

- N1. F8's example for the exact variant can be read as rounding: `deposit_with_fee(4)` at 4750 bps also charges 1 on 3 net. A clearer one: 1000 bps, 1:1 vault, amount 1000: 900 net in both, fee 90 against 100.
- N2. Several markings quote another rule's counterexample. For example, `rule_deposit_with_fee_exact_books_what_moved` failed at 1/2 with vault balance 1, below Vault.assets, not at 4/6. The defect does not depend on that balance; quote each rule's own values.
- N3. `partial` should add: monotonicity (a) is proved on `convert_assets_to_shares`, not on the fee variants' net amount; the fee-account rule drives `deposit_with_fee` only.
- N4. The commentary should repeat from `model.rs` that a delegate signing for the user is not modelled.
- N5. The native replays are in `programs/vault/tests/findings_replay.rs` (read, not run) and match the figures quoted. Name the file in the commentary. They drive operations/, not the handlers.
