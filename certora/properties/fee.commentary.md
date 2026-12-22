# fee

Handler rules drive `process_deposit_with_fee` and `process_deposit_with_fee_exact`. `fee_variants_charge_same_fee` drives the two operations on vaults with equal counts and rate, and compares the fee only where both hand out the same shares for the same net assets, which is the property's condition. `*_split_never_lowers_fee` drives the operations too: one vault takes the sum, a twin takes the parts. `collect_fee_pays_stored_fee_once` drives the operation `vault_collect_fee` on an arbitrary vault, a stored fee included: `processor/collect_fee.rs` is not declared in `processor/mod.rs`, so no handler exists.

`fee_deposit_exact_keeps_fee_out_of_assets` holds because that handler records no assets at all; the fault is in `fee_deposit_exact_credits_tokens_received`.

## Findings and who acts

Any signer: `fee_deposit_exact_credits_tokens_received`, `fee_deposit_exact_records_shares_minted` (one bug), `fee_variants_charge_same_fee`, `*_split_never_lowers_fee`. Two skipped properties fail by reading: a fee account SPL Token refuses blocks fee deposits, and no compiled instruction collects a fee. Whoever configures the vault: `*_requires_separate_fee_account`.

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
