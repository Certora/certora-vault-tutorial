//! Structural invariants, assumed by every component's rules.
//!
//! Proved by `invariant_rules.rs`. This module holds no rules; it also owns the
//! harness code every component shares (`state`, `tokens`).

pub mod state;
pub mod tokens;

use crate::state::Vault;

/// The vault never records more shares than assets.
///
/// Reads `Vault::shares` and `Vault::assets`. Their writers in `state.rs` are
/// `mint_shares`, `burn_shares`, `add_token` and `del_token`, reached from:
/// - `process_deposit` (`vault_deposit_assets`)
/// - `process_deposit_exact` (`vault_deposit_assets_exact`)
/// - `process_deposit_with_fee` (`vault_deposit_assets_with_fee`)
/// - `process_redeem_shares` (`vault_redeem_shares`)
/// - `process_update_reward` (`vault_update_reward`)
/// - `process_slash` (`vault_process_slash`)
///
/// `process_deposit_with_fee_exact` takes the vault mutably but writes neither
/// field; it has a step all the same. No instruction creates a vault, so the
/// base case is the program's own constructor, `Vault::new`.
pub fn shares_within_assets(vault: &Vault) -> bool {
    vault.num_shares() <= vault.num_assets()
}

/// The vault never records an uncollected fee.
///
/// Reads `Vault::fee_amount`. Its only writer is `clear_fee_amount`, which sets
/// it to zero and is reached from `vault_collect_fee`. The handler that calls
/// that, `process_collect_fee`, is not compiled into the program
/// (`processor/mod.rs` does not declare it); the operation has a step instead.
/// Every handler that takes the vault mutably has a step too.
pub fn no_stored_fee(vault: &Vault) -> bool {
    vault.fee_amount() == 0
}
