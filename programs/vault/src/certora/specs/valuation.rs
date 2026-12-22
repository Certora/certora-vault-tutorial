//! The rules for the `valuation` component: `process_update_reward` and `process_slash`.
//! Reward accounts: 0 vault, 1 vault assets. Slash accounts: 0 vault, 1 vault assets,
//! 2 destination, 3 assets mint, 4 authority, 5 token program.

use super::invariants::*;
use crate::operations::*;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;

/// A reward sync records the balance of the vault's own account and changes no share.
#[rule]
pub fn update_reward_records_balance() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    let cfg = config(&accs[0]);
    let pre = totals(&accs[0]);
    let balance = amount_of(&accs[1]);
    run_update_reward(&accs[..]);
    let post = totals(&accs[0]);
    clog!(pre.assets, post.assets, balance);
    cvlr_assert!(*accs[1].key == cfg.vault_assets_account);
    cvlr_assert!(post.assets == balance);
    cvlr_assert!(post.assets >= pre.assets);
    cvlr_assert!(post.shares == pre.shares);
    core::mem::forget(accs);
}

/// A second sync with the same balance succeeds and changes nothing.
#[rule]
pub fn update_reward_idempotent() {
    let mut vault = solvent_vault();
    let balance: u64 = nondet();
    vault_update_reward(&mut vault, balance).unwrap();
    let first = Totals::of(&vault);
    let res = vault_update_reward(&mut vault, balance);
    cvlr_assert!(res.is_ok());
    let second = Totals::of(&vault);
    clog!(first.assets, second.assets);
    cvlr_assert!(first.assets == second.assets && first.shares == second.shares);
}

/// A sync never errs when the balance covers the recorded assets.
#[rule]
pub fn update_reward_never_errs_when_backed() {
    let mut vault = solvent_vault();
    let balance: u64 = nondet();
    cvlr_assume!(balance >= vault.num_assets());
    let res = vault_update_reward(&mut vault, balance);
    cvlr_assert!(res.is_ok());
}

/// Depositing before a pending reward is synced earns none of it.
#[rule]
pub fn deposit_before_sync_earns_nothing() {
    let mut vault = solvent_vault();
    let pending: u64 = nondet();
    let d = vault_deposit_assets(&mut vault, nondet()).unwrap();
    let synced = vault.num_assets().checked_add(pending).unwrap();
    vault_update_reward(&mut vault, synced).unwrap();
    let r = vault_redeem_shares(&mut vault, d.shares_to_user).unwrap();
    clog!(pending, d, r);
    cvlr_assert!(r.assets_to_user <= d.assets_to_vault);
}

#[rule]
pub fn slash_only_by_slash_admin() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    let cfg = config(&accs[0]);
    run_slash(&accs[..]);
    cvlr_assert!(accs[4].is_signer);
    cvlr_assert!(*accs[4].key == cfg.slash_admin);
    core::mem::forget(accs);
}

/// slash checks the recorded assets account and the mint as the other instructions do.
#[rule]
pub fn slash_binds_accounts() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    let cfg = config(&accs[0]);
    run_slash(&accs[..]);
    cvlr_assert!(*accs[1].key == cfg.vault_assets_account);
    cvlr_assert!(*accs[3].key == cfg.assets_mint);
    core::mem::forget(accs);
}

#[rule]
pub fn slash_rejects_vault_destination() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    run_slash(&accs[..]);
    cvlr_assert!(accs[1].key != accs[2].key);
    core::mem::forget(accs);
}

/// With a destination other than the vault, tokens out equal the assets deducted.
#[rule]
pub fn slash_moves_exact_amount() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    cvlr_assume!(accs[1].key != accs[2].key);
    let pre = totals(&accs[0]);
    let (va, da) = (amount_of(&accs[1]), amount_of(&accs[2]));
    let amount = run_slash(&accs[..]);
    let post = totals(&accs[0]);
    let (va2, da2) = (amount_of(&accs[1]), amount_of(&accs[2]));
    clog!(pre.assets, post.assets, va, va2, da, da2);
    cvlr_assert!(n(pre.assets) == n(post.assets) + n(amount));
    cvlr_assert!(post.shares == pre.shares);
    cvlr_assert!(n(va) == n(va2) + n(amount));
    cvlr_assert!(n(da2) == n(da) + n(amount));
    core::mem::forget(accs);
}

/// Slashing within the margin above the shares never errs.
#[rule]
pub fn slash_never_errs_within_margin() {
    let mut vault = solvent_vault();
    let pre = Totals::of(&vault);
    let amount: u64 = nondet();
    cvlr_assume!(n(amount) + n(pre.shares) <= n(pre.assets));
    let res = vault_process_slash(&mut vault, amount);
    clog!(pre.shares, pre.assets, amount);
    cvlr_assert!(res.is_ok());
}
