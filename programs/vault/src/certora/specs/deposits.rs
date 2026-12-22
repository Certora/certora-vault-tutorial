//! The rules for the `deposits` component: `process_deposit` and `process_deposit_exact`.
//! Accounts: 0 vault, 1 vault assets, 2 assets mint, 3 shares mint, 4 user assets, 5 authority,
//! 6 user shares, 7 token program.

use super::invariants::*;
use crate::operations::*;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;

/// A success never has the vault's own assets account as the source.
macro_rules! rejects_self_transfer {
    ($rule:ident, $run:ident) => {
        #[rule]
        pub fn $rule() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            $run(&accs[..]);
            cvlr_assert!(accs[1].key != accs[4].key);
            core::mem::forget(accs);
        }
    };
}
rejects_self_transfer!(deposit_rejects_vault_source, run_deposit);
rejects_self_transfer!(deposit_exact_rejects_vault_source, run_deposit_exact);

/// Success only with a signer and with the mints and assets account the vault records.
macro_rules! binds_accounts {
    ($rule:ident, $run:ident) => {
        #[rule]
        pub fn $rule() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            let cfg = config(&accs[0]);
            $run(&accs[..]);
            cvlr_assert!(accs[5].is_signer);
            cvlr_assert!(*accs[1].key == cfg.vault_assets_account);
            cvlr_assert!(*accs[2].key == cfg.assets_mint);
            cvlr_assert!(*accs[3].key == cfg.shares_mint);
            cvlr_assert!(cfg.assets_mint != cfg.shares_mint);
            core::mem::forget(accs);
        }
    };
}
binds_accounts!(deposit_binds_accounts, run_deposit);
binds_accounts!(deposit_exact_binds_accounts, run_deposit_exact);

/// deposit takes exactly `amount` and mints floor(amount * shares / assets).
#[rule]
pub fn deposit_share_formula() {
    let mut vault = solvent_vault();
    let pre = Totals::of(&vault);
    let amount: u64 = nondet();
    let e = vault_deposit_assets(&mut vault, amount).unwrap();
    clog!(pre.shares, pre.assets, amount, e);
    cvlr_assert!(e.assets_to_vault == amount);
    cvlr_assert!(e.assets_to_fee == 0);
    if pre.shares == pre.assets {
        cvlr_assert!(e.shares_to_user == amount);
    } else {
        let due = n(amount) * n(pre.shares);
        cvlr_assert!(n(e.shares_to_user) * n(pre.assets) <= due);
        cvlr_assert!(due < (n(e.shares_to_user) + n(1)) * n(pre.assets));
    }
}

/// deposit_exact mints the shares deposit would and takes no more than deposit would.
#[rule]
pub fn deposit_exact_agrees_with_deposit() {
    let vault = solvent_vault();
    let (mut a, mut b) = (vault, vault);
    let amount: u64 = nondet();
    let plain = vault_deposit_assets(&mut a, amount).unwrap();
    let exact = vault_deposit_assets_exact(&mut b, amount).unwrap();
    clog!(plain, exact);
    cvlr_assert!(plain.shares_to_user == exact.shares_to_user);
    cvlr_assert!(exact.assets_to_vault <= plain.assets_to_vault);
    cvlr_assert!(exact.assets_to_vault <= amount);
}

/// The exact variant charges at least the pro-rata value of the shares it mints.
#[rule]
pub fn deposit_exact_charges_pro_rata() {
    let mut vault = solvent_vault();
    let pre = Totals::of(&vault);
    let amount: u64 = nondet();
    let e = vault_deposit_assets_exact(&mut vault, amount).unwrap();
    clog!(pre.shares, pre.assets, amount, e);
    cvlr_assert!(n(e.assets_to_vault) * n(pre.shares) >= n(e.shares_to_user) * n(pre.assets));
}

/// Depositing and immediately redeeming never returns more than the deposit took.
macro_rules! roundtrip_no_profit {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault = solvent_vault();
            let d = $op(&mut vault, nondet()).unwrap();
            let r = vault_redeem_shares(&mut vault, d.shares_to_user).unwrap();
            clog!(d, r);
            cvlr_assert!(r.assets_to_user <= d.assets_to_vault);
        }
    };
}
roundtrip_no_profit!(deposit_roundtrip_no_profit, vault_deposit_assets);
roundtrip_no_profit!(deposit_exact_roundtrip_no_profit, vault_deposit_assets_exact);

/// The exact variant loses the depositor at most one atom.
#[rule]
pub fn deposit_exact_roundtrip_loss_one_atom() {
    let mut vault = solvent_vault();
    let d = vault_deposit_assets_exact(&mut vault, nondet()).unwrap();
    let r = vault_redeem_shares(&mut vault, d.shares_to_user).unwrap();
    clog!(d, r);
    cvlr_assert!(n(r.assets_to_user) + n(1) >= n(d.assets_to_vault));
}

/// Slippage: the shares received are worth what was paid, to within one atom.
#[rule]
pub fn deposit_slippage_one_atom() {
    let mut vault = solvent_vault();
    let pre = Totals::of(&vault);
    let d = vault_deposit_assets(&mut vault, nondet()).unwrap();
    let r = vault_redeem_shares(&mut vault, d.shares_to_user).unwrap();
    clog!(pre.shares, pre.assets, d, r);
    cvlr_assert!(n(r.assets_to_user) + n(1) >= n(d.assets_to_vault));
}

/// Attacker deposits, donates and syncs, the victim deposits, the attacker redeems: no profit.
macro_rules! donation_no_gain {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault = solvent_vault();
            let a = vault_deposit_assets(&mut vault, nondet()).unwrap();
            let donation: u64 = nondet();
            let synced = vault.num_assets().checked_add(donation).unwrap();
            vault_update_reward(&mut vault, synced).unwrap();
            let v = $op(&mut vault, nondet()).unwrap();
            let r = vault_redeem_shares(&mut vault, a.shares_to_user).unwrap();
            clog!(a, donation, v, r);
            cvlr_assert!(n(r.assets_to_user) <= n(a.assets_to_vault) + n(donation));
        }
    };
}
donation_no_gain!(donation_no_gain_deposit, vault_deposit_assets);
donation_no_gain!(donation_no_gain_deposit_exact, vault_deposit_assets_exact);

/// Reachability: a vault with assets and no shares can still take some deposit.
macro_rules! live_without_shares {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault = solvent_vault();
            cvlr_assume!(vault.num_shares() == 0 && vault.num_assets() > 0);
            let amount: u64 = nondet();
            let res = $op(&mut vault, amount);
            cvlr_satisfy!(res.is_ok());
        }
    };
}
live_without_shares!(deposit_live_when_no_shares, vault_deposit_assets);
live_without_shares!(deposit_exact_live_when_no_shares, vault_deposit_assets_exact);

/// Control for the two probes above: the state is reached from an empty vault by one donation.
#[rule]
pub fn no_shares_state_is_reachable() {
    let mut vault = solvent_vault();
    cvlr_assume!(vault.num_shares() == 0 && vault.num_assets() == 0);
    vault_update_reward(&mut vault, nondet()).unwrap();
    cvlr_satisfy!(vault.num_shares() == 0 && vault.num_assets() > 0);
}

/// A vault that charges a fee cannot be deposited into fee-free.
macro_rules! fee_vault_not_fee_free {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault = solvent_vault();
            let fee_bps: u64 = vault.fee_bps.into();
            let e = $op(&mut vault, nondet()).unwrap();
            clog!(fee_bps, e);
            cvlr_assert!(fee_bps == 0 || e.assets_to_fee > 0);
        }
    };
}
fee_vault_not_fee_free!(deposit_not_fee_free, vault_deposit_assets);
fee_vault_not_fee_free!(deposit_exact_not_fee_free, vault_deposit_assets_exact);
