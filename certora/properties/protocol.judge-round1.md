REJECT

## Required changes

R1. `update_reward_live_when_balance_below_assets` is claimed but not established (checklist 2, 3, 9).
- `partial` says the rules show that "the bad state is not reached by these handlers". The five `backed_step!` rules assume `pre.shares == supply_pre` as well as `pre.assets <= balance_pre`. The first is not an invariant of this program: `rule_backed_deposit_with_fee_exact` is an expected failure because that handler breaks it (F1). After one fee_exact deposit with nonzero shares, the hypothesis of every other deposit/redeem step is false, so the asset-side induction does not cover the states that follow.
- `assets <= balance` for `deposit_with_fee_exact` has no green verdict anywhere. Both claims sit in one rule whose verdict is VIOLATED, and `rule_deposit_with_fee_exact_books_what_moved` (deposits) is VIOLATED too.
- Fix: for the five handlers, prove `assets <= balance` in rules of their own that assume only `pre.assets <= balance_pre` (plus the genuine-account assumptions). Prove `shares == supply` separately; only fee_exact should fail there. Map the update_reward property to the asset-side rules. By reading, the asset side should verify for all five.
- State in the commentary and in the partial of `vault_counters_backed_by_token_state` that `shares == supply` is not an invariant of the program as a whole: each other handler preserves it, fee_exact does not.

R2. `deposit_variants_enforce_same_account_checks` hides a known violation (3, 4, 8).
- The property lists "user_assets_account differs from the vault assets account" for all variants. `process_deposit` has that check commented out; the other three have it. `rule_deposit_rejects_vault_as_source` (deposits) is VIOLATED for this (F11), while the three siblings verify. The mapping has only green rules, and `partial` mentions only the PDA difference.
- The property also lists "spl_token_program is the SPL Token id". No rule in any module asserts it, and `partial` does not say so, although `SplTokenProgramInfo::try_from` is analysable program code.
- Fix: map (or cite) the four `*_rejects_vault_as_source` rules, say in `partial` that the property does not hold, for the self-transfer check and the PDA checks, and add the token-program key assertion to `accounts_tied!`.

R3. Two partials withhold missing checks.
- `shares_mint_validated_identically_everywhere`: "the PDA half is not modelled" reads as a tool limit. By reading, `RedeemSharesContext` and `DepositWithFeeContext` never call the shares-mint PDA check, and `DepositContext` does. So "redeem accepts exactly the accounts deposit accepts" is false. Say so, as the neighbouring entry does for the assets account.
- `vault_assets_account_validated_identically_everywhere`: the property requires `assets_mint == Vault.assets_mint` on every outbound path including slash. Slash never compares it. This entry does not say so (only `token_movements_only_in_assets_mint` does). State it here. A slash rule on that key would be better: it needs no PDA reasoning.

R4. A green rule that is green because of a defect (1, 3).
- `rule_share_price_deposit_with_fee_exact` verifies only because the handler writes neither counter (F1). Say so in the partial of `share_price_never_decreases_except_by_slash`, or it reads as evidence that this deposit is priced safely.

R5. Expected-failure accounts that belong to other rules (8).
- `rule_backed_deposit_with_fee_exact`: `pre_state` describes a deposit, update_reward, redeem sequence. The rule runs one handler call. That trace is `rule_fee_exact_deposit_not_claimable_by_others`.
- `rule_share_price_deposit_exact`: `pre_state` describes two deposits and an exit. That is `rule_repeated_exact_deposits_no_profit`.
- There is no saved counterexample in logs/prove for either rule or for the `vault_owner_checked` rules. Read them and record each rule's own pre-state, and which of the two assertions fails in the backed rule.

R6. Skip reasons (4).
- `pda_signer_seeds_scoped`: "there is no code to check" is wrong for the clause "every CPI targets the SPL Token program id checked by address". The loaders check it. Cover it with the assertion from R2 and narrow the reason.
- `vault_token_accounts_pinned`: the skip itself is acceptable, but it says it is "reported as an assumption on whoever creates the vault", and no entry of findings.py OBS reports it. Add one: the handlers check none of mint, owner, delegate, close authority or freeze authority.

## Checklist

1. Code under test: no issue. Every rule drives a program handler; no program logic is reproduced in the harness. Token mocks move balances through cvlr_solana::token, so balance and supply assertions are not hollow. The mint/owner conditions in the mocks are SPL Token rules, and no property is claimed from them alone. `derive_pda` is arbitrary, and no rule claims a PDA match. `mul_div_floor` matches math_native, including the zero divisor.
2. Vacuity and assumptions: R1. Otherwise no issue. `solvent` has a base case and a verified step for every writer. shares > 0 is in the property. The genuine-account assumptions are bare but stated. rule_sanity is basic in the submitted run.conf.
3. Assertion strength: R1 to R4. Config rules cover all nine configuration fields and fee_amount: no issue.
4. Coverage and skips: R2, R3, R6. Other skips accepted (no CPI code, no creation instruction, no dispatcher, runtime write protection).
5. Loops: no issue. loop_iter/optimistic_loop are unset in status, and no rule bounds a trip count.
6. Satisfy rules: no issue, none here.
7. clog: no issue that affects correctness. `accounts_tied!` logs nothing, but it verifies.
8. Expected failures: all are genuine by reading the source. F1: tokens and supply move, counters do not. F7: shares 2, assets 3, deposit 2 mints 1 for 1 atom, so 3/2 falls to 4/3. F10: no owner check exists, and the reason discloses the runtime write protection, so informational is not overstated. R5 on the recorded pre-states.
9. Granularity: R1 (two claims in one verdict). Otherwise no issue.

## Notes (not blocking)

- The commentary should mention that a delegate signing for the vault token account is not modelled; today only model.rs says so. With a delegate or a signing owner, the self-deposit of F11 books assets without tokens arriving, which is the state update_reward cannot leave.
- `vault_counters_backed_by_token_state` also asks that each booked change equal the movement. That is shown by sibling rules (`*_books_what_moved`, `rule_redeem_burns_exactly_and_pays_pro_rata`, `rule_slash_moves_exact_amount`); cite them.
- `redeem_does_not_pass_vault_info_to_cpis`: its second half (other Vault fields unchanged) is covered by `rule_config_fixed_redeem_shares`; mention it in the skip.
- `deposit_rejects_uninitialised_vault`: too-short data is not mentioned in the partial.
