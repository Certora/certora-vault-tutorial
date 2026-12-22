//! Structural invariants, assumed by every component's rules.
//!
//! This module is compiled into every component's build. It holds the shared
//! predicates (added in Phase 5), the shared trait impls, and the shared
//! harness code in its submodules. It holds no rules.

/// Stand-ins for the token CPIs of `crate::processor::spl_token_utils`.
/// The program's `cvlr::mock_fn` attributes point here.
pub mod cpi;

/// Stand-ins for the program's two PDA derivations (`crate::state::create_vault_*_address`).
/// The program's `cvlr::mock_fn` attributes point here.
pub mod pda;

/// `Nondet` and `CvlrLog` impls for the program's own types, and shared harness helpers.
pub mod support;

use crate::state::Vault;

/// Shared invariant `vault_solvent`: the vault's recorded shares never exceed its recorded
/// assets.
///
/// Writers of `shares`: `Vault::mint_shares` (reached from `process_deposit`,
/// `process_deposit_exact`, `process_deposit_with_fee`) and `Vault::burn_shares`
/// (`process_redeem_shares`).
/// Writers of `assets`: `Vault::add_token` (`process_deposit`, `process_deposit_exact`,
/// `process_deposit_with_fee`, `process_update_reward`) and `Vault::del_token`
/// (`process_redeem_shares`, `process_slash`).
/// `process_deposit_with_fee_exact` borrows the vault mutably and writes neither field.
/// No instruction creates a `Vault`, so there is no base case: the initial state is written
/// outside the program.
///
/// Proved by the step rules of `invariant_rules.rs`.
pub fn vault_solvent(vault: &Vault) -> bool {
    vault.num_shares() <= vault.num_assets()
}
