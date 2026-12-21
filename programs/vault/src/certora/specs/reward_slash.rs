//! The rules for the `reward_slash` component: `process_update_reward` and
//! `process_slash`.
//!
//! Token balances are read through the same stand-ins the program's CPI
//! wrappers call under the `certora` feature (`invariants::token_mocks`), so
//! every statement about a balance is about that model of the SPL Token
//! program.

use cvlr::mathint::NativeInt;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;

use crate::certora::specs::invariants::accounts::{slash, update_reward};
use crate::certora::specs::invariants::{
    token_amount, vault_assets_in, vault_names_slash_admin, vault_shares_in, vault_solvent,
};
use crate::operations::{vault_deposit_assets, vault_redeem_shares, vault_update_reward};
use crate::processor::{process_slash, process_update_reward};
use crate::state::Vault;

// ---------------------------------------------------------------------------
// only_slash_admin_can_slash
// ---------------------------------------------------------------------------

/// A slash that succeeds was signed by the key the vault records as its slash
/// admin. The recorded key is read before the call.
#[rule]
pub fn only_slash_admin_can_slash() {
    let accs = cvlr_deserialize_nondet_accounts();
    let amount: u64 = nondet();
    let authority_is_slash_admin =
        vault_names_slash_admin(&accs[slash::VAULT], accs[slash::AUTHORITY].key);
    let authority_signed = accs[slash::AUTHORITY].is_signer;

    process_slash(&accs, amount).unwrap();

    clog!(amount, authority_is_slash_admin, authority_signed);
    cvlr_assert!(authority_signed);
    cvlr_assert!(authority_is_slash_admin);
}

// ---------------------------------------------------------------------------
// slash_moves_exactly_the_recorded_amount
// ---------------------------------------------------------------------------

/// After a successful slash, recorded assets, the vault's asset account and
/// the destination account each moved by exactly the slash amount.
#[rule]
pub fn slash_moves_exactly_the_recorded_amount() {
    let accs = cvlr_deserialize_nondet_accounts();
    let amount: u64 = nondet();

    let recorded_assets_pre = NativeInt::from(vault_assets_in(&accs[slash::VAULT]));
    let vault_tokens_pre = NativeInt::from(token_amount(&accs[slash::VAULT_ASSETS]));
    let destination_pre = NativeInt::from(token_amount(&accs[slash::DESTINATION]));

    process_slash(&accs, amount).unwrap();

    let recorded_assets_post = NativeInt::from(vault_assets_in(&accs[slash::VAULT]));
    let vault_tokens_post = NativeInt::from(token_amount(&accs[slash::VAULT_ASSETS]));
    let destination_post = NativeInt::from(token_amount(&accs[slash::DESTINATION]));

    let slashed = NativeInt::from(amount);
    clog!(amount);
    clog!(recorded_assets_pre, recorded_assets_post);
    clog!(vault_tokens_pre, vault_tokens_post);
    clog!(destination_pre, destination_post);

    cvlr_assert!(recorded_assets_post + slashed == recorded_assets_pre);
    cvlr_assert!(vault_tokens_post + slashed == vault_tokens_pre);
    cvlr_assert!(destination_post == destination_pre + slashed);
}

// ---------------------------------------------------------------------------
// reward_and_slash_leave_shares_unchanged
// ---------------------------------------------------------------------------

#[rule]
pub fn reward_and_slash_leave_shares_unchanged_process_update_reward() {
    let accs = cvlr_deserialize_nondet_accounts();
    let shares_pre = vault_shares_in(&accs[update_reward::VAULT]);

    process_update_reward(&accs).unwrap();

    let shares_post = vault_shares_in(&accs[update_reward::VAULT]);
    clog!(shares_pre, shares_post);
    cvlr_assert!(shares_post == shares_pre);
}

#[rule]
pub fn reward_and_slash_leave_shares_unchanged_process_slash() {
    let accs = cvlr_deserialize_nondet_accounts();
    let amount: u64 = nondet();
    let shares_pre = vault_shares_in(&accs[slash::VAULT]);

    process_slash(&accs, amount).unwrap();

    let shares_post = vault_shares_in(&accs[slash::VAULT]);
    clog!(amount, shares_pre, shares_post);
    cvlr_assert!(shares_post == shares_pre);
}

// ---------------------------------------------------------------------------
// reward_sync_sets_assets_to_account_balance
// ---------------------------------------------------------------------------

/// After a successful sync, recorded assets did not go down and equal the
/// balance of the vault's asset account.
#[rule]
pub fn reward_sync_sets_assets_to_account_balance() {
    let accs = cvlr_deserialize_nondet_accounts();
    let recorded_assets_pre = vault_assets_in(&accs[update_reward::VAULT]);

    process_update_reward(&accs).unwrap();

    let recorded_assets_post = vault_assets_in(&accs[update_reward::VAULT]);
    let balance = token_amount(&accs[update_reward::VAULT_ASSETS]);
    clog!(recorded_assets_pre, recorded_assets_post, balance);
    cvlr_assert!(recorded_assets_post >= recorded_assets_pre);
    cvlr_assert!(recorded_assets_post == balance);
}

// ---------------------------------------------------------------------------
// reward_not_capturable_by_late_depositor
// ---------------------------------------------------------------------------

/// A reward sits unrecorded in the vault's asset account. A caller deposits,
/// syncs the reward, and redeems the shares the deposit minted, on the
/// accounting functions the three handlers call on the vault record
/// (`vault_update_reward` gets the new balance, as `process_update_reward`
/// passes it): the redemption pays no more than the deposit took.
#[rule]
pub fn reward_not_capturable_by_late_depositor() {
    let mut vault: Vault = nondet();
    // -- the proved shared invariant (invariant_rules::vault_solvent_*)
    cvlr_assume!(vault_solvent(&vault));
    let pending_reward: u64 = nondet();
    let amount: u64 = nondet();
    clog!(pending_reward, amount, vault);

    // -- deposit while the reward is unrecorded
    let deposited = vault_deposit_assets(&mut vault, amount).unwrap();
    clog!(deposited, vault);

    // -- sync: the asset account holds recorded assets plus the pending reward
    let balance = vault.num_assets().checked_add(pending_reward).unwrap();
    vault_update_reward(&mut vault, balance).unwrap();
    clog!(vault);

    // -- redeem what the deposit minted
    let redeemed = vault_redeem_shares(&mut vault, deposited.shares_to_user).unwrap();
    clog!(redeemed, vault);

    cvlr_assert!(redeemed.assets_to_user <= deposited.assets_to_vault);
}
