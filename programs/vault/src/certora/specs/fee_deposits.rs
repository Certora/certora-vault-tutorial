//! The rules for the `fee_deposits` component: `process_deposit_with_fee` and
//! `process_deposit_with_fee_exact`.
//! Accounts: 0 vault, 1 vault assets, 2 fee account, 3 assets mint, 4 shares mint, 5 user assets,
//! 6 authority, 7 user shares, 8 token program.

use super::invariants::*;
use crate::operations::*;
use crate::utils::math::FeeBps;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;

/// The vault records exactly the assets taken and the shares issued.
macro_rules! records_effect {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault = solvent_vault();
            let pre = Totals::of(&vault);
            let e = $op(&mut vault, nondet()).unwrap();
            let post = Totals::of(&vault);
            clog!(pre.shares, pre.assets, post.shares, post.assets, e);
            cvlr_assert!(n(post.assets) == n(pre.assets) + n(e.assets_to_vault));
            cvlr_assert!(n(post.shares) == n(pre.shares) + n(e.shares_to_user));
        }
    };
}
records_effect!(fee_deposit_records_effect, vault_deposit_assets_with_fee);
records_effect!(fee_exact_deposit_records_effect, vault_deposit_assets_with_fee_exact);

macro_rules! fee_handler_accounts {
    ($bind:ident, $selfv:ident, $selff:ident, $feev:ident, $run:ident) => {
        /// The signer signed, and every account is the one the vault records.
        #[rule]
        pub fn $bind() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            let cfg = config(&accs[0]);
            $run(&accs[..]);
            cvlr_assert!(accs[6].is_signer);
            cvlr_assert!(*accs[1].key == cfg.vault_assets_account);
            cvlr_assert!(*accs[2].key == cfg.fee_token_account);
            cvlr_assert!(*accs[3].key == cfg.assets_mint);
            cvlr_assert!(*accs[4].key == cfg.shares_mint);
            core::mem::forget(accs);
        }
        /// The user's account is not the vault's assets account.
        #[rule]
        pub fn $selfv() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            $run(&accs[..]);
            cvlr_assert!(accs[5].key != accs[1].key);
            core::mem::forget(accs);
        }
        /// The user's account is not the fee account.
        #[rule]
        pub fn $selff() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            $run(&accs[..]);
            cvlr_assert!(accs[5].key != accs[2].key);
            core::mem::forget(accs);
        }
        /// The fee account is not the vault's assets account.
        #[rule]
        pub fn $feev() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            $run(&accs[..]);
            cvlr_assert!(accs[2].key != accs[1].key);
            core::mem::forget(accs);
        }
    };
}
fee_handler_accounts!(fee_deposit_binds_accounts, fee_deposit_rejects_vault_source, fee_deposit_rejects_fee_source, fee_deposit_fee_account_not_vault, run_deposit_with_fee);
fee_handler_accounts!(fee_exact_binds_accounts, fee_exact_rejects_vault_source, fee_exact_rejects_fee_source, fee_exact_fee_account_not_vault, run_deposit_with_fee_exact);

/// Token movements of a fee deposit, with pairwise distinct token accounts.
#[rule]
pub fn fee_deposit_conserves_value() {
    let accs = Box::new(cvlr_deserialize_nondet_accounts());
    cvlr_assume!(accs[1].key != accs[2].key && accs[5].key != accs[2].key);
    let pre = totals(&accs[0]);
    let (va, fa, ua) = (amount_of(&accs[1]), amount_of(&accs[2]), amount_of(&accs[5]));
    let amount = run_deposit_with_fee(&accs[..]);
    let post = totals(&accs[0]);
    let (va2, fa2, ua2) = (amount_of(&accs[1]), amount_of(&accs[2]), amount_of(&accs[5]));
    clog!(va, fa, ua, va2, fa2, ua2);
    cvlr_assert!(n(ua) == n(ua2) + n(amount));
    cvlr_assert!(n(va2) + n(fa2) == n(va) + n(fa) + n(amount));
    cvlr_assert!(n(va2) + n(pre.assets) == n(va) + n(post.assets));
    core::mem::forget(accs);
}

/// The user never pays more than the amount offered.
macro_rules! debit_bounded {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault = solvent_vault();
            let amount: u64 = nondet();
            let e = $op(&mut vault, amount).unwrap();
            clog!(amount, e);
            cvlr_assert!(n(e.assets_to_vault) + n(e.assets_to_fee) <= n(amount));
        }
    };
}
debit_bounded!(fee_deposit_debit_bounded, vault_deposit_assets_with_fee);
debit_bounded!(fee_exact_debit_bounded, vault_deposit_assets_with_fee_exact);

/// The fee is at least the exact rate on the amount charged, so it is positive when the rate is.
macro_rules! fee_rounds_up {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault = solvent_vault();
            let bps: u64 = vault.fee_bps.into();
            let e = $op(&mut vault, nondet()).unwrap();
            let charged = n(e.assets_to_vault) + n(e.assets_to_fee);
            clog!(bps, e);
            cvlr_assert!(n(e.assets_to_fee) * n(10_000) >= charged * n(bps));
        }
    };
}
fee_rounds_up!(fee_deposit_fee_rounds_up, vault_deposit_assets_with_fee);
fee_rounds_up!(fee_exact_fee_rounds_up, vault_deposit_assets_with_fee_exact);

/// For the same shares at a 1:1 rate, both variants charge the same fee.
#[rule]
pub fn fee_exact_same_rate() {
    let vault = solvent_vault();
    cvlr_assume!(vault.num_shares() == vault.num_assets());
    let (mut a, mut b) = (vault, vault);
    let amount: u64 = nondet();
    let plain = vault_deposit_assets_with_fee(&mut a, amount).unwrap();
    let exact = vault_deposit_assets_with_fee_exact(&mut b, amount).unwrap();
    clog!(amount, plain, exact);
    cvlr_assert!(plain.shares_to_user == exact.shares_to_user);
    cvlr_assert!(plain.assets_to_fee == exact.assets_to_fee);
}

/// Fee computation returns Ok on every valid rate and amount.
#[rule]
pub fn fee_computation_ok() {
    let bps: u64 = nondet();
    let amount: u64 = nondet();
    cvlr_assume!(bps <= 10_000);
    let fee = FeeBps::try_from(bps).unwrap();
    let res = fee.apply(amount);
    clog!(bps, amount);
    cvlr_assert!(res.is_ok());
    let g = res.unwrap();
    cvlr_assert!(g.fee <= amount);
    cvlr_assert!(n(g.net_amount) + n(g.fee) == n(amount));
}

/// A stored rate above 100% never leads to a success.
macro_rules! invalid_bps_rejected {
    ($rule:ident, $run:ident) => {
        #[rule]
        pub fn $rule() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            let bps = config(&accs[0]).fee_bps;
            $run(&accs[..]);
            clog!(bps);
            cvlr_assert!(bps <= 10_000);
            core::mem::forget(accs);
        }
    };
}
invalid_bps_rejected!(fee_deposit_rejects_invalid_bps, run_deposit_with_fee);
invalid_bps_rejected!(fee_exact_rejects_invalid_bps, run_deposit_with_fee_exact);
