REJECT

The rules themselves are sound to keep; no rule has to be rewritten. The blocking issues are in `protocol.status.json` and `protocol.commentary.md`, which would make the report wrong or misleading. No new prover job is needed for B1 to B5.

# Blocking issues

**B1. `*_keeps_lamports_and_size`: the lamport half is hollow for the token accounts, and the claim is false for wrapped SOL.**
SPL Token's `process_transfer` (spl-token 8.0.0, `processor.rs`, `if source_account.is_native()`) moves lamports together with the amount when the mint is the native mint. Nothing in the program excludes that mint as `assets_mint`. The stand-ins (`cvlr_solana::token::spl_transfer`) write only the `amount` field, so the lamports of the vault's asset account and of the fee account cannot change in the model, whatever the program does. The rules are VERIFIED, neither `partial` nor the commentary mentions this, and the property ("no instruction changes the lamports of ... the vault assets account ... or the fee token account") does not hold for such a vault.
`partial` also does not say that the property's owner clause (none is reassigned) and its rent-exemption clause are asserted by no rule.
*Fix:* in `partial.no_lamport_owner_or_size_changes` and in the commentary, say: the rules show that the program's own code moves no lamports and resizes nothing; what SPL Token does is outside the stand-ins; with wrapped SOL as the asset, transfers do move the lamports of the asset and fee accounts; the owner field is not compared, and rent exemption is not checked.

**B2. `slash_requires_program_owned_vault` is marked `genuine issue`, but the call cannot succeed on chain.**
The reason says a zero slash gets through and "the program signs a transfer of zero for a forged vault". `SlashContext` requires `vault_assets_account` to be the PDA `["assets", forged key, bump]` of this program. SPL Token unpacks the source and, for a zero amount, also checks that SPL Token owns it. So an initialised token account must exist at that PDA. Creating one needs the PDA's signature, and this program signs only `transfer` and `mint_to`. The transfer therefore fails. This is the same argument (SPL Token rejects what the stand-in does not model) for which `deposit_refuses_vault_as_user` is a `prover limitation`. The counterexample is also a non-zero slash (amount 0xfffffffffffff87e), which the runtime rejects as well.
*Fix:* mark it `prover limitation` with that reason and "actors: none", keeping "the missing check is worth adding". Change the commentary's "the four handlers that can succeed without changing the account" to three. The other three stay genuine: `redeem`, `process_deposit_with_fee_exact` and `update_reward` do not derive the PDA, so the forged vault can name accounts the caller controls (a token account or mint that is its own authority and signs the transaction).

**B3. `deposit_exact_never_dilutes_holders`: the counterexample does not show the bug it is attributed to.**
The commentary puts it under "one bug, the wrong transfer amount". In the counterexample (shares 14, assets 15, amount 12) the operation computes 11 shares and `floor(11*15/14) = 11` assets, so the right transfer amount is also 11. The violation shown is the rounding of the charge, and it remains after the transfer is fixed.
*Fix:* give both causes in the reason and in the commentary: the wrong amount violates the rule at higher prices (for example shares 5, assets 9, amount 12: 6 tokens for 6 shares worth 10.8), and this counterexample is the rounding one, as in `deposit_exact_never_lowers_share_price`.

**B4. `pda_signer_seeds_scoped_to_intended_ops` omits the slash violation.**
The property says the assets PDA seeds are used only for transfers out of `Vault.vault_assets_account`, slash included. `partial` states that the rules show "the calls target SPL Token with the recorded accounts". For slash this is false: `slash_uses_recorded_vault_account` is VIOLATED, and `slash_checks_assets_mint` (reward_slash) is too. The mapping lists only the VERIFIED `slash_uses_token_program_and_signer`, so the property would be reported as holding.
*Fix:* add `slash_uses_recorded_vault_account` to this property's rules and correct the `partial`. Add the four deposits' `*_uses_recorded_vault_account` too, since "recorded accounts" is claimed for them. `vault_pdas_bound_to_vault` lists every handler and has the same gap: add the remaining `*_uses_recorded_vault_account` rules, slash included.

**B5. Assumptions and a known violation for slash are missing from `partial`.**
`stays_backed` and `books_what_it_moves` assume for slash, too, that the destination is not the vault's own account, a gap the program really has.
- `vault_token_balance_backs_recorded_assets_and_fees` says the assumption is made "for deposits and redemption" only.
- `cpi_amounts_match_booked_effect` names no assumption. `slash_books_what_it_moves` is VERIFIED only because of this one: a slash to the vault's own account lowers the record and moves nothing. The fee deposits also assume a separate fee account.
- `self_transfer_rejected_all_paths` contains "No instruction lowers Vault.assets without assets actually leaving the vault". Slash violates it (`slash_refuses_vault_as_destination`, reward_slash), and `partial` does not say so.
*Fix:* state these in the three `partial` entries, with the names of the rules that report the gaps. `share_price_only_slash_decreases` should also name the separate-fee-account and user-is-not-vault assumptions of `never_dilutes_holders`.

# The numbered points

1. **Code under test.** No issue with the rules. Each one drives a handler in `crate::processor`; `update_reward` only adapts the signature. The four `mock_fn` stand-ins replace CPI wrappers, contain none of the program's arithmetic and move balances and supply, so the balance and supply rules are not hollow. The exception is lamports (B1). Seeds and instruction building are declared as not covered.
2. **Vacuity and over-assumption.** No vacuous rule found: every handler has at least one violated rule under `arbitrary_call!`, so each has a successful path. The two shared invariants have a base case and a step for every writer, all VERIFIED. The backing and supply relations are declared as one-step rules without a base case. The other assumptions are described in the commentary, but not completely in `partial` (B5).
3. **Assertion against property.** B1 (owner, rent, native lamports). Otherwise no issue: the counts are compared as exact signed differences, and prices by exact cross-multiplication.
4. **Coverage.** All 17 titles are mapped or skipped, and the four skips are sound (no entrypoint, no creation instruction; the token-account settings are not written by the program). The mapping or `partial` is wrong for the properties in B1, B4 and B5.
5. **Loops.** No issue. `loop_iter` 2, the unwinding assertions pass in the traces, no `optimistic_loop`.
6. **Satisfy rules.** No issue; there are none.
7. **`clog!`.** Minor, see S1. The other asserted values are logged.
8. **Expected failures.** All 18 violated rules are listed, and the numbers given match the counterexamples. B2 (kind) and B3 (cause) are wrong. The three prover limitations for the owner check are right (`mint_shares` refuses zero, so the data always changes), as is `deposit_refuses_vault_as_user`. `slash_uses_recorded_vault_account` rightly names the vault's creator.
9. **Granularity.** No issue. One macro per claim with an instance per handler; the multi-assert rules log each part.

# Non-blocking suggestions

- **S1.** `redeem_requires_program_owned_vault`: the counterexample redeems 1 share, which changes the data and which the runtime rejects. The zero redemption in the reason follows from reading the code, not from this trace; say so. The `requires_program_owned_vault` rules log only `owned`; logging `amount` and the counts before and after would show which case a trace is.
- **S2.** `fee_deposit_exact_requires_program_owned_vault`: "signs a mint under the PDA of an account anyone can forge" is imprecise. No mint can exist at that PDA; the call succeeds with a caller-made mint that is its own authority and signs.
- **S3.** Commentary: "no other rule assumes backing" is not true. `update_reward_possible_when_funded` and `update_reward_never_overflows_when_funded` (reward_slash) assume `held >= assets` as their case.
- **S4.** Commentary: "Which accounts may share a key is left open" should add that accounts with equal keys still have separate data in the model, so aliasing is not modelled beyond the no-op self-transfer.
- **S5.** `config_fields_immutable`: `partial` should mention the clause that redemption changes no other user's token accounts (SPL Token's check and the runtime).
- **S6.** `invariants/state.rs`, comment on `assume_user_is_not_vault!`: "Every handler but `process_deposit` checks this" is wrong for `process_slash`.
- **S7.** Outside this module: `reward_slash.status.json` says twice that SPL Token's `transfer_checked` checks the mint. The program calls `transfer` and ignores the mint argument (`_mint`), so a wrong mint is not refused.
