# redeem

Every rule drives `process_redeem_shares`.

- `redeem_within_shares_never_errs` assumes the accounts the loader asks for (recorded keys, signature, SPL Token, a destination that is not the vault's own, `assets_mint != shares_mint`) and `0 < amount <= shares`. Its control `redeem_beyond_shares_errs` shows the handler does return errors. The stand-ins return `Ok`, so an SPL Token failure is outside it.
- `redeem_split_never_gains` compares two redemptions with `Vault::convert_shares_to_assets(a + b)` on the same starting vault; `redeem_pays_pro_rata_rounded_down` shows the handler pays exactly that quote. It assumes `a + b` fits in 64 bits and `shares > 0`.
- `redeem_refuses_more_than_recorded_or_owned`: the bound by recorded shares is the program's. The bound by the user's balance holds because the stand-in drops an excessive burn, as SPL Token fails it.
- `redeem_without_shares_never_succeeds` is the case `shares == 0, assets > 0`.

No rule of this component fails, but redemption is not safe in every state the program reaches. After `process_deposit_exact` the vault can record more assets than it holds, so the last redeemers are refused by SPL Token (protocol, `deposit_exact_stays_backed`). After `process_deposit_with_fee_exact` more shares exist than are recorded, and the excess cannot be redeemed (protocol, `fee_deposit_exact_keeps_supply_equal_to_shares`).

## Assumptions

Every handler rule starts from `arbitrary_call!` (`invariants/state.rs`): 16 arbitrary accounts, an arbitrary amount, and

- **sizes**: vault `size_of::<Vault>()` (226) bytes, token accounts 165, shares mint 82. SPL Token refuses other sizes for the last two. The loader reads a fixed prefix of the vault, so a longer vault account behaves the same but is not covered. Which accounts may share a key is left open, except where a rule says so.
- **shared invariants**: `shares_within_assets` and `no_stored_fee`, proved by the 18 rules of `invariant_rules` (all VERIFIED).

`assume_user_is_not_vault!` (the user's token account, or a slash's destination, is not the vault's own): three deposits and redemption check it (`*_refuses_vault_as_user`, protocol); for `process_deposit` SPL Token enforces it, because the vault account belongs to a PDA that never signs a deposit; for a slash it is a real gap, reported by `slash_refuses_vault_as_destination`.
`assume_separate_fee_account!` (the fee account is neither the vault's nor the user's token account) is not checked by the program: `fee_deposit*_requires_separate_fee_account` (fee) and `fee_deposit*_refuses_fee_account_as_user` (protocol) report it.

## Stand-ins and external functions

The four SPL wrappers of `processor/spl_token_utils.rs` are replaced under the `certora` feature by `invariants/tokens.rs`, which moves the amounts through the models in `cvlr_solana::token`. Rules over balances and supply check the amounts and accounts the program passes to those wrappers. Not covered: building the SPL instruction, signer seeds, token account ownership, mint, delegate, frozen state. A transfer or burn above the balance is dropped, as SPL Token would fail it. Two account entries with equal keys keep separate data in the model, unlike on chain; a transfer between them is a no-op, and rules that sum balances assume distinct keys. See `certora/analysis/source_edits.json`.

`Pubkey::create_program_address` returns an unconstrained key in the prover, so no rule speaks about derived addresses.

The prover treats `Rc::drop_slow` and `drop_in_place` of `AccountInfo`/`Signer` as external and warns that "a result that depends on these assumptions may be unsound". They release memory and compute nothing a rule reads.

A panic reverts the transaction, so the prover prunes it; rules speak about calls that return. `loop_iter` 2, no `optimistic_loop`, no summaries.
