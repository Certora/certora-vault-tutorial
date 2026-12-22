//! Stand-ins for the program's four SPL Token CPI wrappers
//! (`processor/spl_token_utils.rs`), compiled in under the `certora` feature.
//!
//! The Prover does not model what a CPI does, so a rule about token balances
//! would otherwise pass because nothing moved. Each stand-in keeps the
//! wrapper's signature and applies the amount to the accounts it is given,
//! through CVLR's model of SPL Token. The model moves amounts only: it checks
//! no owner, mint, delegate or signer. Building the instruction (which account
//! is the source, which program is called, which seeds sign) is not covered.

use cvlr_solana::token as model;
use solana_program::{account_info::AccountInfo, entrypoint::ProgramResult};

pub fn transfer_from_user<'a>(
    amount: u64,
    vault_assets: &AccountInfo<'a>,
    user_assets: &AccountInfo<'a>,
    _mint: &AccountInfo<'a>,
    authority: &AccountInfo<'a>,
    _spl_token_program: &AccountInfo<'a>,
) -> ProgramResult {
    model::spl_token_transfer(user_assets, vault_assets, authority, amount)
}

pub fn mint_shares<'a>(
    amount: u64,
    user_shares_account: &AccountInfo<'a>,
    mint: &AccountInfo<'a>,
    _spl_token_program: &AccountInfo<'a>,
    _mint_signer_seeds: &[&[u8]],
) -> ProgramResult {
    model::spl_mint_to(mint, user_shares_account, mint, amount)
}

pub fn burn_shares<'a>(
    amount: u64,
    user_shares_account: &AccountInfo<'a>,
    mint: &AccountInfo<'a>,
    authority: &AccountInfo<'a>,
    _spl_token_program: &AccountInfo<'a>,
) -> ProgramResult {
    model::spl_burn(mint, user_shares_account, authority, amount)
}

pub fn transfer_from_vault<'a>(
    amount: u64,
    vault_assets: &AccountInfo<'a>,
    user_assets: &AccountInfo<'a>,
    _mint: &AccountInfo<'a>,
    _spl_token_program: &AccountInfo<'a>,
    _vault_assets_signer_seeds: &[&[u8]],
) -> ProgramResult {
    model::spl_token_transfer(vault_assets, user_assets, vault_assets, amount)
}
