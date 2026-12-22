//! The base cases and steps that prove `invariants`.
//!
//! # `vault_solvent`
//!
//! The predicate is `crate::certora::specs::invariants::vault_solvent`: the vault's recorded
//! shares never exceed its recorded assets (`shares <= assets`, `Vault::is_solvent`). It is
//! proved here by induction over the program's instruction handlers.
//!
//! Writers, listed from the code (every function that assigns `Vault::shares` or
//! `Vault::assets`, followed up to the handlers that reach it):
//!
//! * `shares`: `Vault::mint_shares` (`vault_deposit_assets` <- `process_deposit`,
//!   `vault_deposit_assets_exact` <- `process_deposit_exact`, `vault_deposit_assets_with_fee`
//!   <- `process_deposit_with_fee`) and `Vault::burn_shares` (`vault_redeem_shares` <-
//!   `process_redeem_shares`).
//! * `assets`: `Vault::add_token` (the three deposits above, and `vault_update_reward` <-
//!   `process_update_reward`) and `Vault::del_token` (`vault_redeem_shares` <-
//!   `process_redeem_shares`, `vault_process_slash` <- `process_slash`).
//! * `process_deposit_with_fee_exact` borrows the vault mutably (`VaultInfo::get_mut`) and is
//!   stepped too, although `vault_deposit_assets_with_fee_exact` assigns neither field.
//!
//! `processor/collect_fee.rs` is not declared in `processor/mod.rs`, so `process_collect_fee`
//! is not part of the crate and has no step.
//!
//! **No base case.** No instruction of the program creates a `Vault` account, so there is no
//! program code to run for one: the initial state is written outside the program by the
//! vault's creator. The induction therefore proves "if the vault was created solvent, it stays
//! solvent", and nothing about the creation.
//!
//! **Each step** drives the program's own handler `crate::processor::process_*` on the 16
//! nondeterministic accounts of `cvlr_deserialize_nondet_accounts`, in the "success implies"
//! shape: assume the predicate on the vault account's bytes, call the handler and `.unwrap()`
//! it, assert the predicate on the same bytes afterwards. In the verified build the program's
//! `require*!` guards panic, and a path that panics or returns `Err` is pruned, as the runtime
//! reverts it.
//!
//! The only assumption a step makes is the invariant on the pre-state. The accounts are
//! otherwise unconstrained: keys, owners, flags, lamports, data and data lengths are arbitrary
//! (an account too short for what the handler reads makes the handler, and the rule's own
//! read of the vault, panic).

use core::cell::Ref;
use core::mem::size_of;

use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;
use solana_program::account_info::AccountInfo;

use crate::certora::specs::invariants::vault_solvent;
use crate::state::Vault;

/// The `Vault` an account holds, viewed in place exactly as the program's own
/// `VaultInfo::get` views it (`bytemuck` over the first `size_of::<Vault>()` bytes of the
/// account data), without `VaultInfo`'s validation. Nothing is copied or decoded, so what the
/// rule reads is the bytes the handler writes. The borrow must be dropped before the handler
/// runs, because the handler borrows the same data mutably.
#[inline(always)]
fn vault_of<'a>(vault_account: &'a AccountInfo) -> Ref<'a, Vault> {
    let data = vault_account.try_borrow_data().unwrap();
    Ref::map(data, |data| {
        bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()])
    })
}

/// One step of the `vault_solvent` induction: `$op` runs one handler on `$accounts`, whose
/// first account is the vault in every handler's account list.
macro_rules! preserves_vault_solvent {
    ($rule:ident, |$accounts:ident| $op:block) => {
        #[rule]
        pub fn $rule() {
            // On the heap: the prover does not fully support a stack array of this size.
            let account_array = Box::new(cvlr_deserialize_nondet_accounts());
            let $accounts: &[AccountInfo] = &account_array[..];

            let (pre_shares, pre_assets, pre_solvent) = {
                let vault = vault_of(&$accounts[0]);
                (vault.num_shares(), vault.num_assets(), vault_solvent(&vault))
            };
            cvlr_assume!(pre_solvent);
            clog!(pre_shares, pre_assets);

            $op;

            let (post_shares, post_assets, post_solvent) = {
                let vault = vault_of(&$accounts[0]);
                (vault.num_shares(), vault.num_assets(), vault_solvent(&vault))
            };
            clog!(post_shares, post_assets);
            cvlr_assert!(post_solvent);

            // Never dropped: dropping the array is a 16-iteration loop that the vacuity
            // check's path cannot finish within the loop bound.
            core::mem::forget(account_array);
        }
    };
}

// `Vault::mint_shares` + `Vault::add_token`, through `vault_deposit_assets`.
preserves_vault_solvent!(rule_vault_solvent_process_deposit, |accounts| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::processor::process_deposit(accounts, amount).unwrap();
});

// `Vault::mint_shares` + `Vault::add_token`, through `vault_deposit_assets_exact`.
preserves_vault_solvent!(rule_vault_solvent_process_deposit_exact, |accounts| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::processor::process_deposit_exact(accounts, amount).unwrap();
});

// `Vault::mint_shares` + `Vault::add_token`, through `vault_deposit_assets_with_fee`.
preserves_vault_solvent!(rule_vault_solvent_process_deposit_with_fee, |accounts| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::processor::process_deposit_with_fee(accounts, amount).unwrap();
});

// Takes the vault mutably; `vault_deposit_assets_with_fee_exact` assigns neither field.
preserves_vault_solvent!(rule_vault_solvent_process_deposit_with_fee_exact, |accounts| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::processor::process_deposit_with_fee_exact(accounts, amount).unwrap();
});

// `Vault::burn_shares` + `Vault::del_token`, through `vault_redeem_shares`.
preserves_vault_solvent!(rule_vault_solvent_process_redeem_shares, |accounts| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::processor::process_redeem_shares(accounts, amount).unwrap();
});

// `Vault::add_token`, through `vault_update_reward`. The handler takes no amount: it reads
// the balance of the vault's assets token account (the second account) through the token
// model, and that balance is what is logged.
preserves_vault_solvent!(rule_vault_solvent_process_update_reward, |accounts| {
    let vault_assets_account_amount: u64 =
        cvlr_solana::token::spl_token_account_get_amount(&accounts[1]);
    clog!(vault_assets_account_amount);
    crate::processor::process_update_reward(accounts).unwrap();
});

// `Vault::del_token`, through `vault_process_slash`.
preserves_vault_solvent!(rule_vault_solvent_process_slash, |accounts| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::processor::process_slash(accounts, amount).unwrap();
});
