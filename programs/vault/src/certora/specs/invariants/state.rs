//! Account layouts, shapes and readers shared by the rules.

use core::mem::size_of;

use cvlr::{mathint::NativeInt, prelude::*};
use cvlr_solana::token::{spl_mint_get_supply, spl_token_account_get_amount};
use solana_program::{account_info::AccountInfo, entrypoint::ProgramResult};

use super::{no_stored_fee, shares_within_assets};
use crate::state::Vault;

/// The vault is the first account of every handler.
pub const VAULT: usize = 0;

/// Where a handler's loader reads each account. An account the handler does
/// not take points at a spare one it never sees (12 to 15).
#[derive(Clone, Copy)]
pub struct Layout {
    pub vault_assets: usize,
    pub fee_account: usize,
    pub assets_mint: usize,
    pub shares_mint: usize,
    /// The user's token account; the destination of a slash.
    pub user_assets: usize,
    pub user_shares: usize,
    pub authority: usize,
    pub token_program: usize,
}

const NO_FEE_ACCOUNT: usize = 12;
const NO_SHARES_MINT: usize = 13;
const NO_USER_SHARES: usize = 14;
const NO_ACCOUNT: usize = 15;

/// `process_deposit`, `process_deposit_exact`.
pub const DEPOSIT: Layout = Layout {
    vault_assets: 1,
    fee_account: NO_FEE_ACCOUNT,
    assets_mint: 2,
    shares_mint: 3,
    user_assets: 4,
    authority: 5,
    user_shares: 6,
    token_program: 7,
};

/// `process_deposit_with_fee`, `process_deposit_with_fee_exact`.
pub const FEE_DEPOSIT: Layout = Layout {
    vault_assets: 1,
    fee_account: 2,
    assets_mint: 3,
    shares_mint: 4,
    user_assets: 5,
    authority: 6,
    user_shares: 7,
    token_program: 8,
};

/// `process_redeem_shares`.
pub const REDEEM: Layout = Layout {
    vault_assets: 1,
    fee_account: NO_FEE_ACCOUNT,
    assets_mint: 2,
    shares_mint: 3,
    user_shares: 4,
    authority: 5,
    user_assets: 6,
    token_program: 7,
};

/// `process_slash`.
pub const SLASH: Layout = Layout {
    vault_assets: 1,
    fee_account: NO_FEE_ACCOUNT,
    shares_mint: NO_SHARES_MINT,
    user_assets: 2,
    user_shares: NO_USER_SHARES,
    assets_mint: 3,
    authority: 4,
    token_program: 5,
};

/// `process_update_reward`.
pub const UPDATE_REWARD: Layout = Layout {
    vault_assets: 1,
    fee_account: NO_FEE_ACCOUNT,
    assets_mint: NO_ACCOUNT,
    shares_mint: NO_SHARES_MINT,
    user_assets: NO_ACCOUNT,
    user_shares: NO_USER_SHARES,
    authority: NO_ACCOUNT,
    token_program: NO_ACCOUNT,
};

/// `process_update_reward` with the signature of the other handlers. It takes
/// no amount.
#[inline(always)]
pub fn update_reward(accounts: &[AccountInfo], _amount: u64) -> ProgramResult {
    crate::processor::process_update_reward(accounts)
}

pub fn assume_vault(info: &AccountInfo) {
    cvlr_assume!(info.data_len() == size_of::<Vault>());
}

/// 165 bytes, the size SPL Token requires of a token account.
pub fn assume_token_account(info: &AccountInfo) {
    cvlr_assume!(info.data_len() == 165);
}

/// 82 bytes, the size SPL Token requires of a mint.
pub fn assume_mint(info: &AccountInfo) {
    cvlr_assume!(info.data_len() == 82);
}

/// Sizes only. SPL Token refuses an account or mint of another size
/// (Token-2022 is not accepted: the loaders pin the program id).
pub fn assume_shapes(a: &[AccountInfo], at: Layout) {
    assume_vault(&a[VAULT]);
    assume_token_account(&a[at.vault_assets]);
    assume_token_account(&a[at.user_assets]);
    assume_token_account(&a[at.user_shares]);
    assume_token_account(&a[at.fee_account]);
    assume_mint(&a[at.shares_mint]);
}

/// The invariants proved by `invariant_rules`, for the vault account.
pub fn assume_invariants(info: &AccountInfo) {
    cvlr_assume!(vault_satisfies(info, shares_within_assets));
    cvlr_assume!(vault_satisfies(info, no_stored_fee));
}

#[inline(always)]
pub fn vault_satisfies(info: &AccountInfo, predicate: fn(&Vault) -> bool) -> bool {
    with_vault(info, predicate)
}

/// Reads the vault account in place.
#[inline(always)]
pub fn with_vault<T>(info: &AccountInfo, read: impl FnOnce(&Vault) -> T) -> T {
    let data = info.data.borrow();
    read(bytemuck::from_bytes(&data[..size_of::<Vault>()]))
}

/// The vault's recorded `(shares, assets)`.
#[inline(always)]
pub fn shares_and_assets(info: &AccountInfo) -> (u64, u64) {
    with_vault(info, |vault| (vault.num_shares(), vault.num_assets()))
}

/// The vault's recorded fee rate, in basis points.
#[inline(always)]
pub fn fee_rate(info: &AccountInfo) -> u64 {
    with_vault(info, |vault| vault.fee_bps.into())
}

/// Tokens in a token account.
#[inline(always)]
pub fn tokens(info: &AccountInfo) -> u64 {
    spl_token_account_get_amount(info)
}

/// Shares in existence.
#[inline(always)]
pub fn supply(info: &AccountInfo) -> u64 {
    spl_mint_get_supply(info)
}

/// A `u64` as a mathematical integer, for sums and products beyond 64 bits.
#[inline(always)]
pub fn exact(value: u64) -> NativeInt {
    NativeInt::from(value)
}

/// Arbitrary accounts of the right sizes, a vault that satisfies the proved
/// invariants, and an arbitrary amount.
macro_rules! arbitrary_call {
    ($accounts:ident, $amount:ident, $at:expr) => {
        let all = cvlr_solana::cvlr_deserialize_nondet_accounts();
        let $accounts: &[solana_program::account_info::AccountInfo] = &all;
        assume_shapes($accounts, $at);
        assume_invariants(&$accounts[VAULT]);
        let $amount: u64 = nondet();
    };
}
pub(crate) use arbitrary_call;

/// The user's token account, or a slash's destination, is not the vault's own.
/// Three deposits and redemption check this. A slash does not: see
/// `slash_refuses_vault_as_destination`. For `process_deposit`, SPL Token
/// stands in the way: the
/// vault's token account is a program address that is its own owner, so nobody
/// can sign a transfer out of it. The token model checks no owner.
macro_rules! assume_user_is_not_vault {
    ($accounts:ident, $at:expr) => {
        cvlr_assume!($accounts[$at.user_assets].key != $accounts[$at.vault_assets].key);
    };
}
pub(crate) use assume_user_is_not_vault;

/// The vault's fee account is neither its asset account nor the user's. The
/// vault stores the key and nothing checks it: see
/// `fee_deposit_requires_separate_fee_account`.
macro_rules! assume_separate_fee_account {
    ($accounts:ident, $at:expr) => {
        cvlr_assume!($accounts[$at.fee_account].key != $accounts[$at.vault_assets].key);
        cvlr_assume!($accounts[$at.fee_account].key != $accounts[$at.user_assets].key);
    };
}
pub(crate) use assume_separate_fee_account;

/// The account list of `process_redeem_shares` for the user of a deposit.
macro_rules! redeem_accounts {
    ($accounts:ident, $at:expr) => {
        [
            $accounts[VAULT].clone(),
            $accounts[$at.vault_assets].clone(),
            $accounts[$at.assets_mint].clone(),
            $accounts[$at.shares_mint].clone(),
            $accounts[$at.user_shares].clone(),
            $accounts[$at.authority].clone(),
            $accounts[$at.user_assets].clone(),
            $accounts[$at.token_program].clone(),
        ]
    };
}
pub(crate) use redeem_accounts;
