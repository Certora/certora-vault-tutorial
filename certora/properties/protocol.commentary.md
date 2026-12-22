# protocol

One specification per program-wide claim, instantiated for each handler it is about. Every rule drives a handler of `crate::processor`; `update_reward` in `invariants/state.rs` only gives `process_update_reward` the others' signature.

- `keeps_supply_equal_to_shares` and `stays_backed` are one-step preservation rules: they assume the relation before the call. No instruction creates a vault, so there is no base case. They are properties, not shared invariants: two handlers break them, and no rule of another component assumes `held >= assets` except as its own case (`reward_slash`'s funded cases, `deposit`'s reward and donation rules). `supply == shares` is assumed only by the donation rules in `deposit`.
- `keeps_lamports_and_size` watches the vault, its asset account, the fee account and the shares mint. An account a handler does not take is a spare one that trivially keeps both. The stand-ins move no lamports, so the lamport half covers the program's own code only; with wrapped SOL as the asset SPL Token does move lamports.
- `never_lowers_share_price` holds trivially for `process_deposit_with_fee_exact`, which records nothing. `never_dilutes_holders` counts shares minted and tokens received and is the instance that speaks for it.
- A slash and a reward update take no shares mint; `keeps_supply_equal_to_shares` holds for them because the mint is not passed.

## Findings and who acts

Any signer: `deposit_exact_books_what_it_moves`, `deposit_exact_stays_backed` (one bug, the wrong transfer amount), `deposit_exact_never_dilutes_holders` (that bug and rounding; the counterexample shows rounding), `deposit_exact_never_lowers_share_price`, `fee_deposit_exact_never_dilutes_holders` (rounding), `fee_deposit_exact_books_what_it_moves`, `fee_deposit_exact_keeps_supply_equal_to_shares` (nothing recorded). The fee account's owner: `*_refuses_fee_account_as_user`. Whoever creates the vault: `slash_uses_recorded_vault_account`. The caller, affecting only accounts derived from a forged vault: `*_requires_program_owned_vault` for `process_deposit_with_fee_exact`, `process_redeem_shares` (zero shares) and `process_update_reward` (no reward), which can succeed without changing the account.

`prover limitation`: `deposit_`, `deposit_exact_` and `fee_deposit_requires_program_owned_vault`, because a successful call always changes the vault's data (`mint_shares` refuses zero) and the runtime fails a change to an account the program does not own; `slash_requires_program_owned_vault`, because the runtime rejects a positive slash the same way and no token account can exist at a forged vault's PDA for a zero one; `deposit_refuses_vault_as_user`, because SPL Token's ownership check rejects the call.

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
