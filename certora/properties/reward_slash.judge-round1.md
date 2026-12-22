REJECT

All 17 verdicts in `certora/logs/rs2.out` match `last_full_job.verdicts`. The rules drive program code and no VERIFIED rule is vacuous. The six violations are real violations of their properties. The rejection is for false statements in the status file, a success claim its probe does not support, and one claim mapped to a rule that cannot detect its failure. Every blocking item can be fixed in `reward_slash.status.json` and `reward_slash.commentary.md` without a prover run.

## Blocking issues

**B1. `transfer_checked` is never called (`slash_checks_assets_mint`, `slash_assets_mint_matches_vault`).**
- `expected_failures` says "SPL Token's transfer_checked still refuses a mint that is not the token account's", and `partial` says the destination's mint "is checked by SPL Token's transfer_checked".
- `processor/spl_token_utils.rs::spl_transfer_assets_from_vault` builds `spl_token::instruction::transfer` and ignores the mint (`_mint`). `transfer_checked` occurs nowhere in the program.
- So the wrong mint is not refused later: the slash succeeds with any account passed as the mint, and the mint has no effect on what moves. "Reaches the transfer" understates this.
- What SPL Token's plain `transfer` does check (spl-token 8.0.0, `process_transfer`) is that the source and destination token accounts have the same mint. It never sees the mint passed or `Vault.assets_mint`.
- Fix, reason: "SlashContext does not compare the assets mint with the vault's, as the deposit, redeem and collect-fee loaders do. The handler uses plain `transfer` and ignores the mint, so a slash succeeds whatever is passed. SPL Token still requires the destination to have the same mint as the vault's token account, so no other token can be moved."
- Fix, pre_state: "... succeeds" instead of "reaches the transfer".
- Fix, partial: "The mint passed. SPL Token's `transfer` requires the destination to have the source account's mint; the stand-in does not model that, and nothing compares it with `Vault.assets_mint`."

**B2. Wrong actor in `update_reward_possible_when_underfunded`.**
- `actors` says "otherwise a slash or an external loss". A slash cannot take a funded vault below its record: an ordinary slash lowers record and balance equally (`slash_stays_backed`, protocol, VERIFIED), and a slash to the vault's own account, or from a PDA that is not the recorded account, lowers only the record.
- Fix: "any depositor through process_deposit_exact; otherwise an external loss". The commentary already names only the depositor.

**B3. "If amount > Vault.assets, slash fails without wrapping" and "assets drops" are not tested by the mapped rules (`slash_exact_effects`).**
- `slash_removes_exact_amount` asserts `assets - assets_after == amount` in `u64`. If a faulty `del_token` wrapped, `assets_after > assets`. With `overflow-checks = true` (workspace release profile) the rule's own subtraction then panics and the path is pruned; without the checks it wraps back to `amount` and the assertion holds. The rule is green either way. `slash_moves_exact_amount` has the same shape.
- `slash_beyond_surplus_errs` is a `satisfy` and does not show that every such amount fails.
- The program is correct (`checked_sub`), and the claim is established elsewhere: `slash_books_what_it_moves` (protocol, VERIFIED) uses exact integers, and with `slash_moves_exact_amount` it gives `assets_after = assets - amount` without wrapping, for a destination other than the vault's account. Nothing in this module's report says so.
- Fix, either: (a) say in `partial` that the mapped rule's `u64` difference cannot see a record that moves the wrong way, and that this and the no-wrap claim rest on `slash_books_what_it_moves` for a destination other than the vault's own; or (b) assert `exact(assets_after) + exact(amount) == exact(assets)` and the same for both token balances, and rerun.

**B4. `slash_exact_effects` hides a part that is violated.**
- The property requires the debited account to be `Vault.vault_assets_account` and the PDA. `slash_uses_recorded_vault_account` (protocol) is VIOLATED: the loader checks the PDA only. The PDA half has no rule, because `create_program_address` is unconstrained. "Signed only by that PDA" is not covered either, because the stand-in drops the seeds.
- `partial` mentions none of this, so a reader takes these parts as proved.
- Fix: add to `partial`: "That the account debited is the recorded one is violated (`slash_uses_recorded_vault_account`, protocol). That it is the PDA, and the CPI's signer seeds, are not covered."

**B5. Success of the slash handler is claimed from a probe that crosses the PDA summary and a stand-in (`slash_liveness_when_solvent`).**
- `slash_of_whole_surplus_possible` runs through `check_vault`, whose expected key is an unconstrained value, and through the transfer stand-in, which checks no owner, mint or frozen state. Under point 6 of the brief it is no witness of a real success. `partial` says "The handler is shown able to succeed for the whole surplus", and the commentary says it "shows the handler can pass its validation".
- Fix both: "The handler's success is reached only with an unconstrained derived address and the transfer stand-in, so a real success is not shown. The rule shows that nothing in the program's own arithmetic or guards blocks the whole surplus."

## Points of judge.md

1. **Code under test: no issue with the rules.** 15 rules drive `crate::processor::process_update_reward` or `process_slash` through their loaders. Two drive `crate::operations::vault_process_slash`, which is declared. No harness function copies program logic. The donation in `update_reward_credits_once_per_epoch` uses the transfer stand-in as a user's transfer. The four `mock_fn` edits move balances through `cvlr_solana::token`, so the balance rules are not hollow. `process_update_reward` makes no CPI. The layouts match the loaders.
2. **Vacuity and over-assumption: no issue.** The shared invariants are proved in `invariant_rules`. The account sizes are justified, and the vault's is stated as a limit. `assume_user_is_not_vault!` in `slash_moves_exact_amount` is disclosed and paired with the violated rule. Violations after a successful call show that the ends of the slash and the single and double reward update are reached.
3. **Assertion against property:** B3. `update_reward_records_balance_without_fee` cannot see a missing fee subtraction because the stored fee is always zero; `partial` and the commentary say so plainly. Accepted.
4. **Coverage:** all 13 titles are mapped and none is skipped. The gaps are in B1, B3, B4 and B5. The rules cited in other components exist and have the verdicts implied.
5. **Loops: no issue.** `loop_iter` 2, no `optimistic_loop`, no trip-count assumption.
6. **Satisfy rules:** B5. `update_reward_possible_when_funded` crosses neither a CPI nor a PDA derivation and is a sound control. The other satisfy rules are controls beside assertions.
7. **`clog!`: no issue.** All asserted values are logged before the assertion.
8. **Expected failures:** `genuine issue` is the right kind for all six.
   - `update_reward_possible_when_underfunded`: unreachable success, with a reached control and no model cause on the path. The state is reachable: `pro2.deposit_exact_stays_backed.cex` goes from 6 assets and 9 tokens to 18 and 17. Actor wrong: B2.
   - `slash_refuses_vault_as_destination`: real. SPL Token accepts a self-transfer after its checks, and the next reward update restores the record.
   - `update_reward_credits_once_per_epoch`: real; donation 1, assets 4925 to 4926, as in the counterexample.
   - `update_reward_requires_spl_token_account`: real as a missing check; reachable only by configuration, which the marking says.
   - `slash_checks_assets_mint`: real, reason false: B1.
   - `slash_rejects_zero`: real; the counterexample has amount 0.
9. **Granularity: no issue.**

## Non-blocking suggestions (status and commentary text only)

- `collect_and_slash_bounded_to_their_pools` maps only `slash_moves_exact_amount`. Its claims on the recorded assets, `shares <= assets`, unchanged shares and stored fee are asserted by `slash_removes_exact_amount`; add it to the mapping.
- `slash_rejects_zero`, actors: the property singles out forged vaults, and anyone can pass one naming themselves slash admin (`slash_requires_program_owned_vault`, protocol, VIOLATED). Add "or anyone, on a forged vault, affecting only accounts derived from it". `admin_roles_require_recorded_signer` should likewise say that the vault being genuine is not established here.
- `update_reward_credits_once_per_epoch`, actors: the update needs no signature at all; only the donor signs, for their own transfer. The property calls this a design question, and the reason could say the same.
- `update_reward_monotone_and_only_writes_assets`: name `update_reward_keeps_lamports_and_size` (protocol) for the lamports claim.
