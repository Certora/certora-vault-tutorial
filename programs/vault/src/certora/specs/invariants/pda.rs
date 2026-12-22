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
//! What the stand-in keeps and drops: each call returns `Ok` of an arbitrary address, independent
//! of its arguments and of every other call. So the PDA check still accepts or refuses any
//! account (the key comparison after the derivation decides), which over-approximates the real
//! derivation (a fixed function of the vault key and the stored bump). A derivation that FAILS is
//! not modelled: in the program it makes the handler return `Err`, a reverted instruction, and
//! that path is pruned.
//!
//! History: the first version (barrier after round 1) also returned `Err(InvalidSeeds)`
//! nondeterministically. Round 2 showed that the false success survived it: the `ProgramError`
//! the program's `?` builds from the error is loaded from a 3-entry table the prover leaves
//! unconstrained, so it could still read as `Ok(())` (vault_maintenance round 2, jobs
//! cf161e28721a4fbf9366f5b2fe7fc4b1 and ad885ccedc814f54b0d029726f0cfd01; both judges agreed).
//! The failing branch was removed at the barrier after round 2.
//!
//! A rule's assertion holds for every derived address; a rule cannot rest on WHICH address is
//! derived, and a reachability witness through a handler that calls `check_vault` shows success
//! for some derived address, not for the real one.

use cvlr_solana::cvlr_nondet_pubkey;
use solana_program::pubkey::{Pubkey, PubkeyError};

use crate::state::Vault;

#[inline(never)]
fn arbitrary_derivation() -> Result<Pubkey, PubkeyError> {
    // Only the successful outcome is modelled. A failed derivation makes the handler return
    // `Err`, which the runtime reverts; that path is pruned here, exactly as the paths the
    // program's `require!` macros refuse are pruned in the verified build (they panic).
    Ok(cvlr_nondet_pubkey())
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
