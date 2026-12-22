//! The base cases and steps that prove `invariants`.

use cvlr::{nondet::havoc::alloc_mut_ref_havoced, prelude::*};

use super::invariants::{no_stored_fee, shares_within_assets, state::*};
use crate::{operations::vault_collect_fee, processor::*, state::Vault};

/// Base case: a new vault.
#[rule]
pub fn shares_within_assets_base() {
    let vault = Vault::new();
    clog!(vault.num_shares(), vault.num_assets());
    cvlr_assert!(shares_within_assets(&vault));
}

/// Base case: a new vault.
#[rule]
pub fn no_stored_fee_base() {
    let vault = Vault::new();
    clog!(vault.fee_amount());
    cvlr_assert!(no_stored_fee(&vault));
}

/// One step: the handler, from any vault that satisfies the invariant.
macro_rules! preserves {
    ($invariant:ident, $rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            let all = cvlr_solana::cvlr_deserialize_nondet_accounts();
            let accounts: &[solana_program::account_info::AccountInfo] = &all;
            assume_shapes(accounts, $at);
            cvlr_assume!(vault_satisfies(&accounts[VAULT], $invariant));
            let amount: u64 = nondet();
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            $handler(accounts, amount).unwrap();
            let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
            let fee_after = with_vault(&accounts[VAULT], |vault| vault.fee_amount());
            clog!(
                amount,
                shares,
                assets,
                shares_after,
                assets_after,
                fee_after
            );
            cvlr_assert!(vault_satisfies(&accounts[VAULT], $invariant));
        }
    };
}

preserves!(
    shares_within_assets,
    shares_within_assets_deposit,
    process_deposit,
    DEPOSIT
);
preserves!(
    shares_within_assets,
    shares_within_assets_deposit_exact,
    process_deposit_exact,
    DEPOSIT
);
preserves!(
    shares_within_assets,
    shares_within_assets_fee_deposit,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
preserves!(
    shares_within_assets,
    shares_within_assets_fee_deposit_exact,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
preserves!(
    shares_within_assets,
    shares_within_assets_redeem,
    process_redeem_shares,
    REDEEM
);
preserves!(
    shares_within_assets,
    shares_within_assets_slash,
    process_slash,
    SLASH
);
preserves!(
    shares_within_assets,
    shares_within_assets_update_reward,
    update_reward,
    UPDATE_REWARD
);
preserves!(
    no_stored_fee,
    no_stored_fee_deposit,
    process_deposit,
    DEPOSIT
);
preserves!(
    no_stored_fee,
    no_stored_fee_deposit_exact,
    process_deposit_exact,
    DEPOSIT
);
preserves!(
    no_stored_fee,
    no_stored_fee_fee_deposit,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
preserves!(
    no_stored_fee,
    no_stored_fee_fee_deposit_exact,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
preserves!(
    no_stored_fee,
    no_stored_fee_redeem,
    process_redeem_shares,
    REDEEM
);
preserves!(no_stored_fee, no_stored_fee_slash, process_slash, SLASH);
preserves!(
    no_stored_fee,
    no_stored_fee_update_reward,
    update_reward,
    UPDATE_REWARD
);

/// Step: the operation that clears the stored fee.
#[rule]
pub fn no_stored_fee_collect_fee() {
    let vault: &mut Vault = alloc_mut_ref_havoced();
    cvlr_assume!(no_stored_fee(vault));
    vault_collect_fee(vault).unwrap();
    clog!(vault.fee_amount());
    cvlr_assert!(no_stored_fee(vault));
}

/// Step: the same operation leaves the counts within bounds.
#[rule]
pub fn shares_within_assets_collect_fee() {
    let vault: &mut Vault = alloc_mut_ref_havoced();
    cvlr_assume!(shares_within_assets(vault));
    vault_collect_fee(vault).unwrap();
    clog!(vault.num_shares(), vault.num_assets());
    cvlr_assert!(shares_within_assets(vault));
}
