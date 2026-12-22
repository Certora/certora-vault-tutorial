//! The rules for the `fee_deposits` component.
//!
//! Handlers: `crate::processor::process_deposit_with_fee` and
//! `crate::processor::process_deposit_with_fee_exact`; accounting function
//! `crate::operations::vault_collect_fee` (its handler, `process_collect_fee`, is not declared
//! in `processor/mod.rs` and is not part of the build).
//!
//! # Two layers, both over the program's own code
//!
//! 1. **Handler layer.** Every property is stated in its own words at each handler it names:
//!    the rule runs the handler on exactly the nine accounts it takes
//!    (`crate::certora_handler_accounts!`, each a `cvlr_solana::cvlr_new_account_info()`), and
//!    reads the token accounts, the shares mint and the vault account before and after.
//! 2. **Accounting layer** (`rule_*_accounting_*`). The arithmetic of each property, stated
//!    about the `VaultEffect` returned by the accounting function the handler calls,
//!    `crate::operations::vault_deposit_assets_with_fee` for `process_deposit_with_fee` and
//!    `crate::operations::vault_deposit_assets_with_fee_exact` for
//!    `process_deposit_with_fee_exact`, on an arbitrary `Vault`, with no accounts. These rules
//!    stand beside the handler rules, not in their place; two of them
//!    (`rule_*_accounting_exact_path_*`) are not properties of the batch but give the size of
//!    two defects.
//!
//! # What a token balance is here
//!
//! The program's CPI helpers (`processor/spl_token_utils.rs`) are empty stubs in the shipped
//! source. Under feature `certora`, `cvlr::mock_fn` replaces each with the stand-in of
//! `invariants/cpi.rs`, built on the cvlr-solana token models: they move amounts in the token
//! accounts' data and the mint's supply and perform none of the Token program's checks, except
//! that a transfer assumes its source holds the amount (also when source and destination have
//! equal keys). So every statement below about a token balance or a supply is "the program
//! asks the token model to move X from A to B".
//!
//! # How the handler rules measure
//!
//! Handler rules are "success implies" (`.unwrap()`; in the verified build the program's
//! `require*!` guards panic, and a path that panics or returns `Err` is pruned, as the runtime
//! reverts it). The fee-deposit account list is (`DepositWithFeeContext::load`): 0 vault,
//! 1 vault assets account, 2 vault fee account, 3 assets mint, 4 shares mint, 5 depositor's
//! assets account, 6 authority (signer), 7 depositor's shares account, 8 token program.
//!
//! * the depositor's cost: the decrease of the token amount of account 5;
//! * `assets_to_vault`: the increase of the token amount of account 1;
//! * `fee`: the increase of the token amount of account 2;
//! * `minted`: the increase of the supply of the shares mint, account 4;
//! * `shares_before`, `assets_before`, `fee_bps`: the vault's recorded fields, read from
//!   account 0 in place (`vault_of`).
//!
//! A difference is never computed by a subtraction that could panic or wrap: statements are
//! rearranged into sums over `NativeInt`, or the rule first asserts that the balance moved in
//! the direction the property's wording presupposes.
//!
//! # The account model, and the case split on the fee account's key
//!
//! The nine accounts are in disjoint memory and their keys may coincide. One account passed in
//! two positions therefore exists only as two balances under one key, where the chain has one
//! balance. A handler-level verdict is about the chain where the token accounts the rule reads
//! are pairwise distinct. Two coincidences the chain admits are not represented: the vault's
//! fee account being its own assets account (the vault creator's choice), and the fee account
//! being the depositor's assets account.
//!
//! The second one is reachable by a caller and is not refused by the program (it refuses only
//! the vault assets account as the depositor's account). There the fee leg is a transfer from
//! an account to itself, which moves nothing in the model and on chain. So every rule whose
//! assertion reads the fee account's gain as a lower bound, or the depositor's exact loss, is
//! written twice (`fee_account_case!`):
//!
//! * `distinct`: assumes the fee account's key differs from the depositor's assets account's
//!   key. This rule carries the property.
//! * `aliased` (rule name ends in `_aliased`): assumes the two keys equal, with the property's
//!   formula unchanged. It is expected to fail, and what it shows is the missing guard
//!   `vault_fee_account != user_assets_account`, used by the fee recipient on itself.
//!
//! # Rules whose statement fails
//!
//! A handler rule whose statement fails carries two more assumptions, which only remove
//! counterexamples (`counterexample_from_represented_state!`): the proved shared invariant
//! `vault_solvent` on the pre-state, so that the counterexample starts from a state the
//! invariant admits, and the fee account's key differing from the vault assets account's key,
//! so that the counterexample is not in the first coincidence above, where the model's two
//! balances are not what the chain has. An accounting rule whose statement fails assumes
//! `vault_solvent` for the same reason.
//!
//! No other account-shape, key, owner or signer assumption is made by any rule. What a rule
//! assumes is said in its comment: a hypothesis the property states (`fee_bps > 0`,
//! `fee_bps == 0`, a solvent or an empty vault, pairwise distinct accounts), the case split
//! above, the two assumptions of a rule whose statement fails, and the pinned values of the
//! reachability probes.

use cvlr::mathint::NativeInt;
use cvlr::prelude::*;
use cvlr_solana::token::{spl_mint_get_supply, spl_token_account_get_amount};
use solana_program::account_info::AccountInfo;

use crate::certora::specs::invariants::support::vault_of;
use crate::certora::specs::invariants::vault_solvent;
use crate::state::Vault;

// Positions in the fee-deposit account list (`DepositWithFeeContext::load`).
const VAULT: usize = 0;
const VAULT_ASSETS: usize = 1;
const FEE_ACCOUNT: usize = 2;
const SHARES_MINT: usize = 4;
const USER_ASSETS: usize = 5;

/// One in basis points, as `ONE_IN_BPS` in `utils/math.rs` (private there).
const BPS: u64 = 10_000;

/// `(shares, assets, fee_bps, vault_solvent)` as the vault account records them. The borrow of
/// the account data ends with the block, before any handler runs.
macro_rules! recorded {
    ($accounts:ident) => {{
        let vault = vault_of(&$accounts[VAULT]);
        (
            vault.num_shares(),
            vault.num_assets(),
            u64::from(vault.fee_bps),
            vault_solvent(&vault),
        )
    }};
}

/// An arbitrary `Vault` for an accounting-layer rule, its recorded shares, assets and fee
/// rate, and an arbitrary amount.
macro_rules! arbitrary_vault_and_amount {
    ($vault:ident, $shares_pre:ident, $assets_pre:ident, $fee_bps:ident, $amount:ident) => {
        let mut $vault: Vault = nondet();
        let $shares_pre = $vault.num_shares();
        let $assets_pre = $vault.num_assets();
        let $fee_bps = u64::from($vault.fee_bps);
        let $amount: u64 = nondet();
        clog!($shares_pre, $assets_pre, $fee_bps, $amount);
    };
}

/// The case split on the fee account's key (module comment), on the fee account (2) and the
/// depositor's assets account (5).
///
/// * `distinct` assumes their keys differ.
/// * `aliased` assumes their keys are equal, and that the depositor's assets account holds at
///   least `amount` before the call: the Token program checks the source's funds on every
///   transfer, a transfer of an account to itself included. The transfer stand-in of
///   `invariants/cpi.rs` makes that check on each of the two legs; it is written out here so
///   that the pre-state of an `aliased` counterexample reads as one the chain accepts.
macro_rules! fee_account_case {
    (distinct, $accounts:ident, $amount:ident) => {
        let fee_is_user = $accounts[FEE_ACCOUNT].key == $accounts[USER_ASSETS].key;
        clog!(fee_is_user);
        cvlr_assume!(!fee_is_user);
    };
    (aliased, $accounts:ident, $amount:ident) => {
        let fee_is_user = $accounts[FEE_ACCOUNT].key == $accounts[USER_ASSETS].key;
        let user_funds = spl_token_account_get_amount(&$accounts[USER_ASSETS]);
        clog!(fee_is_user, user_funds);
        cvlr_assume!(fee_is_user);
        cvlr_assume!(user_funds >= $amount);
    };
}

/// For a handler rule whose statement fails (module comment): assumes `vault_solvent` on the
/// pre-state (`$solvent`, as `recorded!` read it; the shared invariant proved by the seven
/// `rule_vault_solvent_process_*` step rules of `invariant_rules.rs`) and that the fee account
/// (2) and the vault assets account (1) have different keys. Both only remove counterexamples.
macro_rules! counterexample_from_represented_state {
    ($accounts:ident, $solvent:ident) => {
        let fee_is_vault = $accounts[FEE_ACCOUNT].key == $accounts[VAULT_ASSETS].key;
        clog!(fee_is_vault);
        cvlr_assume!($solvent);
        cvlr_assume!(!fee_is_vault);
    };
}

// ---------------------------------------------------------------------------------------------
// fee_deposit_conserves_assets
// ---------------------------------------------------------------------------------------------

// What leaves the depositor's assets account equals what the vault assets account gains plus
// what the fee account gains: the three directions, then
// `user_pre - user_post == (vault_post - vault_pre) + (fee_post - fee_pre)` as a sum.
//
// Assumes what the property's text states: the depositor's assets account, the vault assets
// account and the fee account are pairwise distinct (as keys). Of the three inequalities the
// program enforces one itself (it refuses the vault assets account as the depositor's
// account); the other two are assumptions about the call. No other assumption.
macro_rules! conserves_assets {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, _solvent) = recorded!(accounts);
            // The property's hypothesis: the three accounts are pairwise distinct.
            let user_is_vault = accounts[USER_ASSETS].key == accounts[VAULT_ASSETS].key;
            let fee_is_user = accounts[FEE_ACCOUNT].key == accounts[USER_ASSETS].key;
            let fee_is_vault = accounts[FEE_ACCOUNT].key == accounts[VAULT_ASSETS].key;
            cvlr_assume!(!user_is_vault);
            cvlr_assume!(!fee_is_user);
            cvlr_assume!(!fee_is_vault);

            let amount: u64 = nondet();
            let user_pre = spl_token_account_get_amount(&accounts[USER_ASSETS]);
            let vault_pre = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let fee_pre = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            clog!(shares_pre, assets_pre, fee_bps, amount);
            clog!(user_is_vault, fee_is_user, fee_is_vault);
            clog!(user_pre, vault_pre, fee_pre);

            crate::processor::$handler(accounts, amount).unwrap();

            let user_post = spl_token_account_get_amount(&accounts[USER_ASSETS]);
            let vault_post = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let fee_post = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            clog!(user_post, vault_post, fee_post);

            cvlr_assert!(user_post <= user_pre);
            cvlr_assert!(vault_post >= vault_pre);
            cvlr_assert!(fee_post >= fee_pre);
            cvlr_assert!(
                NativeInt::from(user_pre) + NativeInt::from(vault_pre) + NativeInt::from(fee_pre)
                    == NativeInt::from(user_post)
                        + NativeInt::from(vault_post)
                        + NativeInt::from(fee_post)
            );

            core::mem::forget(account_array);
        }
    };
}

conserves_assets!(
    rule_fee_deposit_conserves_assets_with_fee,
    process_deposit_with_fee
);
conserves_assets!(
    rule_fee_deposit_conserves_assets_with_fee_exact,
    process_deposit_with_fee_exact
);

// ---------------------------------------------------------------------------------------------
// fee_deposit_total_cost_bounded
// ---------------------------------------------------------------------------------------------

// The property's own words at the handler: a successful `process_deposit_with_fee` decreases
// the depositor's assets account by exactly `amount` (`user_pre - user_post == amount`, as a
// sum).
//
// `$case` is the case split on the fee account's key (module comment, `fee_account_case!`).
// `distinct` carries the property: its only assumption is that the fee account's key differs
// from the depositor's assets account's key (`$fails` is `false`). `aliased` is the other half,
// expected to fail: the fee leg is then a transfer of the depositor's account to itself, so the
// account falls by the net amount only. `aliased` also carries the two assumptions of a rule
// whose statement fails (`$fails` is `true`; `counterexample_from_represented_state!`).
macro_rules! cost_exactly_amount_with_fee {
    ($rule:ident, $case:ident, $fails:literal) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!(process_deposit_with_fee);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, solvent) = recorded!(accounts);
            if $fails {
                counterexample_from_represented_state!(accounts, solvent);
            }
            let amount: u64 = nondet();
            fee_account_case!($case, accounts, amount);
            let user_pre = spl_token_account_get_amount(&accounts[USER_ASSETS]);
            clog!(shares_pre, assets_pre, fee_bps, amount, user_pre);

            crate::processor::process_deposit_with_fee(accounts, amount).unwrap();

            let user_post = spl_token_account_get_amount(&accounts[USER_ASSETS]);
            clog!(user_post);
            cvlr_assert!(
                NativeInt::from(user_pre) == NativeInt::from(user_post) + NativeInt::from(amount)
            );

            core::mem::forget(account_array);
        }
    };
}

cost_exactly_amount_with_fee!(rule_fee_deposit_cost_exactly_amount_with_fee, distinct, false);
cost_exactly_amount_with_fee!(
    rule_fee_deposit_cost_exactly_amount_with_fee_aliased,
    aliased,
    true
);

// The property's own words at a handler: a successful call with argument `amount` decreases the
// depositor's assets account by no more than `amount` (`user_pre - user_post <= amount`, as a
// sum). No assumption (no case split: an upper bound on the depositor's loss holds whichever
// account the fee leg reaches).
macro_rules! cost_at_most_amount {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, _solvent) = recorded!(accounts);
            let amount: u64 = nondet();
            let user_pre = spl_token_account_get_amount(&accounts[USER_ASSETS]);
            clog!(shares_pre, assets_pre, fee_bps, amount, user_pre);

            crate::processor::$handler(accounts, amount).unwrap();

            let user_post = spl_token_account_get_amount(&accounts[USER_ASSETS]);
            clog!(user_post);
            cvlr_assert!(
                NativeInt::from(user_pre) <= NativeInt::from(user_post) + NativeInt::from(amount)
            );

            core::mem::forget(account_array);
        }
    };
}

cost_at_most_amount!(
    rule_fee_deposit_cost_at_most_amount_with_fee,
    process_deposit_with_fee
);
cost_at_most_amount!(
    rule_fee_deposit_cost_at_most_amount_with_fee_exact,
    process_deposit_with_fee_exact
);

// Accounting layer, `vault_deposit_assets_with_fee`: the assets sent to the vault and the fee
// together are exactly `amount`.
#[rule]
pub fn rule_fee_deposit_accounting_cost_exactly_amount_with_fee() {
    arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);

    let effect = crate::operations::vault_deposit_assets_with_fee(&mut vault, amount).unwrap();

    let assets_to_vault = effect.assets_to_vault;
    let assets_to_fee = effect.assets_to_fee;
    clog!(assets_to_vault, assets_to_fee);
    cvlr_assert!(
        NativeInt::from(assets_to_vault) + NativeInt::from(assets_to_fee)
            == NativeInt::from(amount)
    );
}

// Accounting layer, `vault_deposit_assets_with_fee_exact`: the assets sent to the vault and the
// fee together are no more than `amount`.
#[rule]
pub fn rule_fee_deposit_accounting_cost_at_most_amount_with_fee_exact() {
    arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);

    let effect =
        crate::operations::vault_deposit_assets_with_fee_exact(&mut vault, amount).unwrap();

    let assets_to_vault = effect.assets_to_vault;
    let assets_to_fee = effect.assets_to_fee;
    clog!(assets_to_vault, assets_to_fee);
    cvlr_assert!(
        NativeInt::from(assets_to_vault) + NativeInt::from(assets_to_fee)
            <= NativeInt::from(amount)
    );
}

// ---------------------------------------------------------------------------------------------
// fee_never_exceeds_configured_rate
// ---------------------------------------------------------------------------------------------

// The property's own words at a handler: the fee received by the fee account never exceeds the
// configured rate applied to the depositor's total payment,
// `fee * 10000 <= (assets_to_vault + fee) * fee_bps`, with `fee` the fee account's gain and
// `assets_to_vault` the vault assets account's gain. "Received" presupposes that neither
// balance went down, which is asserted, not assumed.
//
// No assumption (no case split: an upper bound on the fee holds whichever account the fee leg
// reaches, so no key is compared).
macro_rules! fee_never_exceeds_rate {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, _solvent) = recorded!(accounts);
            let amount: u64 = nondet();
            let vault_pre = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let fee_pre = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            clog!(shares_pre, assets_pre, fee_bps, amount);
            clog!(vault_pre, fee_pre);

            crate::processor::$handler(accounts, amount).unwrap();

            let vault_post = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let fee_post = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            clog!(vault_post, fee_post);

            cvlr_assert!(vault_post >= vault_pre);
            cvlr_assert!(fee_post >= fee_pre);
            let to_vault = NativeInt::from(vault_post) - NativeInt::from(vault_pre);
            let fee = NativeInt::from(fee_post) - NativeInt::from(fee_pre);
            cvlr_assert!(
                fee * NativeInt::from(BPS) <= (to_vault + fee) * NativeInt::from(fee_bps)
            );

            core::mem::forget(account_array);
        }
    };
}

fee_never_exceeds_rate!(
    rule_fee_never_exceeds_rate_with_fee,
    process_deposit_with_fee
);
fee_never_exceeds_rate!(
    rule_fee_never_exceeds_rate_with_fee_exact,
    process_deposit_with_fee_exact
);

// Accounting layer: the fee never exceeds the configured rate applied to the total payment,
// `fee * 10000 <= (assets_to_vault + fee) * fee_bps`.
macro_rules! accounting_fee_never_exceeds_rate {
    ($rule:ident, $accounting:path) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);

            let effect = $accounting(&mut vault, amount).unwrap();

            let assets_to_vault = effect.assets_to_vault;
            let assets_to_fee = effect.assets_to_fee;
            clog!(assets_to_vault, assets_to_fee);
            let fee = NativeInt::from(assets_to_fee);
            let to_vault = NativeInt::from(assets_to_vault);
            cvlr_assert!(
                fee * NativeInt::from(BPS) <= (to_vault + fee) * NativeInt::from(fee_bps)
            );
        }
    };
}

accounting_fee_never_exceeds_rate!(
    rule_fee_accounting_never_exceeds_rate_with_fee,
    crate::operations::vault_deposit_assets_with_fee
);
accounting_fee_never_exceeds_rate!(
    rule_fee_accounting_never_exceeds_rate_with_fee_exact,
    crate::operations::vault_deposit_assets_with_fee_exact
);

// ---------------------------------------------------------------------------------------------
// fee_not_below_configured_rate
// ---------------------------------------------------------------------------------------------

// The property's own words at a handler: the fee received by the fee account is the configured
// rate applied to the depositor's total payment, rounded down and never less,
// `(fee + 1) * 10000 > (assets_to_vault + fee) * fee_bps`.
// "Received" presupposes that neither balance went down, which is asserted, not assumed.
//
// `$case` is the case split on the fee account's key (module comment, `fee_account_case!`):
// `distinct` carries the property, `aliased` is the other half, where the fee account receives
// nothing because the fee leg is a transfer of the depositor's account to itself.
//
// `$fails` is `false` only for `process_deposit_with_fee` in the `distinct` case: its only
// assumption is the case. It is `true` for the three rules whose statement fails
// (`process_deposit_with_fee_exact` in the `distinct` case, where the statement fails already
// at the accounting function, and both `aliased` rules): they carry the two assumptions of a
// rule whose statement fails (`counterexample_from_represented_state!`).
macro_rules! fee_not_below_rate {
    ($rule:ident, $handler:ident, $case:ident, $fails:literal) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, solvent) = recorded!(accounts);
            if $fails {
                counterexample_from_represented_state!(accounts, solvent);
            }
            let amount: u64 = nondet();
            fee_account_case!($case, accounts, amount);
            let vault_pre = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let fee_pre = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            clog!(shares_pre, assets_pre, fee_bps, amount);
            clog!(vault_pre, fee_pre);
            if $fails {
                // Not read by the assertion: the depositor's side of the counterexample.
                let user_pre = spl_token_account_get_amount(&accounts[USER_ASSETS]);
                clog!(user_pre);
            }

            crate::processor::$handler(accounts, amount).unwrap();

            let vault_post = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let fee_post = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            clog!(vault_post, fee_post);
            if $fails {
                let user_post = spl_token_account_get_amount(&accounts[USER_ASSETS]);
                clog!(user_post);
            }

            cvlr_assert!(vault_post >= vault_pre);
            cvlr_assert!(fee_post >= fee_pre);
            let to_vault = NativeInt::from(vault_post) - NativeInt::from(vault_pre);
            let fee = NativeInt::from(fee_post) - NativeInt::from(fee_pre);
            cvlr_assert!(
                (fee + NativeInt::from(1u64)) * NativeInt::from(BPS)
                    > (to_vault + fee) * NativeInt::from(fee_bps)
            );

            core::mem::forget(account_array);
        }
    };
}

fee_not_below_rate!(
    rule_fee_not_below_rate_with_fee,
    process_deposit_with_fee,
    distinct,
    false
);
fee_not_below_rate!(
    rule_fee_not_below_rate_with_fee_exact,
    process_deposit_with_fee_exact,
    distinct,
    true
);
fee_not_below_rate!(
    rule_fee_not_below_rate_with_fee_aliased,
    process_deposit_with_fee,
    aliased,
    true
);
fee_not_below_rate!(
    rule_fee_not_below_rate_with_fee_exact_aliased,
    process_deposit_with_fee_exact,
    aliased,
    true
);

// Accounting layer: `(fee + 1) * 10000 > (assets_to_vault + fee) * fee_bps`.
//
// `$solvent_vault` is `false` for `vault_deposit_assets_with_fee`: the rule holds for every
// vault. It is `true` for `vault_deposit_assets_with_fee_exact`, where the statement fails: the
// rule then assumes `vault_solvent` on the pre-state (the shared invariant proved by the seven
// `rule_vault_solvent_process_*` step rules of `invariant_rules.rs`), so that its
// counterexample starts from a state the invariant admits.
macro_rules! accounting_fee_not_below_rate {
    ($rule:ident, $accounting:path, $solvent_vault:literal) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);
            if $solvent_vault {
                cvlr_assume!(vault_solvent(&vault));
            }

            let effect = $accounting(&mut vault, amount).unwrap();

            let assets_to_vault = effect.assets_to_vault;
            let assets_to_fee = effect.assets_to_fee;
            clog!(assets_to_vault, assets_to_fee);
            let fee = NativeInt::from(assets_to_fee);
            let to_vault = NativeInt::from(assets_to_vault);
            cvlr_assert!(
                (fee + NativeInt::from(1u64)) * NativeInt::from(BPS)
                    > (to_vault + fee) * NativeInt::from(fee_bps)
            );
        }
    };
}

accounting_fee_not_below_rate!(
    rule_fee_accounting_not_below_rate_with_fee,
    crate::operations::vault_deposit_assets_with_fee,
    false
);
accounting_fee_not_below_rate!(
    rule_fee_accounting_not_below_rate_with_fee_exact,
    crate::operations::vault_deposit_assets_with_fee_exact,
    true
);

// Accounting layer, a characterization of a defect, not a property of the batch: what
// `vault_deposit_assets_with_fee_exact` charges is exactly the configured rate applied to the
// assets that enter the vault (the net amount), rounded down:
// `fee * 10000 <= assets_to_vault * fee_bps < (fee + 1) * 10000`.
// It gives the size of the failure of `rule_fee_accounting_not_below_rate_with_fee_exact`: the
// exact path's base for the rate is the net amount, where the property's is the total payment.
// Assumes `vault_solvent` on the pre-state (the shared invariant proved by the seven
// `rule_vault_solvent_process_*` step rules of `invariant_rules.rs`), as the rule it
// accompanies does.
#[rule]
pub fn rule_fee_accounting_exact_path_fee_is_floor_of_rate_on_net() {
    arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);
    cvlr_assume!(vault_solvent(&vault));

    let effect =
        crate::operations::vault_deposit_assets_with_fee_exact(&mut vault, amount).unwrap();

    let assets_to_vault = effect.assets_to_vault;
    let assets_to_fee = effect.assets_to_fee;
    clog!(assets_to_vault, assets_to_fee);
    let fee = NativeInt::from(assets_to_fee);
    let rate_on_net = NativeInt::from(assets_to_vault) * NativeInt::from(fee_bps);
    cvlr_assert!(fee * NativeInt::from(BPS) <= rate_on_net);
    cvlr_assert!(rate_on_net < (fee + NativeInt::from(1u64)) * NativeInt::from(BPS));
}

// ---------------------------------------------------------------------------------------------
// fee_charged_whenever_rate_is_set
// ---------------------------------------------------------------------------------------------

// The property's own words at a handler: with `fee_bps > 0` (the property's hypothesis), a
// successful fee deposit that mints shares (the shares mint's supply went up) transfers a fee
// greater than zero to the fee account (its token amount went up).
//
// `$case` is the case split on the fee account's key (module comment, `fee_account_case!`):
// `distinct` carries the property, `aliased` is the other half.
//
// The statement fails already at both accounting functions (below). All four rules carry the
// two assumptions of a rule whose statement fails (`counterexample_from_represented_state!`).
macro_rules! fee_charged_when_rate_set {
    ($rule:ident, $handler:ident, $case:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, solvent) = recorded!(accounts);
            // The property's hypothesis: a fee rate is set.
            cvlr_assume!(fee_bps > 0);
            counterexample_from_represented_state!(accounts, solvent);
            let amount: u64 = nondet();
            fee_account_case!($case, accounts, amount);
            let supply_pre = spl_mint_get_supply(&accounts[SHARES_MINT]);
            let fee_pre = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            // Not read by the assertion: the rest of the counterexample.
            let vault_pre = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let user_pre = spl_token_account_get_amount(&accounts[USER_ASSETS]);
            clog!(shares_pre, assets_pre, fee_bps, amount);
            clog!(supply_pre, fee_pre, vault_pre, user_pre);

            crate::processor::$handler(accounts, amount).unwrap();

            let supply_post = spl_mint_get_supply(&accounts[SHARES_MINT]);
            let fee_post = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            let vault_post = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let user_post = spl_token_account_get_amount(&accounts[USER_ASSETS]);
            clog!(supply_post, fee_post, vault_post, user_post);

            if supply_post > supply_pre {
                cvlr_assert!(fee_post > fee_pre);
            }

            core::mem::forget(account_array);
        }
    };
}

fee_charged_when_rate_set!(
    rule_fee_charged_when_rate_set_with_fee,
    process_deposit_with_fee,
    distinct
);
fee_charged_when_rate_set!(
    rule_fee_charged_when_rate_set_with_fee_exact,
    process_deposit_with_fee_exact,
    distinct
);
fee_charged_when_rate_set!(
    rule_fee_charged_when_rate_set_with_fee_aliased,
    process_deposit_with_fee,
    aliased
);
fee_charged_when_rate_set!(
    rule_fee_charged_when_rate_set_with_fee_exact_aliased,
    process_deposit_with_fee_exact,
    aliased
);

// Accounting layer: with `fee_bps > 0` (the property's hypothesis), a successful fee deposit
// that mints shares (`shares_to_user > 0`) charges a fee greater than zero.
//
// The statement fails for both functions. The rules assume `vault_solvent` on the pre-state
// (the shared invariant proved by the seven `rule_vault_solvent_process_*` step rules of
// `invariant_rules.rs`), so that their counterexamples start from a state the invariant admits.
macro_rules! accounting_fee_charged_when_rate_set {
    ($rule:ident, $accounting:path) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);
            // The property's hypothesis: a fee rate is set.
            cvlr_assume!(fee_bps > 0);
            cvlr_assume!(vault_solvent(&vault));

            let effect = $accounting(&mut vault, amount).unwrap();

            let shares_to_user = effect.shares_to_user;
            let assets_to_vault = effect.assets_to_vault;
            let assets_to_fee = effect.assets_to_fee;
            clog!(shares_to_user, assets_to_vault, assets_to_fee);
            if shares_to_user > 0 {
                cvlr_assert!(assets_to_fee > 0);
            }
        }
    };
}

accounting_fee_charged_when_rate_set!(
    rule_fee_accounting_charged_when_rate_set_with_fee,
    crate::operations::vault_deposit_assets_with_fee
);
accounting_fee_charged_when_rate_set!(
    rule_fee_accounting_charged_when_rate_set_with_fee_exact,
    crate::operations::vault_deposit_assets_with_fee_exact
);

// ---------------------------------------------------------------------------------------------
// fee_deposit_mints_for_net_assets_only
// ---------------------------------------------------------------------------------------------

// The property's own words at a handler: into a solvent vault, the shares minted (the increase
// of the shares mint's supply) never exceed the proportional part of the outstanding shares
// bought by the assets that entered the vault (the increase of the vault assets account),
// `minted * assets_before <= assets_to_vault * shares_before`. "Minted" and "entered"
// presuppose that neither went down, which is asserted.
//
// Assumes `vault_solvent` on the pre-state (the property says "into a solvent vault"); it is
// the shared invariant proved by the seven `rule_vault_solvent_process_*` step rules of
// `invariant_rules.rs`.
//
// `$fails` is `false` for `process_deposit_with_fee`: no further assumption. It is `true` for
// `process_deposit_with_fee_exact`, where the statement fails already at the accounting
// function (below): the rule then also assumes that the fee account's key differs from the
// vault assets account's key (`counterexample_from_represented_state!`), so that what its
// counterexample shows entering the vault assets account is not the model's reading of a
// vault whose fee account is its assets account.
macro_rules! mints_proportionally {
    ($rule:ident, $handler:ident, $fails:literal) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, solvent) = recorded!(accounts);
            cvlr_assume!(solvent);
            if $fails {
                counterexample_from_represented_state!(accounts, solvent);
            }
            let amount: u64 = nondet();
            let supply_pre = spl_mint_get_supply(&accounts[SHARES_MINT]);
            let vault_pre = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            clog!(shares_pre, assets_pre, fee_bps, amount);
            clog!(supply_pre, vault_pre);

            crate::processor::$handler(accounts, amount).unwrap();

            let supply_post = spl_mint_get_supply(&accounts[SHARES_MINT]);
            let vault_post = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            clog!(supply_post, vault_post);

            cvlr_assert!(supply_post >= supply_pre);
            cvlr_assert!(vault_post >= vault_pre);
            let minted = NativeInt::from(supply_post) - NativeInt::from(supply_pre);
            let to_vault = NativeInt::from(vault_post) - NativeInt::from(vault_pre);
            cvlr_assert!(
                minted * NativeInt::from(assets_pre) <= to_vault * NativeInt::from(shares_pre)
            );

            core::mem::forget(account_array);
        }
    };
}

mints_proportionally!(
    rule_fee_deposit_mints_proportionally_with_fee,
    process_deposit_with_fee,
    false
);
mints_proportionally!(
    rule_fee_deposit_mints_proportionally_with_fee_exact,
    process_deposit_with_fee_exact,
    true
);

// The property's own words at a handler, second clause: on an empty vault (zero recorded
// shares, zero recorded assets; the property's own case, and a solvent state) the shares minted
// (the increase of the shares mint's supply) equal the assets that entered the vault (the
// increase of the vault assets account): the two directions, then
// `supply_post - supply_pre == vault_post - vault_pre` as a sum.
macro_rules! mints_one_to_one_on_empty_vault {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, _solvent) = recorded!(accounts);
            // The property's case: the empty vault.
            cvlr_assume!(shares_pre == 0);
            cvlr_assume!(assets_pre == 0);
            let amount: u64 = nondet();
            let supply_pre = spl_mint_get_supply(&accounts[SHARES_MINT]);
            let vault_pre = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            clog!(shares_pre, assets_pre, fee_bps, amount);
            clog!(supply_pre, vault_pre);

            crate::processor::$handler(accounts, amount).unwrap();

            let supply_post = spl_mint_get_supply(&accounts[SHARES_MINT]);
            let vault_post = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            clog!(supply_post, vault_post);

            cvlr_assert!(supply_post >= supply_pre);
            cvlr_assert!(vault_post >= vault_pre);
            cvlr_assert!(
                NativeInt::from(supply_post) + NativeInt::from(vault_pre)
                    == NativeInt::from(vault_post) + NativeInt::from(supply_pre)
            );

            core::mem::forget(account_array);
        }
    };
}

mints_one_to_one_on_empty_vault!(
    rule_fee_deposit_mints_one_to_one_on_empty_vault_with_fee,
    process_deposit_with_fee
);
mints_one_to_one_on_empty_vault!(
    rule_fee_deposit_mints_one_to_one_on_empty_vault_with_fee_exact,
    process_deposit_with_fee_exact
);

// Accounting layer: into a solvent vault, the shares minted never exceed the proportional part
// of the outstanding shares bought by the assets that entered the vault,
// `minted * assets_before <= assets_to_vault * shares_before`.
//
// Assumes `vault_solvent` on the pre-state (the property says "into a solvent vault"); it is
// the shared invariant proved by the seven `rule_vault_solvent_process_*` step rules of
// `invariant_rules.rs`.
macro_rules! accounting_mints_proportionally {
    ($rule:ident, $accounting:path) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);
            cvlr_assume!(vault_solvent(&vault));

            let effect = $accounting(&mut vault, amount).unwrap();

            let shares_to_user = effect.shares_to_user;
            let assets_to_vault = effect.assets_to_vault;
            clog!(shares_to_user, assets_to_vault);
            cvlr_assert!(
                NativeInt::from(shares_to_user) * NativeInt::from(assets_pre)
                    <= NativeInt::from(assets_to_vault) * NativeInt::from(shares_pre)
            );
        }
    };
}

accounting_mints_proportionally!(
    rule_fee_deposit_accounting_mints_proportionally_with_fee,
    crate::operations::vault_deposit_assets_with_fee
);
accounting_mints_proportionally!(
    rule_fee_deposit_accounting_mints_proportionally_with_fee_exact,
    crate::operations::vault_deposit_assets_with_fee_exact
);

// Accounting layer, a characterization of a defect, not a property of the batch: into a solvent
// vault, what `vault_deposit_assets_with_fee_exact` mints exceeds the proportional part by less
// than one asset atom's worth,
// `minted * assets_before <= (assets_to_vault + 1) * shares_before`.
// It gives the size of the failure of
// `rule_fee_deposit_accounting_mints_proportionally_with_fee_exact`; the one-atom bound is the
// README's ("limits rounding to 1 atom").
//
// Assumes `vault_solvent` on the pre-state, as the rule it accompanies does (the shared
// invariant proved by the seven `rule_vault_solvent_process_*` step rules of
// `invariant_rules.rs`).
#[rule]
pub fn rule_fee_deposit_accounting_exact_path_mint_excess_below_one_atom() {
    arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);
    cvlr_assume!(vault_solvent(&vault));

    let effect =
        crate::operations::vault_deposit_assets_with_fee_exact(&mut vault, amount).unwrap();

    let shares_to_user = effect.shares_to_user;
    let assets_to_vault = effect.assets_to_vault;
    clog!(shares_to_user, assets_to_vault);
    cvlr_assert!(
        NativeInt::from(shares_to_user) * NativeInt::from(assets_pre)
            <= (NativeInt::from(assets_to_vault) + NativeInt::from(1u64))
                * NativeInt::from(shares_pre)
    );
}

// Accounting layer: on an empty vault (zero recorded shares, zero recorded assets; the
// property's own case, and a solvent state) the shares minted equal the assets that entered
// the vault.
macro_rules! accounting_mints_one_to_one_on_empty_vault {
    ($rule:ident, $accounting:path) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);
            // The property's case: the empty vault.
            cvlr_assume!(shares_pre == 0);
            cvlr_assume!(assets_pre == 0);

            let effect = $accounting(&mut vault, amount).unwrap();

            let shares_to_user = effect.shares_to_user;
            let assets_to_vault = effect.assets_to_vault;
            clog!(shares_to_user, assets_to_vault);
            cvlr_assert!(shares_to_user == assets_to_vault);
        }
    };
}

accounting_mints_one_to_one_on_empty_vault!(
    rule_fee_deposit_accounting_mints_one_to_one_on_empty_vault_with_fee,
    crate::operations::vault_deposit_assets_with_fee
);
accounting_mints_one_to_one_on_empty_vault!(
    rule_fee_deposit_accounting_mints_one_to_one_on_empty_vault_with_fee_exact,
    crate::operations::vault_deposit_assets_with_fee_exact
);

// ---------------------------------------------------------------------------------------------
// zero_fee_rate_matches_plain_deposit
// ---------------------------------------------------------------------------------------------

// The property's own words at a handler: with `fee_bps == 0` (the property's hypothesis) a
// successful fee deposit transfers no fee: the fee account's token amount is unchanged.
macro_rules! zero_fee_rate_transfers_no_fee {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, _solvent) = recorded!(accounts);
            // The property's hypothesis: no fee rate is set.
            cvlr_assume!(fee_bps == 0);
            let amount: u64 = nondet();
            let fee_pre = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            clog!(shares_pre, assets_pre, fee_bps, amount, fee_pre);

            crate::processor::$handler(accounts, amount).unwrap();

            let fee_post = spl_token_account_get_amount(&accounts[FEE_ACCOUNT]);
            clog!(fee_post);
            cvlr_assert!(fee_post == fee_pre);

            core::mem::forget(account_array);
        }
    };
}

zero_fee_rate_transfers_no_fee!(
    rule_zero_fee_rate_transfers_no_fee_with_fee,
    process_deposit_with_fee
);
zero_fee_rate_transfers_no_fee!(
    rule_zero_fee_rate_transfers_no_fee_with_fee_exact,
    process_deposit_with_fee_exact
);

// A fee-deposit handler, with `fee_bps == 0`, against the plain deposit: it changes the vault's
// recorded shares and assets exactly as the plain deposit does for the same vault and amount.
//
// The fee side is the program's handler `$handler`, on the accounts. The plain side is the
// program's accounting function `$plain_op` (`crate::operations::vault_deposit_assets` for
// `process_deposit`, `crate::operations::vault_deposit_assets_exact` for
// `process_deposit_exact`: the only code of the plain handler that writes the vault), run on a
// second, arbitrary `Vault` assumed to record the same shares and assets as the vault account
// (the only fields it reads). Both calls are `.unwrap()`ed: the rule compares the recorded
// results where both succeed.
//
// `$solvent_vault` is `false` for `process_deposit_with_fee`: no further assumption. It is
// `true` for `process_deposit_with_fee_exact`, where the statement fails already between the
// two accounting functions (below): the rule then assumes `vault_solvent` on the pre-state (the
// shared invariant proved by the seven `rule_vault_solvent_process_*` step rules of
// `invariant_rules.rs`), so that its counterexample starts from a state the invariant admits.
macro_rules! zero_fee_rate_matches_plain_deposit {
    ($rule:ident, $handler:ident, $plain_op:path, $solvent_vault:literal) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_pre, assets_pre, fee_bps, solvent) = recorded!(accounts);
            // The property's hypothesis: no fee rate is set.
            cvlr_assume!(fee_bps == 0);
            if $solvent_vault {
                cvlr_assume!(solvent);
            }
            let amount: u64 = nondet();
            clog!(shares_pre, assets_pre, fee_bps, amount);

            // "The same vault": a vault recording the same shares and assets.
            let mut plain_vault: Vault = nondet();
            cvlr_assume!(plain_vault.num_shares() == shares_pre);
            cvlr_assume!(plain_vault.num_assets() == assets_pre);
            $plain_op(&mut plain_vault, amount).unwrap();
            let plain_shares = plain_vault.num_shares();
            let plain_assets = plain_vault.num_assets();
            clog!(plain_shares, plain_assets);

            crate::processor::$handler(accounts, amount).unwrap();

            let (shares_post, assets_post, _fee_bps, _solvent) = recorded!(accounts);
            clog!(shares_post, assets_post);
            cvlr_assert!(shares_post == plain_shares);
            cvlr_assert!(assets_post == plain_assets);

            core::mem::forget(account_array);
        }
    };
}

zero_fee_rate_matches_plain_deposit!(
    rule_zero_fee_rate_matches_plain_deposit_with_fee,
    process_deposit_with_fee,
    crate::operations::vault_deposit_assets,
    false
);
zero_fee_rate_matches_plain_deposit!(
    rule_zero_fee_rate_matches_plain_deposit_with_fee_exact,
    process_deposit_with_fee_exact,
    crate::operations::vault_deposit_assets_exact,
    true
);

// Accounting layer: with `fee_bps == 0` (the property's hypothesis) the fee deposit charges no
// fee.
macro_rules! accounting_zero_fee_rate_charges_no_fee {
    ($rule:ident, $accounting:path) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault_and_amount!(vault, shares_pre, assets_pre, fee_bps, amount);
            // The property's hypothesis: no fee rate is set.
            cvlr_assume!(fee_bps == 0);

            let effect = $accounting(&mut vault, amount).unwrap();

            let assets_to_fee = effect.assets_to_fee;
            clog!(assets_to_fee);
            cvlr_assert!(assets_to_fee == 0);
        }
    };
}

accounting_zero_fee_rate_charges_no_fee!(
    rule_zero_fee_rate_accounting_charges_no_fee_with_fee,
    crate::operations::vault_deposit_assets_with_fee
);
accounting_zero_fee_rate_charges_no_fee!(
    rule_zero_fee_rate_accounting_charges_no_fee_with_fee_exact,
    crate::operations::vault_deposit_assets_with_fee_exact
);

// Accounting layer: with `fee_bps == 0`, the fee deposit's accounting function `$fee_op`
// changes the vault's recorded shares and assets exactly as the plain deposit's accounting
// function `$plain_op` does for the same vault and amount. "The same vault" is two arbitrary
// vaults assumed to record the same shares and assets (the only fields `$plain_op` reads; the
// fee side also reads `fee_bps`, assumed zero). Both calls are `.unwrap()`ed: the rule compares
// the recorded results where both succeed.
macro_rules! accounting_zero_fee_rate_matches_plain_deposit {
    ($rule:ident, $fee_op:path, $plain_op:path) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault_and_amount!(fee_vault, shares_pre, assets_pre, fee_bps, amount);
            // The property's hypothesis: no fee rate is set.
            cvlr_assume!(fee_bps == 0);

            let mut plain_vault: Vault = nondet();
            cvlr_assume!(plain_vault.num_shares() == shares_pre);
            cvlr_assume!(plain_vault.num_assets() == assets_pre);

            $plain_op(&mut plain_vault, amount).unwrap();
            $fee_op(&mut fee_vault, amount).unwrap();

            let plain_shares = plain_vault.num_shares();
            let plain_assets = plain_vault.num_assets();
            let fee_path_shares = fee_vault.num_shares();
            let fee_path_assets = fee_vault.num_assets();
            clog!(plain_shares, plain_assets, fee_path_shares, fee_path_assets);
            cvlr_assert!(fee_path_shares == plain_shares);
            cvlr_assert!(fee_path_assets == plain_assets);
        }
    };
}

accounting_zero_fee_rate_matches_plain_deposit!(
    rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee,
    crate::operations::vault_deposit_assets_with_fee,
    crate::operations::vault_deposit_assets
);
accounting_zero_fee_rate_matches_plain_deposit!(
    rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact,
    crate::operations::vault_deposit_assets_with_fee_exact,
    crate::operations::vault_deposit_assets_exact
);

// ---------------------------------------------------------------------------------------------
// fee_deposit_can_succeed
// ---------------------------------------------------------------------------------------------

// One pre-state of the kind the property names, pinned so that the probe is a concrete
// witness: a solvent vault with outstanding shares (1_000_000 shares, 2_000_000 assets), a fee
// rate strictly between 0 and 10000 bps (100), a positive amount (10_000). Binds `$amount` and
// `$supply_pre` (the shares mint's supply). Used unchanged by the two probes and their control.
macro_rules! can_succeed_pre_state {
    ($accounts:ident, $amount:ident, $supply_pre:ident) => {
        let (shares_pre, assets_pre, fee_bps, solvent) = recorded!($accounts);
        cvlr_assume!(shares_pre == 1_000_000);
        cvlr_assume!(assets_pre == 2_000_000);
        cvlr_assume!(fee_bps == 100);
        let $amount: u64 = 10_000;
        let $supply_pre = spl_mint_get_supply(&$accounts[SHARES_MINT]);
        clog!(shares_pre, assets_pre, fee_bps, solvent, $amount, $supply_pre);
        // What the property asks of the pre-state; true of the pinned values.
        cvlr_assume!(solvent);
        cvlr_assume!(shares_pre > 0);
        cvlr_assume!(fee_bps > 0);
        cvlr_assume!(fee_bps < BPS);
        cvlr_assume!($amount > 0);
    };
}

// Reachability probe: from that pre-state the handler can return `Ok` having minted at least
// one share (the shares mint's supply went up). The call is not unwrapped.
macro_rules! can_succeed {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            can_succeed_pre_state!(accounts, amount, supply_pre);

            let result = crate::processor::$handler(accounts, amount);
            let ok = result.is_ok();
            let supply_post = spl_mint_get_supply(&accounts[SHARES_MINT]);
            clog!(ok, supply_post);
            cvlr_satisfy!(ok && supply_post > supply_pre);

            core::mem::forget(account_array);
        }
    };
}

can_succeed!(
    rule_fee_deposit_can_succeed_with_fee,
    process_deposit_with_fee
);
can_succeed!(
    rule_fee_deposit_can_succeed_with_fee_exact,
    process_deposit_with_fee_exact
);

// The control of the two probes: the same pre-state, `cvlr_satisfy!(true)` in place of the
// call. Reached means the pre-state's assumptions admit a state.
#[rule]
pub fn rule_fee_deposit_can_succeed_control() {
    let account_array = crate::certora_handler_accounts!(process_deposit_with_fee);
    let accounts: &[AccountInfo] = &account_array[..];

    can_succeed_pre_state!(accounts, amount, supply_pre);
    clog!(amount, supply_pre);
    cvlr_satisfy!(true);

    core::mem::forget(account_array);
}

// ---------------------------------------------------------------------------------------------
// collected_fee_paid_once
// ---------------------------------------------------------------------------------------------

// Fee collection pays out exactly the accrued `fee_amount`, clears it, and leaves the vault's
// shares and assets unchanged. Drives the accounting function
// `crate::operations::vault_collect_fee` on an arbitrary `Vault`: its handler
// `process_collect_fee` is not part of the build.
#[rule]
pub fn rule_collected_fee_paid_in_full_and_cleared() {
    let mut vault: Vault = nondet();
    let shares_pre = vault.num_shares();
    let assets_pre = vault.num_assets();
    let fee_amount_pre = vault.fee_amount();
    clog!(shares_pre, assets_pre, fee_amount_pre);

    let effect = crate::operations::vault_collect_fee(&mut vault).unwrap();

    let paid = effect.assets_to_user;
    let shares_post = vault.num_shares();
    let assets_post = vault.num_assets();
    let fee_amount_post = vault.fee_amount();
    clog!(paid, shares_post, assets_post, fee_amount_post);
    cvlr_assert!(paid == fee_amount_pre);
    cvlr_assert!(fee_amount_post == 0);
    cvlr_assert!(shares_post == shares_pre);
    cvlr_assert!(assets_post == assets_pre);
}

// An immediately repeated collection pays zero (and again changes neither shares nor assets).
#[rule]
pub fn rule_collected_fee_repeat_pays_zero() {
    let mut vault: Vault = nondet();
    let fee_amount_pre = vault.fee_amount();
    clog!(fee_amount_pre);

    let first = crate::operations::vault_collect_fee(&mut vault).unwrap();
    let first_paid = first.assets_to_user;
    let shares_mid = vault.num_shares();
    let assets_mid = vault.num_assets();
    clog!(first_paid, shares_mid, assets_mid);

    let second = crate::operations::vault_collect_fee(&mut vault).unwrap();

    let second_paid = second.assets_to_user;
    let shares_post = vault.num_shares();
    let assets_post = vault.num_assets();
    clog!(second_paid, shares_post, assets_post);
    cvlr_assert!(second_paid == 0);
    cvlr_assert!(shares_post == shares_mid);
    cvlr_assert!(assets_post == assets_mid);
}
