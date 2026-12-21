//! Structural invariants, assumed by every component's rules.
//!
//! This module is compiled into every component's build, so it also owns the
//! harness code the components share: the SPL Token stand-ins the program's CPI
//! wrappers are replaced with (`token_mocks`), the `Nondet` and `CvlrLog` impls
//! for the program's types, and the readers below. It holds no rules; the rules
//! that prove the invariants are in `invariant_rules`.

pub mod accounts;
pub mod log;
pub mod nondet;
pub mod token_mocks;

use crate::state::Vault;
use crate::VaultResult;
use solana_program::{account_info::AccountInfo, pubkey::Pubkey};
use std::mem::size_of;

/// A vault's recorded shares never exceed its recorded assets.
///
/// Writers of `Vault::shares`: `Vault::mint_shares` and `Vault::burn_shares`.
/// Writers of `Vault::assets`: `Vault::add_token` and `Vault::del_token`.
/// Followed up to the handlers:
///
/// * `mint_shares`, `add_token` <- `vault_deposit_assets` <- `process_deposit`
/// * `mint_shares`, `add_token` <- `vault_deposit_assets_exact` <- `process_deposit_exact`
/// * `mint_shares`, `add_token` <- `vault_deposit_assets_with_fee` <- `process_deposit_with_fee`
/// * `burn_shares`, `del_token` <- `vault_redeem_shares` <- `process_redeem_shares`
/// * `add_token` <- `vault_update_reward` <- `process_update_reward`
/// * `del_token` <- `vault_process_slash` <- `process_slash`
///
/// `process_deposit_with_fee_exact` borrows the vault mutably and writes neither
/// field (`vault_deposit_assets_with_fee_exact` only computes); it has a step
/// all the same. `process_collect_fee` is not part of the crate's build. No
/// instruction creates a `Vault`; `Vault::new` is the program's only
/// constructor.
pub fn vault_solvent(vault: &Vault) -> bool {
    vault.num_shares() <= vault.num_assets()
}

/// [`vault_solvent`] of the vault record in `info`, read where the program
/// reads it: the first `size_of::<Vault>()` bytes of the account's data.
pub fn vault_solvent_in(info: &AccountInfo) -> bool {
    let data = info.try_borrow_data().unwrap();
    let vault = bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]);
    vault_solvent(vault)
}

/// The recorded shares of the vault record in `info`.
pub fn vault_shares_in(info: &AccountInfo) -> u64 {
    let data = info.try_borrow_data().unwrap();
    bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]).num_shares()
}

/// The recorded assets of the vault record in `info`.
pub fn vault_assets_in(info: &AccountInfo) -> u64 {
    let data = info.try_borrow_data().unwrap();
    bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]).num_assets()
}

/// The fee rate, in basis points, of the vault record in `info`.
pub fn vault_fee_bps_in(info: &AccountInfo) -> u64 {
    let data = info.try_borrow_data().unwrap();
    bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()])
        .fee_bps
        .into()
}

/// The amount of the SPL token account `info`, as the token stand-ins see it.
pub fn token_amount(info: &AccountInfo) -> u64 {
    cvlr_solana::token::spl_token_account_get_amount(info)
}

/// The supply of the SPL mint `info`, as the token stand-ins see it.
pub fn mint_supply(info: &AccountInfo) -> u64 {
    cvlr_solana::token::spl_mint_get_supply(info)
}

/// Whether the vault record in `info` names `key` as its asset token account.
pub fn vault_names_assets_account(info: &AccountInfo, key: &Pubkey) -> bool {
    let data = info.try_borrow_data().unwrap();
    &bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]).vault_assets_account == key
}

/// Whether the vault record in `info` names `key` as its asset mint.
pub fn vault_names_assets_mint(info: &AccountInfo, key: &Pubkey) -> bool {
    let data = info.try_borrow_data().unwrap();
    &bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]).assets_mint == key
}

/// Whether the vault record in `info` names `key` as its share mint.
pub fn vault_names_shares_mint(info: &AccountInfo, key: &Pubkey) -> bool {
    let data = info.try_borrow_data().unwrap();
    &bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]).shares_mint == key
}

/// Whether the vault record in `info` names `key` as its fee token account.
pub fn vault_names_fee_account(info: &AccountInfo, key: &Pubkey) -> bool {
    let data = info.try_borrow_data().unwrap();
    &bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]).fee_token_account == key
}

/// Whether the vault record in `info` names `key` as its slash admin.
pub fn vault_names_slash_admin(info: &AccountInfo, key: &Pubkey) -> bool {
    let data = info.try_borrow_data().unwrap();
    &bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]).slash_admin == key
}

/// Whether the vault record in `info` names two different mints, which is what
/// `Vault::validate` requires on every load.
pub fn vault_mints_differ(info: &AccountInfo) -> bool {
    let data = info.try_borrow_data().unwrap();
    let vault = bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]);
    vault.assets_mint != vault.shares_mint
}

/// What `shares` are redeemable for at the ratio of the vault record in `info`:
/// the program's own `Vault::convert_shares_to_assets`.
pub fn vault_shares_value_in(info: &AccountInfo, shares: u64) -> VaultResult<u64> {
    let data = info.try_borrow_data().unwrap();
    bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()]).convert_shares_to_assets(shares)
}
