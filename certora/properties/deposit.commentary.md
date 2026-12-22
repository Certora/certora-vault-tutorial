# deposit

- **Handler rules** drive `process_deposit`, `process_deposit_exact` and, for claims about every deposit variant, `process_deposit_with_fee` and `process_deposit_with_fee_exact`. Multi-step rules also call `process_update_reward`, `process_redeem_shares` and `process_slash` on the same accounts. A donation is a token transfer from an arbitrary account through the same stand-in.
- **Operation rules** (`charges_full_share_value`, `agrees_with*`, `never_errs_when_solvent`, `errs_below_one_share`) drive `crate::operations::*` on an arbitrary `Vault` that satisfies `shares_within_assets`. Account validation and token movements are outside them.
- **Formula rules** drive `Vault::convert_assets_to_shares` and `convert_shares_to_assets`.

Extra assumptions, each part of the case the rule is about:

- `honours_earlier_quote`, `never_captures_earlier_rewards`, `keeps_value_after_donation`: `shares > 0` (an empty vault is the probe's subject); for reward capture also `held > assets`, a reward waiting, a separate fee account, and no more tokens in all than a mint can issue.
- `keeps_value_after_donation` and `loses_under_one_percent_to_donation` start at a price of one, so any loss comes from tokens recognised by the update. They also start from a vault that holds exactly what it records, so the whole price rise comes from the donation, and assume `supply == shares`, kept by every handler but `process_deposit_with_fee_exact` (protocol). `gains_nothing_from_empty_update` is the reward-capture sequence with `held == assets`: nothing is waiting, so any gain comes from other holders. The second donation rule looks only at payments of 1,000,000 base units or more, so that rounding dust is not what fails it.
- `refused_when_fee_configured`: rate at most 10000, so the counterexample is a rate a vault can have.
- `never_errs_when_solvent`: the property's own conditions (at least one share's worth, counters fit).

`deposit_exact_keeps_value_after_donation` is VERIFIED: the exact variant does protect the depositor from a donation, as the README says. With the program's wrong transfer amount the victim pays less than the shares are worth, but the result does not rest on the bug: for `a = floor(s*A/S)` booked for `s` shares, `(A+a)/(S+s) >= a/s`.
`deposit_exact_gains_nothing_from_empty_update` is VERIFIED partly because of the wrong transfer amount: when the vault books more than it receives, `process_update_reward` fails and the rule drops that run. It does not show the variant safe.
`donation_strands_assets_in_empty_vault` starts with the tokens already in the account; it does not perform the transfer.
`fee_deposit_exact_keeps_value_after_donation` and `fee_deposit_exact_then_redeem_never_profits` are VERIFIED against a record the handler never updated. Do not read them as saying the variant is safe: see `fee_deposit_exact_gains_nothing_from_empty_update`.

## Findings and who acts

See `deposit.status.json` for the exact list. `*` below stands for the variants marked expected-to-fail there. Any signer, no stored authority: `deposit_exact_credits_tokens_received`, `deposit_exact_then_redeem_never_profits` (one bug), `*_never_captures_earlier_rewards`, `*_keeps_value_after_donation` / `*_loses_under_one_percent_to_donation`, `*_possible_without_shares`, `*_charges_full_share_value`, `deposit*_honours_earlier_quote`, `fee_deposit_exact_agrees_without_fee`, `fee_deposit_exact_gains_nothing_from_empty_update`, `*_refused_when_fee_configured`. The slash admin, acting as designed: `redeem_honours_earlier_quote`. Nobody is harmed: `fee_deposit_exact_rejects_zero`.

Probes: the four `possible_without_shares` are unreachable and their controls `possible_into_empty_vault` are reached by the same handler, accounts and assumptions, with only `assets` different.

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
