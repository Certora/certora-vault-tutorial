//! Stand-ins for the token CPIs of `crate::processor::spl_token_utils`, moved here from the
//! tutorial's `certora/mocks/processor.rs`. The program's CPI functions are empty stubs; under
//! the `certora` feature `cvlr::mock_fn` replaces each with the function of the same name here.
//! Each is built on the cvlr-solana token models, which move amounts and perform none of the
//! Token program's checks (owner, authority and signer, mint match).

use cvlr::prelude::*;
use solana_program::{
    account_info::AccountInfo, entrypoint::ProgramResult, program_error::ProgramError,
};

pub fn spl_transfer_assets_from_user<'a>(
    amount: u64,
    vault_assets: &AccountInfo<'a>,
    user_assets: &AccountInfo<'a>,
    _mint: &AccountInfo<'a>,
    authority: &AccountInfo<'a>,
    _spl_token_program: &AccountInfo<'a>,
) -> ProgramResult {
    clog!("transferring assets from user");

    // We can use `spl_token_program` to know which token version we are and call either spl_token_transfer or spl_token_2022_transfer.
    // However, our mocks for spl_token_transfer and spl_token_2022_transfer are the same.
    // The Token program refuses a transfer of more than the source holds, also when source and
    // destination are the same account; the cvlr-solana model makes that check only for distinct
    // keys. Added at the barrier after round 1 (protocol judge, point 12).
    cvlr_assume!(cvlr_solana::token::spl_token_account_get_amount(user_assets) >= amount);
    cvlr_solana::token::spl_token_2022_transfer(user_assets, vault_assets, authority, amount)
}

pub fn spl_mint_shares<'a>(
    amount: u64,
    user_shares_account: &AccountInfo<'a>,
    mint: &AccountInfo<'a>,
    _spl_token_program: &AccountInfo<'a>,
) -> ProgramResult {
    clog!("minting shares");

    cvlr_solana::token::spl_mint_to(mint, user_shares_account, mint, amount)
}

pub fn spl_burn_shares<'a>(
    amount: u64,
    user_shares_account: &AccountInfo<'a>,
    mint: &AccountInfo<'a>,
    authority: &AccountInfo<'a>,
    _spl_token_program: &AccountInfo<'a>,
) -> ProgramResult {
    clog!("burning shares");

    cvlr_solana::token::spl_burn(mint, user_shares_account, authority, amount)
}

pub fn spl_transfer_assets_from_vault<'a>(
    amount: u64,
    vault_assets: &AccountInfo<'a>,
    user_assets: &AccountInfo<'a>,
    _mint: &AccountInfo<'a>,
    _spl_token_program: &AccountInfo<'a>,
) -> ProgramResult {
    clog!("transferring assets from vault");

    // The Token program refuses a transfer of more than the source holds, also when source and
    // destination are the same account; the cvlr-solana model makes that check only for distinct
    // keys. Added at the barrier after round 1 (protocol judge, point 12).
    cvlr_assume!(cvlr_solana::token::spl_token_account_get_amount(vault_assets) >= amount);
    cvlr_solana::token::spl_token_2022_transfer(vault_assets, user_assets, vault_assets, amount)
}

pub fn spl_token_account_amount(info: &AccountInfo) -> Result<u64, ProgramError> {
    // We can return Err non-deterministically if needed.
    Ok(cvlr_solana::token::spl_token_account_get_amount(info))
}
