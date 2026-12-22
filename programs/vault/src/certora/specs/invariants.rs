//! Structural invariants, assumed by every component's rules, and the shared harness code.
//! Rules live elsewhere; this module is compiled into every component's build.

use crate::processor::*;
use crate::state::Vault;
use cvlr::mathint::NativeInt;
use cvlr::prelude::*;
use cvlr_solana::token::spl_token_account_get_amount;
use solana_program::{account_info::AccountInfo, pubkey::Pubkey};
use std::mem::size_of;

/// Solvency: the vault never has more shares than assets.
///
/// Writers of `shares` and `assets`: `process_deposit`, `process_deposit_exact`,
/// `process_deposit_with_fee`, `process_redeem_shares`, `process_update_reward`, `process_slash`.
/// `process_deposit_with_fee_exact` borrows the vault mutably but writes neither field; it gets a
/// step all the same. No instruction creates a vault: the base case is `Vault::new()`.
pub fn solvent(t: &Totals) -> bool {
    t.shares <= t.assets
}

#[derive(Clone, Copy)]
pub struct Totals {
    pub shares: u64,
    pub assets: u64,
}

impl Totals {
    pub fn of(vault: &Vault) -> Self {
        Self {
            shares: vault.num_shares(),
            assets: vault.num_assets(),
        }
    }
}

/// Every `Vault` field that no instruction is meant to change, except `fee_amount`.
pub struct Config {
    pub admin: Pubkey,
    pub slash_admin: Pubkey,
    pub shares_mint: Pubkey,
    pub assets_mint: Pubkey,
    pub fee_token_account: Pubkey,
    pub vault_assets_account: Pubkey,
    pub shares_mint_bump: u8,
    pub assets_account_bump: u8,
    pub fee_bps: u64,
}

pub fn with_vault<R>(info: &AccountInfo, f: impl FnOnce(&Vault) -> R) -> R {
    let data = info.try_borrow_data().unwrap();
    f(bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]))
}

pub fn totals(info: &AccountInfo) -> Totals {
    with_vault(info, Totals::of)
}

pub fn fee_amount(info: &AccountInfo) -> u64 {
    with_vault(info, |v| v.fee_amount())
}

pub fn config(info: &AccountInfo) -> Config {
    with_vault(info, |v| Config {
        admin: v.admin,
        slash_admin: v.slash_admin,
        shares_mint: v.shares_mint,
        assets_mint: v.assets_mint,
        fee_token_account: v.fee_token_account,
        vault_assets_account: v.vault_assets_account,
        shares_mint_bump: v.vault_shares_mint_bump,
        assets_account_bump: v.vault_assets_account_bump,
        fee_bps: v.fee_bps.into(),
    })
}

pub fn amount_of(info: &AccountInfo) -> u64 {
    spl_token_account_get_amount(info)
}

pub fn n(x: u64) -> NativeInt {
    NativeInt::from(x)
}

/// A nondet vault that satisfies the proved solvency invariant.
pub fn solvent_vault() -> Vault {
    let vault: Vault = nondet();
    cvlr_assume!(solvent(&Totals::of(&vault)));
    vault
}

// Each handler, run from an arbitrary amount and kept only when it succeeds. Returns the amount.
macro_rules! runner {
    ($name:ident, $handler:ident) => {
        pub fn $name(accs: &[AccountInfo]) -> u64 {
            let amount: u64 = nondet();
            clog!(amount);
            $handler(accs, amount).unwrap();
            amount
        }
    };
}
runner!(run_deposit, process_deposit);
runner!(run_deposit_exact, process_deposit_exact);
runner!(run_deposit_with_fee, process_deposit_with_fee);
runner!(run_deposit_with_fee_exact, process_deposit_with_fee_exact);
runner!(run_redeem_shares, process_redeem_shares);
runner!(run_slash, process_slash);
pub fn run_update_reward(accs: &[AccountInfo]) -> u64 {
    process_update_reward(accs).unwrap();
    0
}
