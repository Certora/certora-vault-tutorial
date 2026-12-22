//! The rules for the `reward_slash` component: `process_update_reward` and
//! `process_slash`.

use cvlr::{nondet::havoc::alloc_mut_ref_havoced, prelude::*};
use solana_program::program_error::ProgramError;

use super::invariants::{shares_within_assets, state::*, tokens::transfer_from_user};
use crate::{
    operations::vault_process_slash,
    processor::{process_slash, process_update_reward},
    state::Vault,
    VaultError,
};

/// Probe: a reward update is possible when the vault's account holds fewer tokens
/// than the vault records.
#[rule]
pub fn update_reward_possible_when_underfunded() {
    arbitrary_call!(accounts, _amount, UPDATE_REWARD);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let held = tokens(&accounts[UPDATE_REWARD.vault_assets]);
    cvlr_assume!(held < assets);
    let result = process_update_reward(accounts);
    clog!(shares, assets, held, result.is_ok());
    cvlr_satisfy!(result.is_ok());
}

/// Control for the probe: the same update when the account holds enough.
#[rule]
pub fn update_reward_possible_when_funded() {
    arbitrary_call!(accounts, _amount, UPDATE_REWARD);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let held = tokens(&accounts[UPDATE_REWARD.vault_assets]);
    cvlr_assume!(held >= assets);
    let result = process_update_reward(accounts);
    clog!(shares, assets, held, result.is_ok());
    cvlr_satisfy!(result.is_ok());
}

/// When the account holds at least the recorded assets, a reward update never
/// fails with an arithmetic error.
#[rule]
pub fn update_reward_never_overflows_when_funded() {
    arbitrary_call!(accounts, _amount, UPDATE_REWARD);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let held = tokens(&accounts[UPDATE_REWARD.vault_assets]);
    cvlr_assume!(held >= assets);
    let result = process_update_reward(accounts);
    let overflowed = result == Err(ProgramError::Custom(VaultError::MathOverflow as u32));
    clog!(shares, assets, held, result.is_ok(), overflowed);
    cvlr_assert!(!overflowed);
}

/// Control: the arithmetic error above is one the handler can return.
#[rule]
pub fn update_reward_overflows_when_underfunded() {
    arbitrary_call!(accounts, _amount, UPDATE_REWARD);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let held = tokens(&accounts[UPDATE_REWARD.vault_assets]);
    cvlr_assume!(held < assets);
    let result = process_update_reward(accounts);
    let overflowed = result == Err(ProgramError::Custom(VaultError::MathOverflow as u32));
    clog!(shares, assets, held, overflowed);
    cvlr_satisfy!(overflowed);
}

/// After a reward update the vault records the tokens it holds less the stored
/// fee, and a second update changes nothing.
#[rule]
pub fn update_reward_records_balance_without_fee() {
    arbitrary_call!(accounts, _amount, UPDATE_REWARD);
    let held = tokens(&accounts[UPDATE_REWARD.vault_assets]);
    let stored = with_vault(&accounts[VAULT], |vault| vault.fee_amount());
    process_update_reward(accounts).unwrap();
    let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
    process_update_reward(accounts).unwrap();
    let (shares_again, assets_again) = shares_and_assets(&accounts[VAULT]);
    clog!(
        held,
        stored,
        shares_after,
        assets_after,
        shares_again,
        assets_again
    );
    cvlr_assert!(exact(assets_after) == exact(held) - exact(stored));
    cvlr_assert!(assets_again == assets_after);
    cvlr_assert!(shares_again == shares_after);
}

/// A reward update never lowers the recorded assets, leaves the shares alone and
/// moves no tokens.
#[rule]
pub fn update_reward_only_raises_assets() {
    arbitrary_call!(accounts, _amount, UPDATE_REWARD);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let held = tokens(&accounts[UPDATE_REWARD.vault_assets]);
    process_update_reward(accounts).unwrap();
    let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
    let held_after = tokens(&accounts[UPDATE_REWARD.vault_assets]);
    clog!(shares, assets, held, shares_after, assets_after, held_after);
    cvlr_assert!(assets_after >= assets);
    cvlr_assert!(shares_after == shares);
    cvlr_assert!(held_after == held);
}

/// A second reward update credits nothing, even if tokens arrived since the
/// first. No clock is read, so the rule covers two updates in one epoch.
#[rule]
pub fn update_reward_credits_once_per_epoch() {
    arbitrary_call!(accounts, donation, UPDATE_REWARD);
    assume_token_account(&accounts[10]);
    cvlr_assume!(accounts[10].key != accounts[UPDATE_REWARD.vault_assets].key);
    process_update_reward(accounts).unwrap();
    let (_, assets_first) = shares_and_assets(&accounts[VAULT]);
    transfer_from_user(
        donation,
        &accounts[UPDATE_REWARD.vault_assets],
        &accounts[10],
        &accounts[9],
        &accounts[11],
        &accounts[8],
    )
    .unwrap();
    process_update_reward(accounts).unwrap();
    let (_, assets_second) = shares_and_assets(&accounts[VAULT]);
    clog!(donation, assets_first, assets_second);
    cvlr_assert!(assets_second == assets_first);
}

/// A reward update reads a token account of the SPL Token program.
#[rule]
pub fn update_reward_requires_spl_token_account() {
    arbitrary_call!(accounts, _amount, UPDATE_REWARD);
    process_update_reward(accounts).unwrap();
    let genuine = *accounts[UPDATE_REWARD.vault_assets].owner == spl_token::ID;
    clog!(genuine);
    cvlr_assert!(genuine);
}

/// Only the vault's slash admin can slash, and they must sign.
#[rule]
pub fn slash_requires_slash_admin() {
    arbitrary_call!(accounts, amount, SLASH);
    process_slash(accounts, amount).unwrap();
    let signed = accounts[SLASH.authority].is_signer;
    let is_admin = with_vault(&accounts[VAULT], |vault| {
        vault.slash_admin == *accounts[SLASH.authority].key
    });
    clog!(amount, signed, is_admin);
    cvlr_assert!(signed);
    cvlr_assert!(is_admin);
}

/// A slash takes exactly the amount off the recorded assets, never cuts into the
/// assets that back shares one to one, and leaves shares and stored fee alone.
#[rule]
pub fn slash_removes_exact_amount() {
    arbitrary_call!(accounts, amount, SLASH);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let stored = with_vault(&accounts[VAULT], |vault| vault.fee_amount());
    process_slash(accounts, amount).unwrap();
    let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
    let stored_after = with_vault(&accounts[VAULT], |vault| vault.fee_amount());
    clog!(
        amount,
        shares,
        assets,
        shares_after,
        assets_after,
        stored,
        stored_after
    );
    cvlr_assert!(exact(assets_after) + exact(amount) == exact(assets));
    cvlr_assert!(shares_after == shares);
    cvlr_assert!(shares_after <= assets_after);
    cvlr_assert!(stored_after == stored);
}

/// A slash moves the amount from the vault's token account to the destination.
#[rule]
pub fn slash_moves_exact_amount() {
    arbitrary_call!(accounts, amount, SLASH);
    assume_user_is_not_vault!(accounts, SLASH);
    let held = tokens(&accounts[SLASH.vault_assets]);
    let received = tokens(&accounts[SLASH.user_assets]);
    process_slash(accounts, amount).unwrap();
    let held_after = tokens(&accounts[SLASH.vault_assets]);
    let received_after = tokens(&accounts[SLASH.user_assets]);
    clog!(amount, held, held_after, received, received_after);
    cvlr_assert!(exact(held_after) + exact(amount) == exact(held));
    cvlr_assert!(exact(received_after) == exact(received) + exact(amount));
}

/// A successful slash did not pay the vault's own token account.
#[rule]
pub fn slash_refuses_vault_as_destination() {
    arbitrary_call!(accounts, amount, SLASH);
    process_slash(accounts, amount).unwrap();
    let distinct = accounts[SLASH.user_assets].key != accounts[SLASH.vault_assets].key;
    clog!(amount, distinct);
    cvlr_assert!(distinct);
}

/// A successful slash was given the assets mint the vault records.
#[rule]
pub fn slash_checks_assets_mint() {
    arbitrary_call!(accounts, amount, SLASH);
    process_slash(accounts, amount).unwrap();
    let recorded = with_vault(&accounts[VAULT], |vault| {
        vault.assets_mint == *accounts[SLASH.assets_mint].key
    });
    clog!(amount, recorded);
    cvlr_assert!(recorded);
}

/// A successful slash was for a positive amount.
#[rule]
pub fn slash_rejects_zero() {
    arbitrary_call!(accounts, amount, SLASH);
    process_slash(accounts, amount).unwrap();
    clog!(amount);
    cvlr_assert!(amount > 0);
}

/// The slash operation never returns an error for an amount up to the assets
/// beyond one per share.
#[rule]
pub fn slash_within_surplus_never_errs() {
    let vault: &mut Vault = alloc_mut_ref_havoced();
    cvlr_assume!(shares_within_assets(vault));
    let amount: u64 = nondet();
    let (shares, assets) = (vault.num_shares(), vault.num_assets());
    cvlr_assume!(amount <= assets - shares);
    let result = vault_process_slash(vault, amount);
    clog!(amount, shares, assets, result.is_ok());
    cvlr_assert!(result.is_ok());
}

/// Control: the slash operation does return an error beyond that surplus.
#[rule]
pub fn slash_beyond_surplus_errs() {
    let vault: &mut Vault = alloc_mut_ref_havoced();
    cvlr_assume!(shares_within_assets(vault));
    let amount: u64 = nondet();
    let (shares, assets) = (vault.num_shares(), vault.num_assets());
    cvlr_assume!(amount > assets - shares);
    let result = vault_process_slash(vault, amount);
    clog!(amount, shares, assets, result.is_err());
    cvlr_satisfy!(result.is_err());
}

/// Probe: the whole handler can slash the entire surplus.
#[rule]
pub fn slash_of_whole_surplus_possible() {
    arbitrary_call!(accounts, amount, SLASH);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    cvlr_assume!(assets > shares);
    cvlr_assume!(amount == assets - shares);
    let result = process_slash(accounts, amount);
    clog!(amount, shares, assets, result.is_ok());
    cvlr_satisfy!(result.is_ok());
}
