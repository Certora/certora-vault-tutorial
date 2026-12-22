# reward_slash

Rules drive `process_update_reward` and `process_slash`; `slash_within_surplus_never_errs` and its control drive the operation `vault_process_slash`.

- `update_reward_credits_once_per_epoch`: the handler takes no clock, so two calls in a row are two calls in one epoch.
- `update_reward_records_balance_without_fee`: `no_stored_fee` makes the stored fee zero, so `held - stored` is `held`. The assertion states the property; it does not test a subtraction.
- `update_reward_never_overflows_when_funded` names the program's error `VaultError::MathOverflow`; `update_reward_overflows_when_underfunded` shows the handler can return it.
- `slash_moves_exact_amount` assumes the destination is not the vault's own account; that this is possible is `slash_refuses_vault_as_destination`.
- `slash_of_whole_surplus_possible` shows a success of the handler in the model, across the unconstrained PDA and the transfer stand-in.

## Findings and who acts

`update_reward_possible_when_underfunded` needs a vault that records more than it holds. No handler creates one from a backed vault (`*_stays_backed`, protocol, all VERIFIED), so whoever creates the vault acts. Its control is reached. Anyone, the update needing no signature: `update_reward_credits_once_per_epoch`, a limit the code's own comment says is missing. The slash admin: `slash_refuses_vault_as_destination`, `slash_checks_assets_mint`, `slash_rejects_zero`. Whoever configures the vault: `update_reward_requires_spl_token_account`.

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
