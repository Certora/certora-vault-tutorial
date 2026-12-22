//! Stand-ins for the program's two PDA derivations, `crate::state::create_vault_assets_account_address`
//! and `crate::state::create_vault_shares_mint_address`. The program's `cvlr::mock_fn` attributes
//! point here (feature `certora` only).
//!
//! Why: the real functions call `Pubkey::create_program_address`, a hash the prover does not
//! interpret. The starting configuration summarizes it to a `Result<Pubkey, PubkeyError>` whose
//! discriminant and error bytes are arbitrary, and the program's `?` then turned an out-of-range
//! error byte into a `ProgramError` that read as `Ok(())`: a handler could "succeed" from its
//! account validation having done nothing (vault_maintenance round 1, job
//! 1ab647a8a1604d3c94d850842570aad2).
//!
//! What the stand-in keeps and drops: each call returns a WELL-FORMED arbitrary result, either
//! `Ok` of an arbitrary address or `Err(PubkeyError::InvalidSeeds)`, independent of its arguments
//! and of every other call. So the PDA check still accepts or refuses any account, which
//! over-approximates the real derivation (a fixed function of the vault key and the stored bump).
//! A rule's assertion holds for every outcome of the derivation; a rule cannot rest on WHICH
//! address is derived, and a reachability witness through a handler that calls `check_vault`
//! shows success for some derived address, not for the real one.

use cvlr::nondet::nondet;
use cvlr_solana::cvlr_nondet_pubkey;
use solana_program::pubkey::{Pubkey, PubkeyError};

use crate::state::Vault;

#[inline(never)]
fn arbitrary_derivation() -> Result<Pubkey, PubkeyError> {
    if nondet::<bool>() {
        Ok(cvlr_nondet_pubkey())
    } else {
        Err(PubkeyError::InvalidSeeds)
    }
}

pub fn create_vault_assets_account_address(
    _vault_pk: &Pubkey,
    _vault: &Vault,
) -> Result<Pubkey, PubkeyError> {
    arbitrary_derivation()
}

pub fn create_vault_shares_mint_address(
    _vault_pk: &Pubkey,
    _vault: &Vault,
) -> Result<Pubkey, PubkeyError> {
    arbitrary_derivation()
}
