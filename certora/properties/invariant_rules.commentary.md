# invariant_rules

`shares_within_assets` and `no_stored_fee` are proved by induction, 9 rules each.

- **Base** (`*_base`) drives `crate::state::Vault::new`. No instruction creates a vault, so the program's constructor stands for creation. How a deployment really creates the account is not covered.
- **Steps** drive each of the seven handlers through its loader, assume the invariant before and assert it after a successful call. `*_collect_fee` drives the operation `vault_collect_fee`: the handler around it, `process_collect_fee`, is not compiled.

Each step assumes only the invariant it proves, plus the account sizes below.

These invariants compare recorded counts only. `process_deposit_with_fee_exact` writes neither count, so its steps hold trivially while it mints shares and takes assets; `process_deposit_exact` receives fewer tokens than it records. Both faults are invisible here and are reported by the `deposit`, `fee` and `protocol` components.

## Assumptions

Each step starts from 16 arbitrary accounts and an arbitrary amount, with

- **sizes**: vault `size_of::<Vault>()` (226) bytes, token accounts 165, shares mint 82. SPL Token refuses other sizes for the last two. The loader reads a fixed prefix of the vault, so a longer vault account behaves the same but is not covered. Which accounts may share a key is left open, except where a rule says so.

## Stand-ins and external functions

The four SPL wrappers of `processor/spl_token_utils.rs` are replaced under the `certora` feature by `invariants/tokens.rs`, which moves the amounts through the models in `cvlr_solana::token`. Rules over balances and supply check the amounts and accounts the program passes to those wrappers. Not covered: building the SPL instruction, signer seeds, token account ownership, mint, delegate, frozen state. A transfer or burn above the balance is dropped, as SPL Token would fail it. Two account entries with equal keys keep separate data in the model, unlike on chain; a transfer between them is a no-op, and rules that sum balances assume distinct keys. See `certora/analysis/source_edits.json`.

`Pubkey::create_program_address` returns an unconstrained key in the prover, so no rule speaks about derived addresses.

The prover treats `Rc::drop_slow` and `drop_in_place` of `AccountInfo`/`Signer` as external and warns that "a result that depends on these assumptions may be unsound". They release memory and compute nothing a rule reads.

A panic reverts the transaction, so the prover prunes it; rules speak about calls that return. `loop_iter` 2, no `optimistic_loop`, no summaries.
