//! The rules for the `redemptions` component: `process_redeem_shares`.
//! Accounts: 0 vault, 1 vault assets, 2 assets mint, 3 shares mint, 4 user shares, 5 authority,
//! 6 user assets, 7 token program.

use super::invariants::*;
use crate::operations::*;
use cvlr::prelude::*;
use cvlr_solana::{cvlr_deserialize_nondet_accounts, token::spl_mint_get_supply};

#[rule]
pub fn redeem_binds_accounts() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    let cfg = config(&accs[0]);
    run_redeem_shares(&accs[..]);
    cvlr_assert!(accs[5].is_signer);
    cvlr_assert!(*accs[1].key == cfg.vault_assets_account);
    cvlr_assert!(*accs[2].key == cfg.assets_mint);
    cvlr_assert!(*accs[3].key == cfg.shares_mint);
    core::mem::forget(accs);
}

#[rule]
pub fn redeem_rejects_self_transfer() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    run_redeem_shares(&accs[..]);
    cvlr_assert!(accs[1].key != accs[6].key);
    core::mem::forget(accs);
}

/// Vault, supply and user shares all fall by exactly the amount.
#[rule]
pub fn redeem_burns_exact_amount() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    let pre = totals(&accs[0]);
    let (supply, user) = (spl_mint_get_supply(&accs[3]), amount_of(&accs[4]));
    let amount = run_redeem_shares(&accs[..]);
    let post = totals(&accs[0]);
    let (supply2, user2) = (spl_mint_get_supply(&accs[3]), amount_of(&accs[4]));
    clog!(pre.shares, post.shares, supply, supply2, user, user2);
    cvlr_assert!(n(pre.shares) == n(post.shares) + n(amount));
    cvlr_assert!(n(supply) == n(supply2) + n(amount));
    cvlr_assert!(n(user) == n(user2) + n(amount));
    core::mem::forget(accs);
}

/// The assets that leave the vault are what the user gets and what the vault stops recording.
#[rule]
pub fn redeem_moves_recorded_assets() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    let pre = totals(&accs[0]);
    let (va, ua) = (amount_of(&accs[1]), amount_of(&accs[6]));
    run_redeem_shares(&accs[..]);
    let post = totals(&accs[0]);
    let (va2, ua2) = (amount_of(&accs[1]), amount_of(&accs[6]));
    clog!(pre.assets, post.assets, va, va2, ua, ua2);
    cvlr_assert!(n(va) + n(post.assets) == n(va2) + n(pre.assets));
    cvlr_assert!(n(va) + n(ua) == n(va2) + n(ua2));
    core::mem::forget(accs);
}

/// The payout is at most the pro-rata value of the shares.
#[rule]
pub fn redeem_payout_pro_rata() {
    let mut vault = solvent_vault();
    let pre = Totals::of(&vault);
    let shares: u64 = nondet();
    let e = vault_redeem_shares(&mut vault, shares).unwrap();
    clog!(pre.shares, pre.assets, shares, e);
    cvlr_assert!(n(e.assets_to_user) * n(pre.shares) <= n(shares) * n(pre.assets));
}

/// Splitting a redemption never pays more.
#[rule]
pub fn redeem_split_no_gain() {
    let vault = solvent_vault();
    let (mut one, mut two) = (vault, vault);
    let a: u64 = nondet();
    let b: u64 = nondet();
    let whole = vault_redeem_shares(&mut one, a.checked_add(b).unwrap()).unwrap();
    let first = vault_redeem_shares(&mut two, a).unwrap();
    let second = vault_redeem_shares(&mut two, b).unwrap();
    clog!(whole, first, second);
    cvlr_assert!(n(first.assets_to_user) + n(second.assets_to_user) <= n(whole.assets_to_user));
}

/// Redeeming every share pays every asset and leaves none behind.
#[rule]
pub fn redeem_all_pays_all() {
    let mut vault = solvent_vault();
    let pre = Totals::of(&vault);
    cvlr_assume!(pre.shares > 0);
    let e = vault_redeem_shares(&mut vault, pre.shares).unwrap();
    clog!(pre.shares, pre.assets, e);
    cvlr_assert!(e.assets_to_user == pre.assets);
    cvlr_assert!(vault.num_assets() == 0 && vault.num_shares() == 0);
}

/// Redeeming within the outstanding shares never returns Err.
#[rule]
pub fn redeem_never_errs_for_holders() {
    let mut vault = solvent_vault();
    let pre = Totals::of(&vault);
    let shares: u64 = nondet();
    cvlr_assume!(shares > 0 && shares <= pre.shares);
    let res = vault_redeem_shares(&mut vault, shares);
    clog!(pre.shares, pre.assets, shares);
    cvlr_assert!(res.is_ok());
}

/// Probe beside the rule above: an Err path exists in the model outside its precondition.
#[rule]
pub fn redeem_err_path_exists() {
    let mut vault = solvent_vault();
    let res = vault_redeem_shares(&mut vault, nondet());
    cvlr_satisfy!(res.is_err());
}

/// More shares never pay less.
#[rule]
pub fn redeem_payout_monotone() {
    let vault = solvent_vault();
    let (mut lo, mut hi) = (vault, vault);
    let a: u64 = nondet();
    let b: u64 = nondet();
    cvlr_assume!(a <= b);
    let ea = vault_redeem_shares(&mut lo, a).unwrap();
    let eb = vault_redeem_shares(&mut hi, b).unwrap();
    clog!(a, b, ea, eb);
    cvlr_assert!(ea.assets_to_user <= eb.assets_to_user);
}
