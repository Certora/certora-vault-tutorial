//! The rules for the `redemption` component: `process_redeem_shares`.
//!
//! Token balances and the mint supply are read through the same stand-ins the
//! program's CPI wrappers call under the `certora` feature
//! (`invariants::token_mocks`), so every statement about a balance is about
//! that model of the SPL Token program.

use cvlr::mathint::NativeInt;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;

use crate::certora::specs::invariants::accounts::redeem::*;
use crate::certora::specs::invariants::{
    mint_supply, token_amount, vault_assets_in, vault_mints_differ, vault_names_assets_account,
    vault_names_assets_mint, vault_names_shares_mint, vault_shares_in, vault_solvent,
    vault_solvent_in,
};
use crate::operations::{vault_deposit_assets, vault_deposit_assets_exact, vault_redeem_shares};
use crate::processor::process_redeem_shares;
use crate::state::Vault;

// ---------------------------------------------------------------------------
// redeem_pays_exactly_what_it_records
// ---------------------------------------------------------------------------

/// After a successful redemption: the shares that left the redeemer's share
/// account are the requested amount, the supply decrease and the recorded
/// decrease; the assets that arrived in the redeemer's asset account are what
/// left the vault's asset account and what the vault recorded as removed.
#[rule]
pub fn redeem_pays_exactly_what_it_records() {
    let accs = cvlr_deserialize_nondet_accounts();
    let amount: u64 = nondet();

    let user_shares_pre = NativeInt::from(token_amount(&accs[USER_SHARES]));
    let supply_pre = NativeInt::from(mint_supply(&accs[SHARES_MINT]));
    let user_assets_pre = NativeInt::from(token_amount(&accs[USER_ASSETS]));
    let vault_tokens_pre = NativeInt::from(token_amount(&accs[VAULT_ASSETS]));
    let recorded_assets_pre = NativeInt::from(vault_assets_in(&accs[VAULT]));
    let recorded_shares_pre = NativeInt::from(vault_shares_in(&accs[VAULT]));

    process_redeem_shares(&accs, amount).unwrap();

    let user_shares_post = NativeInt::from(token_amount(&accs[USER_SHARES]));
    let supply_post = NativeInt::from(mint_supply(&accs[SHARES_MINT]));
    let user_assets_post = NativeInt::from(token_amount(&accs[USER_ASSETS]));
    let vault_tokens_post = NativeInt::from(token_amount(&accs[VAULT_ASSETS]));
    let recorded_assets_post = NativeInt::from(vault_assets_in(&accs[VAULT]));
    let recorded_shares_post = NativeInt::from(vault_shares_in(&accs[VAULT]));

    clog!(amount);
    clog!(user_shares_pre, user_shares_post);
    clog!(supply_pre, supply_post);
    clog!(recorded_shares_pre, recorded_shares_post);
    clog!(user_assets_pre, user_assets_post);
    clog!(vault_tokens_pre, vault_tokens_post);
    clog!(recorded_assets_pre, recorded_assets_post);

    // -- shares: redeemer's debit == requested == supply decrease == recorded decrease
    let burned = NativeInt::from(amount);
    cvlr_assert!(user_shares_post + burned == user_shares_pre);
    cvlr_assert!(supply_post + burned == supply_pre);
    cvlr_assert!(recorded_shares_post + burned == recorded_shares_pre);

    // -- assets: redeemer's credit == vault account's debit == recorded decrease
    cvlr_assert!(recorded_assets_post <= recorded_assets_pre);
    let paid = recorded_assets_pre - recorded_assets_post;
    cvlr_assert!(vault_tokens_post + paid == vault_tokens_pre);
    cvlr_assert!(user_assets_post == user_assets_pre + paid);
}

// ---------------------------------------------------------------------------
// redeem_pays_proportional_claim_rounded_down
// ---------------------------------------------------------------------------

/// After a successful redemption the assets the vault recorded as paid are the
/// proportional claim short by less than one atom:
/// `(paid + 1) * shares_before > redeemed * assets_before`.
///
/// That `paid` is also what reached the redeemer is
/// `redeem_pays_exactly_what_it_records`.
#[rule]
pub fn redeem_pays_proportional_claim_rounded_down() {
    let accs = cvlr_deserialize_nondet_accounts();
    let amount: u64 = nondet();
    // -- the proved shared invariant (invariant_rules::vault_solvent_*)
    cvlr_assume!(vault_solvent_in(&accs[VAULT]));

    let shares_pre = NativeInt::from(vault_shares_in(&accs[VAULT]));
    let assets_pre = NativeInt::from(vault_assets_in(&accs[VAULT]));

    process_redeem_shares(&accs, amount).unwrap();

    let assets_post = NativeInt::from(vault_assets_in(&accs[VAULT]));
    cvlr_assert!(assets_post <= assets_pre);
    let paid = assets_pre - assets_post;
    let redeemed = NativeInt::from(amount);
    clog!(amount, shares_pre, assets_pre, assets_post, paid);

    cvlr_assert!((paid + NativeInt::from(1u64)) * shares_pre > redeemed * assets_pre);
}

// ---------------------------------------------------------------------------
// deposit_then_redeem_returns_no_more_than_deposited
// ---------------------------------------------------------------------------

/// A deposit followed at once by the redemption of the shares it minted, on
/// the accounting functions the two handlers call on the vault record: the
/// redemption pays no more than the deposit took.
macro_rules! deposit_then_redeem_returns_no_more_than_deposited {
    ($rule:ident, $deposit:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault: Vault = nondet();
            // -- the proved shared invariant (invariant_rules::vault_solvent_*)
            cvlr_assume!(vault_solvent(&vault));
            let amount: u64 = nondet();
            clog!(amount, vault);

            let deposited = $deposit(&mut vault, amount).unwrap();
            clog!(deposited, vault);
            let redeemed = vault_redeem_shares(&mut vault, deposited.shares_to_user).unwrap();
            clog!(redeemed, vault);

            cvlr_assert!(redeemed.assets_to_user <= deposited.assets_to_vault);
        }
    };
}

deposit_then_redeem_returns_no_more_than_deposited!(
    deposit_then_redeem_returns_no_more_than_deposited_deposit,
    vault_deposit_assets
);
deposit_then_redeem_returns_no_more_than_deposited!(
    deposit_then_redeem_returns_no_more_than_deposited_deposit_exact,
    vault_deposit_assets_exact
);

// ---------------------------------------------------------------------------
// share_holder_can_redeem
// ---------------------------------------------------------------------------

/// The conditions `share_holder_can_redeem` names: a positive amount that is at
/// most the vault's recorded shares, a solvent vault, the accounts the vault
/// names, a signer, the SPL Token program, and a redeemer's asset account that
/// is not the vault's own.
macro_rules! assume_redeemable {
    ($accs:ident, $amount:ident) => {
        // -- the proved shared invariant (invariant_rules::vault_solvent_*)
        cvlr_assume!(vault_solvent_in(&$accs[VAULT]));
        cvlr_assume!($amount > 0);
        cvlr_assume!($amount <= vault_shares_in(&$accs[VAULT]));
        cvlr_assume!(vault_mints_differ(&$accs[VAULT]));
        cvlr_assume!(vault_names_assets_account(&$accs[VAULT], $accs[VAULT_ASSETS].key));
        cvlr_assume!(vault_names_assets_mint(&$accs[VAULT], $accs[ASSETS_MINT].key));
        cvlr_assume!(vault_names_shares_mint(&$accs[VAULT], $accs[SHARES_MINT].key));
        cvlr_assume!($accs[AUTHORITY].is_signer);
        cvlr_assume!($accs[TOKEN_PROGRAM].key == &spl_token::ID);
        cvlr_assume!($accs[USER_ASSETS].key != $accs[VAULT_ASSETS].key);
    };
}

/// Under those conditions the handler does not return an error.
///
/// What this does not show: the account checks in the loader are guards that
/// panic in the verification build, and the token stand-ins drop an execution
/// whose source balance is too small. An execution that ends in either never
/// reaches the assertion. `share_holder_can_redeem_reached` shows that some
/// execution does succeed, and `share_holder_can_redeem_error_reachable` that
/// the handler's error path is live in the model.
#[rule]
pub fn share_holder_can_redeem_never_errors() {
    let accs = cvlr_deserialize_nondet_accounts();
    let amount: u64 = nondet();
    assume_redeemable!(accs, amount);
    clog!(amount, vault_shares_in(&accs[VAULT]), vault_assets_in(&accs[VAULT]));

    let result = process_redeem_shares(&accs, amount);
    cvlr_assert!(result.is_ok());
}

/// Under the same conditions, a redemption succeeds.
#[rule]
pub fn share_holder_can_redeem_reached() {
    let accs = cvlr_deserialize_nondet_accounts();
    let amount: u64 = nondet();
    assume_redeemable!(accs, amount);

    let result = process_redeem_shares(&accs, amount);
    cvlr_satisfy!(result.is_ok());
}

/// The same pre-state with one condition broken, more shares than the vault
/// records: the handler's error path is reachable, so the rule above that
/// asserts `is_ok` is not passing for want of one.
#[rule]
pub fn share_holder_can_redeem_error_reachable() {
    let accs = cvlr_deserialize_nondet_accounts();
    let amount: u64 = nondet();
    cvlr_assume!(vault_solvent_in(&accs[VAULT]));
    cvlr_assume!(amount > vault_shares_in(&accs[VAULT]));

    let result = process_redeem_shares(&accs, amount);
    cvlr_satisfy!(result.is_err());
}
