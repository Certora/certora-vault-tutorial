//! The rules for the `redemption` component (round 2).
//!
//! Handler: `crate::processor::process_redeem_shares`. Its account list (from
//! `RedeemSharesContext::load`) is: 0 vault, 1 vault assets token account, 2 assets mint,
//! 3 shares mint, 4 user shares token account, 5 authority (signer), 6 user assets token
//! account, 7 token program.
//!
//! Shape of the handler-level rules: exactly the eight accounts the handler takes, built by
//! the shared `crate::certora_handler_accounts!(process_redeem_shares)` (one
//! `cvlr_solana::cvlr_new_account_info()` per position: arbitrary key, owner, flags, lamports,
//! data and data length), the pre-state read in place (the vault through the shared
//! `vault_of`, token balances through the cvlr-solana accessors), the program's own handler
//! called and `.unwrap()`ed, the post-state read the same way. The handler reads its first
//! eight accounts through `next_account_info` and nothing after them, so what the exact-length
//! array leaves out is calls that pass extra, unread accounts. In the verified build the
//! program's `require*!` guards panic, and a path that panics or returns `Err` is pruned, as
//! the runtime reverts it: every assertion is "success implies".
//!
//! Token movements are those of the shared CPI stand-ins (`invariants/cpi.rs`), built on the
//! cvlr-solana token models. In the repository's source the token CPI functions
//! (`processor/spl_token_utils.rs`) are empty stubs: the shipped program moves no token. A
//! statement about a token balance is therefore about the amounts and the accounts the handler
//! hands to its CPI functions, as the models move them; the models perform none of the Token
//! program's checks. The accounts occupy disjoint memory; "the same account" shows up only as
//! equal keys.
//!
//! `paid` (the assets paid to the redeemer) is measured as what the vault's recorded assets
//! decrease by across the call. `rule_redeem_pays_the_redeemer_the_recorded_decrease` proves,
//! for every successful call, that this decrease is exactly the increase of the balance of the
//! user assets token account (account 6). The arithmetic rules read only the vault account;
//! the token-balance rules carry no arithmetic of their own.
//!
//! Rules on the program's accounting functions (`crate::operations::vault_redeem_shares`, and,
//! for the deposit-then-redeem sequence, `crate::operations::vault_deposit_assets` /
//! `vault_deposit_assets_exact`) are named `*_accounting*` and say what they leave out. The
//! `*_handler_applies_*` rules tie each handler's change of the recorded shares and assets to
//! its accounting function.
//!
//! The only proved shared invariant is `vault_solvent` (`shares <= assets`), assumed on the
//! pre-state exactly where the property text names a solvent vault. It is proved by the seven
//! `rule_vault_solvent_process_*` step rules of `invariant_rules.rs`. The only other pre-state
//! assumptions are the ones a property's own text states (`shares_before > 0` in
//! `redeem_not_short_beyond_rounding`; the pre-state of `redeem_can_exit`).

use cvlr::mathint::NativeInt;
use cvlr::nondet::havoc::alloc_mut_ref_havoced;
use cvlr::prelude::*;
use cvlr_solana::token::{spl_mint_get_supply, spl_token_account_get_amount};
use solana_program::account_info::AccountInfo;

use crate::certora::specs::invariants::support::vault_of;
use crate::certora::specs::invariants::vault_solvent;
use crate::state::Vault;

// Positions in `process_redeem_shares`'s account list.
const VAULT: usize = 0;
const VAULT_ASSETS: usize = 1;
const SHARES_MINT: usize = 3;
const USER_SHARES: usize = 4;
const USER_ASSETS: usize = 6;

// ---------------------------------------------------------------------------------------
// Property `redeem_pays_at_most_proportional_assets`
// ---------------------------------------------------------------------------------------

/// After a successful `process_redeem_shares` of `amount` shares from a solvent vault,
/// `paid * shares_before <= amount * assets_before`, where `paid` is what the vault's recorded
/// assets decrease by. `rule_redeem_pays_the_redeemer_the_recorded_decrease` proves, for the
/// same call, that this decrease is exactly the increase of the redeemer's assets account.
///
/// The decrease is floored at zero: if the recorded assets did not fall the signed inequality
/// holds trivially, so the floor loses nothing. The products are exact: every factor is a
/// `u64`, taken into `NativeInt`.
#[rule]
pub fn rule_redeem_pays_at_most_proportional_assets() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let (shares_before, assets_before, solvent_before) = {
        let vault = vault_of(&accounts[VAULT]);
        (vault.num_shares(), vault.num_assets(), vault_solvent(&vault))
    };
    // Stated by the property ("from a solvent vault"); proved by the
    // `rule_vault_solvent_process_*` step rules of `invariant_rules.rs`.
    cvlr_assume!(solvent_before);

    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount);
    crate::processor::process_redeem_shares(accounts, amount).unwrap();

    let assets_after = {
        let vault = vault_of(&accounts[VAULT]);
        vault.num_assets()
    };
    let paid = assets_before.saturating_sub(assets_after);
    clog!(assets_after, paid);

    cvlr_assert!(
        NativeInt::from(paid) * NativeInt::from(shares_before)
            <= NativeInt::from(amount) * NativeInt::from(assets_before)
    );

    core::mem::forget(account_array);
}

/// The same bound on the program's accounting function
/// `crate::operations::vault_redeem_shares`, which `process_redeem_shares` calls on the vault
/// account's `Vault` with its `amount`: on an arbitrary solvent `Vault`, after `Ok`,
/// `paid * shares_before <= amount * assets_before`, with `paid` the decrease of the recorded
/// assets (floored at zero, as above).
///
/// Narrowing: this is not the handler. Account validation, the handler's guards and the token
/// movements are outside it. It stands beside the handler-level rule above.
#[rule]
pub fn rule_redeem_pays_at_most_proportional_assets_accounting() {
    let vault: &mut Vault = alloc_mut_ref_havoced();

    let shares_before = vault.num_shares();
    let assets_before = vault.num_assets();
    // Stated by the property; proved by the `rule_vault_solvent_process_*` step rules.
    cvlr_assume!(vault_solvent(vault));

    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount);
    crate::operations::vault_redeem_shares(vault, amount).unwrap();

    let assets_after = vault.num_assets();
    let paid = assets_before.saturating_sub(assets_after);
    clog!(assets_after, paid);

    cvlr_assert!(
        NativeInt::from(paid) * NativeInt::from(shares_before)
            <= NativeInt::from(amount) * NativeInt::from(assets_before)
    );
}

// ---------------------------------------------------------------------------------------
// Property `redeem_not_short_beyond_rounding`
// ---------------------------------------------------------------------------------------
//
// Common to the two rules of this property.
//
// `shares_before > 0` is the property's own stated precondition ("from a vault with
// outstanding shares (shares_before > 0)"). It is the only assumption: the property text names
// no solvent vault, so `vault_solvent` is NOT assumed. With `shares_before > 0` the divisor of
// `Vault::convert_shares_to_assets` is never zero, so no path of these rules goes through the
// one input on which the verified build's `mul_div_floor` differs from the deployed one.
//
// `paid` is what the vault's recorded assets decrease by;
// `rule_redeem_pays_the_redeemer_the_recorded_decrease` proves, for the same call, that this
// decrease is exactly the increase of the redeemer's assets account. Each rule asserts that
// the recorded assets did not rise and that `(paid + 1) * shares_before > amount *
// assets_before`. The two assertions together are the signed statement: if the recorded
// assets rose, `paid + 1 <= 0` and the inequality is false, which the first assertion reports.
// The `+ 1` is the property text's one-atom rounding.

/// Handler level, the property as written: `crate::processor::process_redeem_shares`.
#[rule]
pub fn rule_redeem_not_short_beyond_rounding() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let (shares_before, assets_before) = {
        let vault = vault_of(&accounts[VAULT]);
        (vault.num_shares(), vault.num_assets())
    };
    // The property's stated precondition: a vault with outstanding shares.
    cvlr_assume!(shares_before > 0);

    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount);
    crate::processor::process_redeem_shares(accounts, amount).unwrap();

    let assets_after = {
        let vault = vault_of(&accounts[VAULT]);
        vault.num_assets()
    };
    let not_increased = assets_after <= assets_before;
    let paid = assets_before.saturating_sub(assets_after);
    clog!(assets_after, not_increased, paid);

    cvlr_assert!(not_increased);
    cvlr_assert!(
        (NativeInt::from(paid) + NativeInt::from(1u64)) * NativeInt::from(shares_before)
            > NativeInt::from(amount) * NativeInt::from(assets_before)
    );

    core::mem::forget(account_array);
}

/// Accounting level: the same statement on the program's
/// `crate::operations::vault_redeem_shares` over an arbitrary `Vault` with outstanding shares.
/// Narrowing: this is not the handler; account validation, the handler's guards and the token
/// movements are outside it. `rule_redeem_handler_applies_vault_redeem_shares` proves that a
/// successful handler call changes the recorded shares and assets exactly as this function
/// does. It stands beside the handler-level rule above.
#[rule]
pub fn rule_redeem_not_short_beyond_rounding_accounting_shares_outstanding() {
    let vault: &mut Vault = alloc_mut_ref_havoced();

    let shares_before = vault.num_shares();
    let assets_before = vault.num_assets();
    // The property's stated precondition: a vault with outstanding shares.
    cvlr_assume!(shares_before > 0);

    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount);
    crate::operations::vault_redeem_shares(vault, amount).unwrap();

    let assets_after = vault.num_assets();
    let not_increased = assets_after <= assets_before;
    let paid = assets_before.saturating_sub(assets_after);
    clog!(assets_after, not_increased, paid);

    cvlr_assert!(not_increased);
    cvlr_assert!(
        (NativeInt::from(paid) + NativeInt::from(1u64)) * NativeInt::from(shares_before)
            > NativeInt::from(amount) * NativeInt::from(assets_before)
    );
}

// ---------------------------------------------------------------------------------------
// The handler and its accounting function (supports the `*_accounting*` rules)
// ---------------------------------------------------------------------------------------

/// A successful `crate::processor::process_redeem_shares(accounts, amount)` changes the
/// vault's recorded shares and assets exactly as the program's accounting function
/// `crate::operations::vault_redeem_shares` does when called with the same `amount` on a
/// `Vault` that records the same shares and assets: that call returns `Ok`, and leaves the
/// same shares and the same assets.
///
/// `model` is a second, separately allocated `Vault`, arbitrary except for the two recorded
/// amounts (the two assumptions below define it; they do not constrain the vault account).
/// Both calls run the program's own code. With this rule, what a `*_accounting*` rule proves
/// about every `Ok` call of `vault_redeem_shares` (a bound on the decrease of the recorded
/// assets) holds for the recorded assets across every successful handler call.
#[rule]
pub fn rule_redeem_handler_applies_vault_redeem_shares() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let (shares_before, assets_before) = {
        let vault = vault_of(&accounts[VAULT]);
        (vault.num_shares(), vault.num_assets())
    };

    let model: &mut Vault = alloc_mut_ref_havoced();
    cvlr_assume!(model.num_shares() == shares_before);
    cvlr_assume!(model.num_assets() == assets_before);

    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount);

    let model_ok = crate::operations::vault_redeem_shares(model, amount).is_ok();
    let model_shares_after = model.num_shares();
    let model_assets_after = model.num_assets();

    crate::processor::process_redeem_shares(accounts, amount).unwrap();

    let (shares_after, assets_after) = {
        let vault = vault_of(&accounts[VAULT]);
        (vault.num_shares(), vault.num_assets())
    };
    clog!(model_ok, model_shares_after, model_assets_after, shares_after, assets_after);

    cvlr_assert!(model_ok);
    cvlr_assert!(shares_after == model_shares_after);
    cvlr_assert!(assets_after == model_assets_after);

    core::mem::forget(account_array);
}

/// `crate::operations::vault_redeem_shares` returns what it records: after `Ok`, on an
/// arbitrary `Vault`, the returned `shares_to_burn` is the requested amount and exactly the
/// decrease of the recorded shares, and the returned `assets_to_user` is exactly the decrease
/// of the recorded assets (over exact integers). It ties the returned amounts, which the
/// `deposit_then_redeem` accounting rules compare, to the recorded amounts, which the rule
/// above ties to the handler.
#[rule]
pub fn rule_redeem_accounting_returns_what_it_records() {
    let vault: &mut Vault = alloc_mut_ref_havoced();

    let shares_before = vault.num_shares();
    let assets_before = vault.num_assets();

    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount);
    let effect = crate::operations::vault_redeem_shares(vault, amount).unwrap();

    let shares_after = vault.num_shares();
    let assets_after = vault.num_assets();
    let shares_to_burn = effect.shares_to_burn;
    let assets_to_user = effect.assets_to_user;
    clog!(shares_after, assets_after, shares_to_burn, assets_to_user);

    cvlr_assert!(shares_to_burn == amount);
    cvlr_assert!(
        NativeInt::from(shares_after) + NativeInt::from(amount) == NativeInt::from(shares_before)
    );
    cvlr_assert!(
        NativeInt::from(assets_after) + NativeInt::from(assets_to_user)
            == NativeInt::from(assets_before)
    );
}

// ---------------------------------------------------------------------------------------
// Property `redeem_burns_exactly_and_pays_the_redeemer`
// ---------------------------------------------------------------------------------------

/// A successful `process_redeem_shares(accounts, amount)` decreases the user shares account's
/// balance by exactly `amount`: `balance_after + amount == balance_before`, over exact
/// integers.
#[rule]
pub fn rule_redeem_burns_exactly_amount() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let user_shares_before = spl_token_account_get_amount(&accounts[USER_SHARES]);

    let amount: u64 = nondet();
    clog!(amount, user_shares_before);
    crate::processor::process_redeem_shares(accounts, amount).unwrap();

    let user_shares_after = spl_token_account_get_amount(&accounts[USER_SHARES]);
    clog!(user_shares_after);

    cvlr_assert!(
        NativeInt::from(user_shares_after) + NativeInt::from(amount)
            == NativeInt::from(user_shares_before)
    );

    core::mem::forget(account_array);
}

/// A successful `process_redeem_shares` increases the user assets account's balance by exactly
/// what the vault's recorded assets decrease by: the recorded assets do not rise, and
/// `user_assets_after + assets_after == user_assets_before + assets_before` over exact
/// integers (the signed increase equals the signed decrease).
#[rule]
pub fn rule_redeem_pays_the_redeemer_the_recorded_decrease() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let assets_before = {
        let vault = vault_of(&accounts[VAULT]);
        vault.num_assets()
    };
    let user_assets_before = spl_token_account_get_amount(&accounts[USER_ASSETS]);

    let amount: u64 = nondet();
    clog!(amount, assets_before, user_assets_before);
    crate::processor::process_redeem_shares(accounts, amount).unwrap();

    let assets_after = {
        let vault = vault_of(&accounts[VAULT]);
        vault.num_assets()
    };
    let user_assets_after = spl_token_account_get_amount(&accounts[USER_ASSETS]);
    clog!(assets_after, user_assets_after);

    cvlr_assert!(assets_after <= assets_before);
    cvlr_assert!(
        NativeInt::from(user_assets_after) + NativeInt::from(assets_after)
            == NativeInt::from(user_assets_before) + NativeInt::from(assets_before)
    );

    core::mem::forget(account_array);
}

/// `process_redeem_shares` never succeeds when the user assets account (account 6) is the
/// vault assets account passed to it (account 1). An account is identified by its key (the
/// nondeterministic accounts never share data). The comparison is made before the call (keys
/// do not change) and the call is then required to succeed.
#[rule]
pub fn rule_redeem_never_pays_into_the_passed_vault_assets_account() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let is_passed_vault_assets = accounts[USER_ASSETS].key == accounts[VAULT_ASSETS].key;

    let amount: u64 = nondet();
    clog!(amount, is_passed_vault_assets);
    crate::processor::process_redeem_shares(accounts, amount).unwrap();

    cvlr_assert!(!is_passed_vault_assets);

    core::mem::forget(account_array);
}

/// `process_redeem_shares` never succeeds when the user assets account (account 6) is the
/// account the vault records as its assets account (`Vault::vault_assets_account`, compared
/// in place in the pre-state). An account is identified by its key.
#[rule]
pub fn rule_redeem_never_pays_into_the_recorded_vault_assets_account() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let is_recorded_vault_assets = {
        let vault = vault_of(&accounts[VAULT]);
        vault.vault_assets_account == *accounts[USER_ASSETS].key
    };

    let amount: u64 = nondet();
    clog!(amount, is_recorded_vault_assets);
    crate::processor::process_redeem_shares(accounts, amount).unwrap();

    cvlr_assert!(!is_recorded_vault_assets);

    core::mem::forget(account_array);
}

// ---------------------------------------------------------------------------------------
// Property `redeem_can_exit`
// ---------------------------------------------------------------------------------------

/// The pre-state the property `redeem_can_exit` states, assumed on the redeem accounts:
/// a solvent vault, whose assets account holds at least the recorded assets, whose recorded
/// shares equal the shares mint's supply, and a holder whose shares account holds `amount`
/// shares. Returns the recorded shares. Used by the probes and by their controls, so that a
/// control has exactly its probe's assumptions.
#[inline(always)]
fn assume_exit_pre_state(accounts: &[AccountInfo], amount: u64) -> u64 {
    let (shares_before, assets_before, solvent_before) = {
        let vault = vault_of(&accounts[VAULT]);
        (vault.num_shares(), vault.num_assets(), vault_solvent(&vault))
    };
    let vault_assets_balance = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
    let shares_supply = spl_mint_get_supply(&accounts[SHARES_MINT]);
    let user_shares_balance = spl_token_account_get_amount(&accounts[USER_SHARES]);
    clog!(
        shares_before,
        assets_before,
        vault_assets_balance,
        shares_supply,
        user_shares_balance,
        amount
    );

    // Each of the four is stated by the property; `vault_solvent` is also the proved shared
    // invariant (`rule_vault_solvent_process_*` in `invariant_rules.rs`).
    cvlr_assume!(solvent_before);
    cvlr_assume!(vault_assets_balance >= assets_before);
    cvlr_assume!(shares_supply == shares_before);
    cvlr_assume!(user_shares_balance == amount);

    shares_before
}

/// Reachability probe, partial exit: in the stated pre-state, some call of
/// `process_redeem_shares` with `0 < amount < shares_before` succeeds.
/// A satisfy rule: it shows one succeeding input, not that every such input succeeds.
#[rule]
pub fn rule_redeem_can_exit_partial() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let amount: u64 = nondet();
    let shares_before = assume_exit_pre_state(accounts, amount);
    cvlr_assume!(amount > 0);
    cvlr_assume!(amount < shares_before);

    let result = crate::processor::process_redeem_shares(accounts, amount);
    let succeeded = result.is_ok();
    clog!(succeeded);
    cvlr_satisfy!(succeeded);

    core::mem::forget(account_array);
}

/// Control of `rule_redeem_can_exit_partial`: the same assumptions admit a state at all.
#[rule]
pub fn rule_redeem_can_exit_partial_control() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let amount: u64 = nondet();
    let shares_before = assume_exit_pre_state(accounts, amount);
    cvlr_assume!(amount > 0);
    cvlr_assume!(amount < shares_before);

    cvlr_satisfy!(true);

    core::mem::forget(account_array);
}

/// Reachability probe, the last holder's full exit: in the stated pre-state, some call of
/// `process_redeem_shares` with `amount == shares_before > 0` (all outstanding shares)
/// succeeds. A satisfy rule: it shows one succeeding input, not that every such input
/// succeeds.
#[rule]
pub fn rule_redeem_can_exit_full() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let amount: u64 = nondet();
    let shares_before = assume_exit_pre_state(accounts, amount);
    cvlr_assume!(amount > 0);
    cvlr_assume!(amount == shares_before);

    let result = crate::processor::process_redeem_shares(accounts, amount);
    let succeeded = result.is_ok();
    clog!(succeeded);
    cvlr_satisfy!(succeeded);

    core::mem::forget(account_array);
}

/// Control of `rule_redeem_can_exit_full`: the same assumptions admit a state at all.
#[rule]
pub fn rule_redeem_can_exit_full_control() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let amount: u64 = nondet();
    let shares_before = assume_exit_pre_state(accounts, amount);
    cvlr_assume!(amount > 0);
    cvlr_assume!(amount == shares_before);

    cvlr_satisfy!(true);

    core::mem::forget(account_array);
}

/// The assertion beside the probes, on the program's accounting function
/// `crate::operations::vault_redeem_shares` (the only place `process_redeem_shares` takes an
/// arithmetic or solvency error from): for a solvent vault and every `amount` with
/// `0 < amount <= shares_before` (a partial amount or all outstanding shares), it returns
/// `Ok`. None of its failures is a `require!`, so no failing input is pruned.
///
/// Narrowing: this is not the handler. Account validation, the self-transfer guard and the
/// token movements are outside it; the probes above are what reach the handler.
///
/// `amount > 0` and `amount <= shares_before` are the property's own range, the one the probes
/// use: "a holder whose shares account holds `amount` shares" redeems a partial amount or all
/// outstanding shares, and a holder's balance is part of the mint supply, which the property
/// equates with the recorded shares. `0 < amount <= shares_before` gives `shares_before > 0`,
/// so the rule never divides by zero and rests on no assumption about the state beyond the
/// property's solvent vault.
#[rule]
pub fn rule_redeem_exit_accounting_never_errs() {
    let vault: &mut Vault = alloc_mut_ref_havoced();

    let shares_before = vault.num_shares();
    let assets_before = vault.num_assets();
    // Stated by the property; proved by the `rule_vault_solvent_process_*` step rules.
    cvlr_assume!(vault_solvent(vault));

    let amount: u64 = nondet();
    cvlr_assume!(amount > 0);
    cvlr_assume!(amount <= shares_before);
    clog!(shares_before, assets_before, amount);

    let result = crate::operations::vault_redeem_shares(vault, amount);
    let succeeded = result.is_ok();
    clog!(succeeded);
    cvlr_assert!(succeeded);
}

/// The probe that reads `rule_redeem_exit_accounting_never_errs` the other way: the model of
/// `crate::operations::vault_redeem_shares` does have an `Err` path. On a solvent vault, some
/// `amount` above the recorded shares (outside the property's range) makes it return `Err`
/// (`Vault::burn_shares`'s `checked_sub`). A satisfy rule: it must be reached. Without it, the
/// `is_ok()` assertion above could hold only because the model never returns `Err`.
#[rule]
pub fn rule_redeem_exit_accounting_can_err_above_shares() {
    let vault: &mut Vault = alloc_mut_ref_havoced();

    let shares_before = vault.num_shares();
    let assets_before = vault.num_assets();
    cvlr_assume!(vault_solvent(vault));

    let amount: u64 = nondet();
    cvlr_assume!(amount > shares_before);
    clog!(shares_before, assets_before, amount);

    let result = crate::operations::vault_redeem_shares(vault, amount);
    let refused = result.is_err();
    clog!(refused);
    cvlr_satisfy!(refused);
}

// ---------------------------------------------------------------------------------------
// Property `deposit_then_redeem_gives_no_profit` (spans a sequence)
// ---------------------------------------------------------------------------------------

// No rule of this module runs the two handlers in sequence. The direct handler-level rule in
// recorded terms (the deposit handler on `certora_handler_accounts!`, then
// `process_redeem_shares` on clones of the same `AccountInfo`s with the two user token
// accounts in swapped positions, of exactly the rise of the recorded shares, asserting that
// the recorded assets end no lower than they started) was submitted alone in round-2 job 1 for
// `process_deposit` and `process_deposit_exact`; both rules reached the 60-minute job limit
// without a verdict (TIMEOUT, about 2^27 and 2^28 paths) and were removed. The round-1 form
// (reading token balances) timed out as well. See the commentary.
//
// The property is carried, in recorded terms, by composition:
//  * the two accounting-level sequence rules below (`paid <= taken` on the returned amounts);
//  * `rule_deposit_accounting_returns_what_it_records_*` and
//    `rule_redeem_accounting_returns_what_it_records` (the returned amounts are the recorded
//    changes);
//  * `rule_deposit_handler_applies_vault_deposit_assets`,
//    `rule_deposit_exact_handler_applies_vault_deposit_assets_exact` and
//    `rule_redeem_handler_applies_vault_redeem_shares` (each handler changes the recorded
//    shares and assets exactly as its accounting function does, whatever accounts it is given).
// The token side (what leaves the depositor, what the redeemer receives) is
// `rule_redeem_pays_the_redeemer_the_recorded_decrease` here and the `deposits` module's
// `rule_deposit_token_movements_*` rules.

/// Accounting level. On one arbitrary solvent `Vault`, a successful `$deposit` (one of
/// `crate::operations::vault_deposit_assets`, `crate::operations::vault_deposit_assets_exact`,
/// the accounting functions `process_deposit` and `process_deposit_exact` wrap) followed
/// immediately by a successful `crate::operations::vault_redeem_shares` of exactly
/// `shares_to_user` (the shares the deposit minted) returns `assets_to_user` no larger than the
/// deposit's `assets_to_vault` (what the deposit handler takes from the depositor).
///
/// Narrowing: these are not the handlers. Account validation, the handlers' guards and the
/// token movements (that the handlers move exactly `assets_to_vault`, `shares_to_user` and
/// `assets_to_user`) are outside these rules. The `*_handler_applies_*` and
/// `*_accounting_returns_what_it_records*` rules tie the three accounting functions to the
/// three handlers' changes of the recorded shares and assets, whatever accounts each call is
/// given.
macro_rules! deposit_then_redeem_gives_no_profit_accounting {
    ($rule:ident, $deposit:path) => {
        #[rule]
        pub fn $rule() {
            let vault: &mut Vault = alloc_mut_ref_havoced();

            let shares_before = vault.num_shares();
            let assets_before = vault.num_assets();
            // Stated by the property ("starting from a solvent vault"); proved by the
            // `rule_vault_solvent_process_*` step rules of `invariant_rules.rs`.
            cvlr_assume!(vault_solvent(vault));

            let deposit_amount: u64 = nondet();
            clog!(shares_before, assets_before, deposit_amount);

            let deposit = $deposit(vault, deposit_amount).unwrap();
            let taken = deposit.assets_to_vault;
            let minted = deposit.shares_to_user;
            clog!(taken, minted);

            let redeem = crate::operations::vault_redeem_shares(vault, minted).unwrap();
            let paid = redeem.assets_to_user;
            clog!(paid);

            cvlr_assert!(paid <= taken);
        }
    };
}

deposit_then_redeem_gives_no_profit_accounting!(
    rule_deposit_then_redeem_gives_no_profit_accounting_deposit,
    crate::operations::vault_deposit_assets
);
deposit_then_redeem_gives_no_profit_accounting!(
    rule_deposit_then_redeem_gives_no_profit_accounting_deposit_exact,
    crate::operations::vault_deposit_assets_exact
);

/// The deposit legs' recorded-state link. A successful `crate::processor::$handler(accounts,
/// amount)` changes the vault's recorded shares and assets exactly as the program's accounting
/// function `crate::operations::$accounting` does when called with the same `amount` on a
/// `Vault` that records the same shares and assets: that call returns `Ok`, and leaves the
/// same shares and the same assets. The shape is that of
/// `rule_redeem_handler_applies_vault_redeem_shares`; `model` is a second, separately
/// allocated `Vault`, and both calls run the program's own code. No assumption on the vault.
///
/// Caveat: in the verified build `Vault::mint_shares` and `Vault::add_token` refuse a zero
/// amount with `panic!()` (`require_gt!`), so on such an input the model call prunes the path
/// instead of returning `Err`, and `cvlr_assert!(model_ok)` cannot observe a handler success on
/// which the separate call would have refused that way. (The handler runs the same two
/// functions on the same recorded amounts and the same `amount`.)
///
/// The handler's validation crosses the PDA stand-ins of `invariants/pda.rs`: the verdict holds
/// for every outcome of the derivation and establishes nothing about which address is accepted.
macro_rules! deposit_handler_applies_accounting {
    ($rule:ident, $handler:ident, $accounting:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_before, assets_before) = {
                let vault = vault_of(&accounts[VAULT]);
                (vault.num_shares(), vault.num_assets())
            };

            let model: &mut Vault = alloc_mut_ref_havoced();
            cvlr_assume!(model.num_shares() == shares_before);
            cvlr_assume!(model.num_assets() == assets_before);

            let amount: u64 = nondet();
            clog!(shares_before, assets_before, amount);

            let model_ok = crate::operations::$accounting(model, amount).is_ok();
            let model_shares_after = model.num_shares();
            let model_assets_after = model.num_assets();

            crate::processor::$handler(accounts, amount).unwrap();

            let (shares_after, assets_after) = {
                let vault = vault_of(&accounts[VAULT]);
                (vault.num_shares(), vault.num_assets())
            };
            clog!(model_ok, model_shares_after, model_assets_after, shares_after, assets_after);

            cvlr_assert!(model_ok);
            cvlr_assert!(shares_after == model_shares_after);
            cvlr_assert!(assets_after == model_assets_after);

            core::mem::forget(account_array);
        }
    };
}

deposit_handler_applies_accounting!(
    rule_deposit_handler_applies_vault_deposit_assets,
    process_deposit,
    vault_deposit_assets
);
deposit_handler_applies_accounting!(
    rule_deposit_exact_handler_applies_vault_deposit_assets_exact,
    process_deposit_exact,
    vault_deposit_assets_exact
);

/// `crate::operations::$accounting` returns what it records: after `Ok`, on an arbitrary
/// `Vault`, the returned `shares_to_user` is exactly the rise of the recorded shares and the
/// returned `assets_to_vault` is exactly the rise of the recorded assets (over exact integers).
/// With `rule_redeem_accounting_returns_what_it_records` it ties the returned amounts the
/// accounting-level sequence rules compare to the recorded amounts the `*_handler_applies_*`
/// rules tie to the handlers. No assumption.
macro_rules! deposit_accounting_returns_what_it_records {
    ($rule:ident, $accounting:ident) => {
        #[rule]
        pub fn $rule() {
            let vault: &mut Vault = alloc_mut_ref_havoced();

            let shares_before = vault.num_shares();
            let assets_before = vault.num_assets();

            let amount: u64 = nondet();
            clog!(shares_before, assets_before, amount);
            let effect = crate::operations::$accounting(vault, amount).unwrap();

            let shares_after = vault.num_shares();
            let assets_after = vault.num_assets();
            let shares_to_user = effect.shares_to_user;
            let assets_to_vault = effect.assets_to_vault;
            clog!(shares_after, assets_after, shares_to_user, assets_to_vault);

            cvlr_assert!(
                NativeInt::from(shares_before) + NativeInt::from(shares_to_user)
                    == NativeInt::from(shares_after)
            );
            cvlr_assert!(
                NativeInt::from(assets_before) + NativeInt::from(assets_to_vault)
                    == NativeInt::from(assets_after)
            );
        }
    };
}

deposit_accounting_returns_what_it_records!(
    rule_deposit_accounting_returns_what_it_records_vault_deposit_assets,
    vault_deposit_assets
);
deposit_accounting_returns_what_it_records!(
    rule_deposit_accounting_returns_what_it_records_vault_deposit_assets_exact,
    vault_deposit_assets_exact
);
