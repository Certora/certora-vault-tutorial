//! The base cases and steps that prove `invariants`.
//!
//! `vault_solvent`: shares <= assets. The writers of both fields, followed up to
//! the handlers, are listed on the predicate in `invariants.rs`. Each handler
//! has one step rule here: assume the invariant on the vault the handler is
//! given, run the handler, assert the invariant on the same account.
//!
//! No instruction creates a `Vault`, so the base case is the program's own
//! constructor, `Vault::new`.
//!
//! The last two rules are not about the invariant. They justify the
//! arithmetic every rule in every component runs on: under the `certora`
//! feature the program computes `mul_div_floor` and `mul_div_ceil` with
//! `utils::math::math_certora`, and they check that it agrees with the shipped
//! `utils::math::math_native` on every input.

use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;

use crate::certora::specs::invariants::{
    vault_assets_in, vault_shares_in, vault_solvent, vault_solvent_in,
};
use crate::processor::{
    process_deposit, process_deposit_exact, process_deposit_with_fee,
    process_deposit_with_fee_exact, process_redeem_shares, process_slash, process_update_reward,
};
use crate::state::Vault;
use crate::utils::math::{math_certora, math_native};

/// Base case: the vault the program's constructor builds is solvent.
#[rule]
pub fn vault_solvent_base_new() {
    let vault = Vault::new();
    clog!(vault.num_shares(), vault.num_assets());
    cvlr_assert!(vault_solvent(&vault));
}

/// One step of `vault_solvent`: the handler's vault is `$accs[0]`, as in every
/// accounts list of the program.
macro_rules! preserves_vault_solvent {
    ($rule:ident, |$accs:ident| $op:block) => {
        #[rule]
        pub fn $rule() {
            let $accs = cvlr_deserialize_nondet_accounts();
            cvlr_assume!(vault_solvent_in(&$accs[0]));
            let shares_pre = vault_shares_in(&$accs[0]);
            let assets_pre = vault_assets_in(&$accs[0]);
            clog!(shares_pre, assets_pre);
            $op;
            let shares_post = vault_shares_in(&$accs[0]);
            let assets_post = vault_assets_in(&$accs[0]);
            clog!(shares_post, assets_post);
            cvlr_assert!(vault_solvent_in(&$accs[0]));
        }
    };
}

preserves_vault_solvent!(vault_solvent_step_process_deposit, |accs| {
    let amount: u64 = nondet();
    clog!(amount);
    process_deposit(&accs, amount).unwrap();
});

preserves_vault_solvent!(vault_solvent_step_process_deposit_exact, |accs| {
    let amount: u64 = nondet();
    clog!(amount);
    process_deposit_exact(&accs, amount).unwrap();
});

preserves_vault_solvent!(vault_solvent_step_process_deposit_with_fee, |accs| {
    let amount: u64 = nondet();
    clog!(amount);
    process_deposit_with_fee(&accs, amount).unwrap();
});

preserves_vault_solvent!(vault_solvent_step_process_deposit_with_fee_exact, |accs| {
    let amount: u64 = nondet();
    clog!(amount);
    process_deposit_with_fee_exact(&accs, amount).unwrap();
});

preserves_vault_solvent!(vault_solvent_step_process_redeem_shares, |accs| {
    let amount: u64 = nondet();
    clog!(amount);
    process_redeem_shares(&accs, amount).unwrap();
});

preserves_vault_solvent!(vault_solvent_step_process_update_reward, |accs| {
    process_update_reward(&accs).unwrap();
});

preserves_vault_solvent!(vault_solvent_step_process_slash, |accs| {
    let amount: u64 = nondet();
    clog!(amount);
    process_slash(&accs, amount).unwrap();
});

/// The verification build's `mul_div_floor` returns what the shipped one does:
/// the same error on the same inputs, and the same value otherwise.
#[rule]
pub fn math_standin_mul_div_floor_matches_native() {
    let a: u64 = nondet();
    let b: u64 = nondet();
    let c: u64 = nondet();
    clog!(a, b, c);

    let native = math_native::mul_div_floor(a, b, c);
    let standin = math_certora::mul_div_floor(a, b, c);
    cvlr_assert_eq!(native.is_err(), standin.is_err());
    if let (Ok(native), Ok(standin)) = (native, standin) {
        clog!(native, standin);
        cvlr_assert_eq!(native, standin);
    }
}

/// The verification build's `mul_div_ceil` returns what the shipped one does.
/// Both panic on a zero divisor, so those inputs end before the assertion.
#[rule]
pub fn math_standin_mul_div_ceil_matches_native() {
    let a: u64 = nondet();
    let b: u64 = nondet();
    let c: u64 = nondet();
    clog!(a, b, c);

    let native = math_native::mul_div_ceil(a, b, c);
    let standin = math_certora::mul_div_ceil(a, b, c);
    cvlr_assert_eq!(native.is_err(), standin.is_err());
    if let (Ok(native), Ok(standin)) = (native, standin) {
        clog!(native, standin);
        cvlr_assert_eq!(native, standin);
    }
}
