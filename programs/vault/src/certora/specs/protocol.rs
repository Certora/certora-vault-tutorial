//! The rules for the `protocol` component: program-wide properties, each one specification
//! instantiated per instruction handler.
//!
//! # What each rule drives
//!
//! * `..._process_<handler>`: the program's own handler `crate::processor::process_<handler>`,
//!   in the "success implies" shape: read the pre-state, call the handler and `.unwrap()` it,
//!   assert on the post-state. In the verified build the program's `require*!` guards panic,
//!   and a path that panics or returns `Err` is pruned, as the runtime reverts it. The token
//!   CPIs are the stand-ins of `crate::certora::specs::invariants::cpi` (the program's CPI
//!   functions are empty stubs), and the two PDA derivations are the stand-ins of
//!   `crate::certora::specs::invariants::pda` (each call returns an arbitrary well-formed
//!   result, so the PDA checks accept or refuse any account).
//! * `..._<context>_load`: the program's own account validation
//!   `crate::loaders::<Context>::load`. It is the first statement of each handler
//!   (`<Context>::load(accounts)?`), so a handler succeeds only if it does: what a successful
//!   `load` implies, every successful handler that uses it implies. These are the account
//!   checks the program does make (signer, recorded keys, token program).
//! * `..._vault_<function>`: the program's own accounting function
//!   `crate::operations::vault_<function>` on an arbitrary `Vault`. `share_price_never_decreases`
//!   and `no_assets_without_shares` have these beside their handler-level rules (they cost
//!   seconds and their counterexamples show the arithmetic alone); `deposit_rounding_loss_bounded`
//!   has only these. Each handler calls its accounting function once, on the vault account's
//!   bytes, and writes the vault nowhere else; the handler's account validation and CPIs are
//!   outside these rules.
//!
//! No rule drives a function this module defines. The only functions here are the state
//! predicate `no_assets_without_shares` and the macros that generate the rules.
//!
//! # Accounts
//!
//! A handler-level rule passes the handler exactly the accounts it takes, built by the shared
//! `crate::certora_handler_accounts!`: one `cvlr_solana::cvlr_new_account_info()` per account,
//! the account model of `cvlr_deserialize_nondet_accounts` (which is 16 of the same). Keys,
//! owners, flags, lamports, data and data lengths are arbitrary; the accounts occupy disjoint
//! memory and their keys may coincide. The handlers take their accounts with
//! `next_account_info` and never look at the rest of the slice. The validation rules use the 16
//! accounts of `cvlr_deserialize_nondet_accounts`.
//!
//! # Assumptions
//!
//! * The property's own hypothesis on the pre-state: the invariant itself in the three
//!   `invariant` properties (the induction hypothesis the property's text states), and
//!   `vault_solvent` where the property's text says "for a solvent vault"
//!   (`share_price_never_decreases`, `deposit_rounding_loss_bounded`). `vault_solvent` is the
//!   shared invariant proved by the seven `rule_vault_solvent_process_*` steps of
//!   `invariant_rules.rs`.
//! * `any_state` / `reachable_state` (`assume_pre_state!`). A rule marked `any_state` assumes
//!   nothing more: it is meant to verify, and then holds from every state the types allow. A
//!   rule marked `reachable_state` is one the program fails; so that its counterexample starts
//!   from a state the program can be in, it assumes the proved `vault_solvent` on the pre-state
//!   and, where its handler's transfer is between two positions carrying one key, that the two
//!   positions show one balance (on chain one key is one account; in the model two positions
//!   never share data). These assumptions only remove counterexamples; the rule stays violated.
//! * `distinct_keys` (three companion rules): one assumption about the call, that the token
//!   account at the other end of the handler's transfer does not carry the vault assets
//!   account's key.
//! * Nothing else: no owner, signer or data-length assumption. A rule that reads a token
//!   balance or a mint supply prunes accounts whose data is shorter than a token account
//!   (165 bytes) or a mint (82 bytes), as the token models the handler runs do.

use cvlr::mathint::NativeInt;
use cvlr::nondet::havoc::alloc_mut_ref_havoced;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;
use cvlr_solana::token::{spl_mint_get_supply, spl_token_account_get_amount};
use solana_program::account_info::AccountInfo;

use crate::certora::specs::invariants::support::vault_of;
use crate::certora::specs::invariants::vault_solvent;
use crate::state::Vault;

/// Runs one handler on `$accounts` with an arbitrary amount and keeps only its successes.
/// `process_update_reward` takes no amount.
macro_rules! call_handler {
    (process_update_reward, $accounts:ident) => {
        crate::processor::process_update_reward($accounts).unwrap()
    };
    ($handler:ident, $accounts:ident) => {{
        let amount: u64 = nondet();
        clog!(amount);
        crate::processor::$handler($accounts, amount).unwrap()
    }};
}

/// What a rule assumes about the vault's pre-state beyond its property's own hypothesis.
///
/// * `any_state`: nothing.
/// * `reachable_state`: the proved shared invariant `vault_solvent`
///   (`rule_vault_solvent_process_*` in `invariant_rules.rs`). For the rules the program
///   fails, so that the counterexample starts from a state the invariant admits.
macro_rules! assume_pre_state {
    (any_state, $solvent:ident) => {
        let _ = $solvent;
    };
    (reachable_state, $solvent:ident) => {
        cvlr_assume!($solvent);
    };
}

/// For a `reachable_state` rule whose handler transfers between the vault assets account
/// (`$accounts[1]`, balance `$balance`) and `$accounts[$other]`: when the two positions carry
/// the same key, they show the same balance. On chain one key is one account with one balance;
/// in the model two positions never share data.
macro_rules! assume_one_balance_per_key {
    (any_state, $accounts:ident, $other:expr, $same_key:ident, $balance:ident) => {};
    (reachable_state, $accounts:ident, $other:expr, $same_key:ident, $balance:ident) => {
        if $same_key {
            let other_position_balance = spl_token_account_get_amount(&$accounts[$other]);
            clog!(other_position_balance);
            cvlr_assume!(other_position_balance == $balance);
        }
    };
}

/// What a rule assumes about the call.
///
/// * `every_call`: nothing.
/// * `distinct_keys`: the token account at the other end of the handler's transfer does not
///   carry the vault assets account's key.
macro_rules! assume_call {
    (every_call, $same_key:ident) => {};
    (distinct_keys, $same_key:ident) => {
        cvlr_assume!(!$same_key);
    };
}

// =============================================================================================
// Token consistency, on the handlers
//
// The vault is the first account of every handler and the vault assets token account the
// second. Balances and the supply are read through the token model, before and after.
// `$other` is the position of the token account at the other end of the handler's transfer to
// or from the vault assets account; whether the two have the same key is logged, because the
// token model (like the Token program) moves nothing in a transfer from an account to itself.
// The vault's recorded totals and fee are logged before the call.
// =============================================================================================

// ---------------------------------------------------------------------------------------------
// recorded_shares_equal_mint_supply (invariant)
//
// The vault's recorded shares equal the supply of its shares mint; every handler that mints or
// burns shares preserves it. "Its shares mint" is the account in the handler's shares-mint
// position (`$mint`), which each of these handlers requires to have the key the vault records
// (`rule_own_accounts_*`).
// ---------------------------------------------------------------------------------------------

macro_rules! shares_equal_mint_supply {
    ($rule:ident, $handler:ident, $pre:ident, $mint:expr) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (pre_shares, pre_assets, fee_bps, pre_solvent) = {
                let vault = vault_of(&accounts[0]);
                (
                    vault.num_shares(),
                    vault.num_assets(),
                    u64::from(vault.fee_bps),
                    vault_solvent(&vault),
                )
            };
            let pre_supply = spl_mint_get_supply(&accounts[$mint]);
            clog!(pre_shares, pre_assets, fee_bps, pre_supply);
            // The induction hypothesis the property's text states.
            cvlr_assume!(pre_shares == pre_supply);
            assume_pre_state!($pre, pre_solvent);

            call_handler!($handler, accounts);

            let post_shares = {
                let vault = vault_of(&accounts[0]);
                vault.num_shares()
            };
            let post_supply = spl_mint_get_supply(&accounts[$mint]);
            clog!(post_shares, post_supply);
            cvlr_assert!(post_shares == post_supply);

            core::mem::forget(account_array);
        }
    };
}

shares_equal_mint_supply!(
    rule_shares_equal_mint_supply_process_deposit,
    process_deposit,
    any_state,
    3
);
shares_equal_mint_supply!(
    rule_shares_equal_mint_supply_process_deposit_exact,
    process_deposit_exact,
    any_state,
    3
);
shares_equal_mint_supply!(
    rule_shares_equal_mint_supply_process_deposit_with_fee,
    process_deposit_with_fee,
    any_state,
    4
);
shares_equal_mint_supply!(
    rule_shares_equal_mint_supply_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact,
    reachable_state,
    4
);
shares_equal_mint_supply!(
    rule_shares_equal_mint_supply_process_redeem_shares,
    process_redeem_shares,
    any_state,
    3
);

// ---------------------------------------------------------------------------------------------
// recorded_assets_backed_by_vault_token_account (invariant)
//
// The vault's recorded assets never exceed the balance of the vault assets token account;
// every handler preserves it. `process_update_reward` makes no transfer and has no `$other`.
//
// `process_deposit` does not reject a transfer between the vault assets account and itself
// (its four siblings do, `VaultError::SelfTransfer`). Its rule is stated for every call, and a
// companion (`..._distinct_accounts`) restates it under one assumption about the call: the
// two keys differ.
// ---------------------------------------------------------------------------------------------

macro_rules! assets_backed {
    ($rule:ident, $handler:ident, $pre:ident $(, $call:ident, $other:expr)?) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (pre_shares, pre_assets, fee_bps, pre_solvent) = {
                let vault = vault_of(&accounts[0]);
                (
                    vault.num_shares(),
                    vault.num_assets(),
                    u64::from(vault.fee_bps),
                    vault_solvent(&vault),
                )
            };
            let pre_balance = spl_token_account_get_amount(&accounts[1]);
            clog!(pre_shares, pre_assets, fee_bps, pre_balance);
            $(
                let transfer_within_one_key: bool = accounts[1].key == accounts[$other].key;
                clog!(transfer_within_one_key);
                assume_call!($call, transfer_within_one_key);
                assume_one_balance_per_key!(
                    $pre,
                    accounts,
                    $other,
                    transfer_within_one_key,
                    pre_balance
                );
            )?
            // The induction hypothesis the property's text states.
            cvlr_assume!(pre_assets <= pre_balance);
            assume_pre_state!($pre, pre_solvent);

            call_handler!($handler, accounts);

            let post_assets = {
                let vault = vault_of(&accounts[0]);
                vault.num_assets()
            };
            let post_balance = spl_token_account_get_amount(&accounts[1]);
            clog!(post_assets, post_balance);
            cvlr_assert!(post_assets <= post_balance);

            core::mem::forget(account_array);
        }
    };
}

assets_backed!(
    rule_assets_backed_process_deposit,
    process_deposit,
    reachable_state,
    every_call,
    4
);
assets_backed!(
    rule_assets_backed_process_deposit_distinct_accounts,
    process_deposit,
    any_state,
    distinct_keys,
    4
);
assets_backed!(
    rule_assets_backed_process_deposit_exact,
    process_deposit_exact,
    any_state,
    every_call,
    4
);
assets_backed!(
    rule_assets_backed_process_deposit_with_fee,
    process_deposit_with_fee,
    any_state,
    every_call,
    5
);
assets_backed!(
    rule_assets_backed_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact,
    any_state,
    every_call,
    5
);
assets_backed!(
    rule_assets_backed_process_redeem_shares,
    process_redeem_shares,
    any_state,
    every_call,
    6
);
assets_backed!(rule_assets_backed_process_update_reward, process_update_reward, any_state);
assets_backed!(rule_assets_backed_process_slash, process_slash, any_state, every_call, 2);

// ---------------------------------------------------------------------------------------------
// recorded_assets_track_token_movement (safety property)
//
// In a successful handler, the vault's recorded assets change by exactly the amount by which
// the balance of the vault assets token account changes. Stated as
// `post_assets - pre_assets == post_balance - pre_balance` over exact integers, with the
// subtractions moved across so that no difference is negative.
//
// `process_deposit` and `process_slash` do not reject a transfer between the vault assets
// account and itself. Their rules are stated for every call, and a companion each
// (`..._distinct_accounts`) restates them under one assumption about the call: the two keys
// differ.
// ---------------------------------------------------------------------------------------------

macro_rules! assets_track_tokens {
    ($rule:ident, $handler:ident, $pre:ident, $call:ident, $other:expr) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (pre_shares, pre_assets, fee_bps, pre_solvent) = {
                let vault = vault_of(&accounts[0]);
                (
                    vault.num_shares(),
                    vault.num_assets(),
                    u64::from(vault.fee_bps),
                    vault_solvent(&vault),
                )
            };
            let pre_balance = spl_token_account_get_amount(&accounts[1]);
            let transfer_within_one_key: bool = accounts[1].key == accounts[$other].key;
            clog!(pre_shares, pre_assets, fee_bps, pre_balance, transfer_within_one_key);
            assume_call!($call, transfer_within_one_key);
            assume_one_balance_per_key!(
                $pre,
                accounts,
                $other,
                transfer_within_one_key,
                pre_balance
            );
            assume_pre_state!($pre, pre_solvent);

            call_handler!($handler, accounts);

            let post_assets = {
                let vault = vault_of(&accounts[0]);
                vault.num_assets()
            };
            let post_balance = spl_token_account_get_amount(&accounts[1]);
            clog!(post_assets, post_balance);
            cvlr_assert!(
                NativeInt::from(post_assets) + NativeInt::from(pre_balance)
                    == NativeInt::from(pre_assets) + NativeInt::from(post_balance)
            );

            core::mem::forget(account_array);
        }
    };
}

assets_track_tokens!(
    rule_assets_track_tokens_process_deposit,
    process_deposit,
    reachable_state,
    every_call,
    4
);
assets_track_tokens!(
    rule_assets_track_tokens_process_deposit_distinct_accounts,
    process_deposit,
    any_state,
    distinct_keys,
    4
);
assets_track_tokens!(
    rule_assets_track_tokens_process_deposit_exact,
    process_deposit_exact,
    any_state,
    every_call,
    4
);
assets_track_tokens!(
    rule_assets_track_tokens_process_deposit_with_fee,
    process_deposit_with_fee,
    any_state,
    every_call,
    5
);
assets_track_tokens!(
    rule_assets_track_tokens_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact,
    reachable_state,
    every_call,
    5
);
assets_track_tokens!(
    rule_assets_track_tokens_process_redeem_shares,
    process_redeem_shares,
    any_state,
    every_call,
    6
);
assets_track_tokens!(
    rule_assets_track_tokens_process_slash,
    process_slash,
    reachable_state,
    every_call,
    2
);
assets_track_tokens!(
    rule_assets_track_tokens_process_slash_distinct_accounts,
    process_slash,
    any_state,
    distinct_keys,
    2
);

// =============================================================================================
// share_price_never_decreases (safety property)
//
// For a solvent vault, no deposit, redemption or reward lowers the assets backing each share:
// `assets_after * shares_before >= assets_before * shares_after`, over exact integers. Stated
// on each handler (`rule_share_price_never_decreases_process_*`) and on the accounting function
// each handler calls on the vault (`rule_share_price_never_decreases_vault_*`).
// =============================================================================================

macro_rules! handler_share_price_never_decreases {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (pre_shares, pre_assets, fee_bps, pre_solvent) = {
                let vault = vault_of(&accounts[0]);
                (
                    vault.num_shares(),
                    vault.num_assets(),
                    u64::from(vault.fee_bps),
                    vault_solvent(&vault),
                )
            };
            clog!(pre_shares, pre_assets, fee_bps);
            // The proved shared invariant (`rule_vault_solvent_process_*`), which the
            // property's text also states ("for a solvent vault").
            cvlr_assume!(pre_solvent);

            call_handler!($handler, accounts);

            let (post_shares, post_assets) = {
                let vault = vault_of(&accounts[0]);
                (vault.num_shares(), vault.num_assets())
            };
            clog!(post_shares, post_assets);
            cvlr_assert!(
                NativeInt::from(post_assets) * NativeInt::from(pre_shares)
                    >= NativeInt::from(pre_assets) * NativeInt::from(post_shares)
            );

            core::mem::forget(account_array);
        }
    };
}

handler_share_price_never_decreases!(
    rule_share_price_never_decreases_process_deposit,
    process_deposit
);
handler_share_price_never_decreases!(
    rule_share_price_never_decreases_process_deposit_exact,
    process_deposit_exact
);
handler_share_price_never_decreases!(
    rule_share_price_never_decreases_process_deposit_with_fee,
    process_deposit_with_fee
);
handler_share_price_never_decreases!(
    rule_share_price_never_decreases_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact
);
handler_share_price_never_decreases!(
    rule_share_price_never_decreases_process_redeem_shares,
    process_redeem_shares
);
handler_share_price_never_decreases!(
    rule_share_price_never_decreases_process_update_reward,
    process_update_reward
);

/// The same on an accounting function: `$op` runs it on an arbitrary vault.
macro_rules! share_price_never_decreases {
    ($rule:ident, |$vault:ident| $op:block) => {
        #[rule]
        pub fn $rule() {
            let $vault: &mut Vault = alloc_mut_ref_havoced();
            // The proved shared invariant (`rule_vault_solvent_process_*`), which the
            // property's text also states ("for a solvent vault").
            cvlr_assume!(vault_solvent($vault));
            let pre_shares = $vault.num_shares();
            let pre_assets = $vault.num_assets();
            let fee_bps = u64::from($vault.fee_bps);
            clog!(pre_shares, pre_assets, fee_bps);

            $op;

            let post_shares = $vault.num_shares();
            let post_assets = $vault.num_assets();
            clog!(post_shares, post_assets);
            cvlr_assert!(
                NativeInt::from(post_assets) * NativeInt::from(pre_shares)
                    >= NativeInt::from(pre_assets) * NativeInt::from(post_shares)
            );
        }
    };
}

// `process_deposit`.
share_price_never_decreases!(rule_share_price_never_decreases_vault_deposit_assets, |vault| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::operations::vault_deposit_assets(vault, amount).unwrap();
});

// `process_deposit_exact`.
share_price_never_decreases!(
    rule_share_price_never_decreases_vault_deposit_assets_exact,
    |vault| {
        let amount: u64 = nondet();
        clog!(amount);
        crate::operations::vault_deposit_assets_exact(vault, amount).unwrap();
    }
);

// `process_deposit_with_fee`.
share_price_never_decreases!(
    rule_share_price_never_decreases_vault_deposit_assets_with_fee,
    |vault| {
        let amount: u64 = nondet();
        clog!(amount);
        crate::operations::vault_deposit_assets_with_fee(vault, amount).unwrap();
    }
);

// `process_deposit_with_fee_exact`.
share_price_never_decreases!(
    rule_share_price_never_decreases_vault_deposit_assets_with_fee_exact,
    |vault| {
        let amount: u64 = nondet();
        clog!(amount);
        crate::operations::vault_deposit_assets_with_fee_exact(vault, amount).unwrap();
    }
);

// `process_redeem_shares`.
share_price_never_decreases!(rule_share_price_never_decreases_vault_redeem_shares, |vault| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::operations::vault_redeem_shares(vault, amount).unwrap();
});

// `process_update_reward`. The handler passes the balance of the vault assets token account;
// here it is an arbitrary `u64`.
share_price_never_decreases!(rule_share_price_never_decreases_vault_update_reward, |vault| {
    let vault_assets_account_amount: u64 = nondet();
    clog!(vault_assets_account_amount);
    crate::operations::vault_update_reward(vault, vault_assets_account_amount).unwrap();
});

// =============================================================================================
// deposit_rounding_loss_bounded (attack vector: inflation), on the accounting functions
//
// For a solvent vault, immediately after a successful deposit, the assets the minted shares
// can be redeemed for at the vault's new price are at least the assets that entered the vault
// for them minus one atom. The minted shares are the function's `shares_to_user` and the assets
// that entered the vault are its `assets_to_vault`: the two amounts the handler hands to the
// mint and the transfer CPIs. The redeemable amount is the program's own
// `Vault::convert_shares_to_assets` on the vault as the deposit left it; a conversion that
// fails counts as zero. VERIFIED means the depositor cannot lose more than one atom.
//
// There is no handler-level rule for this property: the two of the non-exact deposits were the
// slowest rules of the module and are left out so that the full run fits one job, and the two
// of the exact deposits timed out (see the commentary for the jobs).
// =============================================================================================

macro_rules! deposit_rounding_loss_bounded {
    ($rule:ident, $deposit:path) => {
        #[rule]
        pub fn $rule() {
            let vault: &mut Vault = alloc_mut_ref_havoced();
            // The proved shared invariant (`rule_vault_solvent_process_*`), which the
            // property's text also states ("for a solvent vault").
            cvlr_assume!(vault_solvent(vault));
            let pre_shares = vault.num_shares();
            let pre_assets = vault.num_assets();
            let fee_bps = u64::from(vault.fee_bps);
            let amount: u64 = nondet();
            clog!(pre_shares, pre_assets, fee_bps, amount);

            let effect = $deposit(vault, amount).unwrap();

            let minted_shares = effect.shares_to_user;
            let assets_in = effect.assets_to_vault;
            let post_shares = vault.num_shares();
            let post_assets = vault.num_assets();
            let redeemable = match vault.convert_shares_to_assets(minted_shares) {
                Ok(assets) => assets,
                Err(_) => 0,
            };
            clog!(minted_shares, assets_in, post_shares, post_assets, redeemable);
            cvlr_assert!(NativeInt::from(redeemable) + 1u64 >= NativeInt::from(assets_in));
        }
    };
}

// `process_deposit`.
deposit_rounding_loss_bounded!(
    rule_deposit_rounding_loss_bounded_vault_deposit_assets,
    crate::operations::vault_deposit_assets
);
// `process_deposit_exact`.
deposit_rounding_loss_bounded!(
    rule_deposit_rounding_loss_bounded_vault_deposit_assets_exact,
    crate::operations::vault_deposit_assets_exact
);
// `process_deposit_with_fee`.
deposit_rounding_loss_bounded!(
    rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee,
    crate::operations::vault_deposit_assets_with_fee
);
// `process_deposit_with_fee_exact`.
deposit_rounding_loss_bounded!(
    rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee_exact,
    crate::operations::vault_deposit_assets_with_fee_exact
);

// =============================================================================================
// no_assets_without_shares (invariant)
//
// A vault with zero recorded shares has zero recorded assets; every handler preserves it.
// Writers of `Vault::shares` and `Vault::assets`, from the code: `Vault::mint_shares` and
// `Vault::add_token` (`vault_deposit_assets`, `vault_deposit_assets_exact`,
// `vault_deposit_assets_with_fee`), `Vault::add_token` (`vault_update_reward`),
// `Vault::burn_shares` and `Vault::del_token` (`vault_redeem_shares`), `Vault::del_token`
// (`vault_process_slash`). `vault_deposit_assets_with_fee_exact` takes the vault mutably and
// assigns neither field; it is stepped too. No instruction creates a `Vault`, so there is no
// base case.
//
// Each step drives the handler on the vault account's bytes
// (`rule_no_assets_without_shares_process_*`); the six handlers that take an amount also have
// the step on their accounting function (`rule_no_assets_without_shares_vault_*`).
// =============================================================================================

/// A vault with zero recorded shares has zero recorded assets.
fn no_assets_without_shares(vault: &Vault) -> bool {
    vault.num_shares() != 0 || vault.num_assets() == 0
}

/// One step on a handler: `crate::processor::$handler` on the vault account's bytes.
macro_rules! handler_preserves_no_assets_without_shares {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (pre_shares, pre_assets, pre_holds) = {
                let vault = vault_of(&accounts[0]);
                (vault.num_shares(), vault.num_assets(), no_assets_without_shares(&vault))
            };
            clog!(pre_shares, pre_assets);
            // The induction hypothesis the property's text states.
            cvlr_assume!(pre_holds);

            call_handler!($handler, accounts);

            let (post_shares, post_assets, post_holds) = {
                let vault = vault_of(&accounts[0]);
                (vault.num_shares(), vault.num_assets(), no_assets_without_shares(&vault))
            };
            clog!(post_shares, post_assets);
            cvlr_assert!(post_holds);

            core::mem::forget(account_array);
        }
    };
}

handler_preserves_no_assets_without_shares!(
    rule_no_assets_without_shares_process_deposit,
    process_deposit
);
handler_preserves_no_assets_without_shares!(
    rule_no_assets_without_shares_process_deposit_exact,
    process_deposit_exact
);
handler_preserves_no_assets_without_shares!(
    rule_no_assets_without_shares_process_deposit_with_fee,
    process_deposit_with_fee
);
handler_preserves_no_assets_without_shares!(
    rule_no_assets_without_shares_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact
);
handler_preserves_no_assets_without_shares!(
    rule_no_assets_without_shares_process_redeem_shares,
    process_redeem_shares
);
handler_preserves_no_assets_without_shares!(
    rule_no_assets_without_shares_process_slash,
    process_slash
);

// `process_update_reward`: the reward is the balance of the vault assets token account (the
// second account), read through the token model and logged. The program fails this step, so
// the rule is a `reachable_state` one: it also assumes the proved `vault_solvent`
// (`rule_vault_solvent_process_*`) on the pre-state.
#[rule]
pub fn rule_no_assets_without_shares_process_update_reward() {
    let account_array = crate::certora_handler_accounts!(process_update_reward);
    let accounts: &[AccountInfo] = &account_array[..];

    let (pre_shares, pre_assets, pre_holds, pre_solvent) = {
        let vault = vault_of(&accounts[0]);
        (
            vault.num_shares(),
            vault.num_assets(),
            no_assets_without_shares(&vault),
            vault_solvent(&vault),
        )
    };
    let vault_assets_account_amount = spl_token_account_get_amount(&accounts[1]);
    clog!(pre_shares, pre_assets, vault_assets_account_amount);
    // The induction hypothesis the property's text states.
    cvlr_assume!(pre_holds);
    assume_pre_state!(reachable_state, pre_solvent);

    crate::processor::process_update_reward(accounts).unwrap();

    let (post_shares, post_assets, post_holds) = {
        let vault = vault_of(&accounts[0]);
        (vault.num_shares(), vault.num_assets(), no_assets_without_shares(&vault))
    };
    clog!(post_shares, post_assets);
    cvlr_assert!(post_holds);

    core::mem::forget(account_array);
}

/// The same step on an accounting function: `$op` runs it on an arbitrary vault.
macro_rules! preserves_no_assets_without_shares {
    ($rule:ident, |$vault:ident| $op:block) => {
        #[rule]
        pub fn $rule() {
            let $vault: &mut Vault = alloc_mut_ref_havoced();
            // The induction hypothesis the property's text states.
            cvlr_assume!(no_assets_without_shares($vault));
            let pre_shares = $vault.num_shares();
            let pre_assets = $vault.num_assets();
            clog!(pre_shares, pre_assets);

            $op;

            let post_shares = $vault.num_shares();
            let post_assets = $vault.num_assets();
            clog!(post_shares, post_assets);
            cvlr_assert!(no_assets_without_shares($vault));
        }
    };
}

// `process_deposit`.
preserves_no_assets_without_shares!(rule_no_assets_without_shares_vault_deposit_assets, |vault| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::operations::vault_deposit_assets(vault, amount).unwrap();
});

// `process_deposit_exact`.
preserves_no_assets_without_shares!(
    rule_no_assets_without_shares_vault_deposit_assets_exact,
    |vault| {
        let amount: u64 = nondet();
        clog!(amount);
        crate::operations::vault_deposit_assets_exact(vault, amount).unwrap();
    }
);

// `process_deposit_with_fee`.
preserves_no_assets_without_shares!(
    rule_no_assets_without_shares_vault_deposit_assets_with_fee,
    |vault| {
        let amount: u64 = nondet();
        clog!(amount);
        crate::operations::vault_deposit_assets_with_fee(vault, amount).unwrap();
    }
);

// `process_deposit_with_fee_exact`.
preserves_no_assets_without_shares!(
    rule_no_assets_without_shares_vault_deposit_assets_with_fee_exact,
    |vault| {
        let amount: u64 = nondet();
        clog!(amount);
        crate::operations::vault_deposit_assets_with_fee_exact(vault, amount).unwrap();
    }
);

// `process_redeem_shares`.
preserves_no_assets_without_shares!(rule_no_assets_without_shares_vault_redeem_shares, |vault| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::operations::vault_redeem_shares(vault, amount).unwrap();
});

// `process_slash`.
preserves_no_assets_without_shares!(rule_no_assets_without_shares_vault_process_slash, |vault| {
    let amount: u64 = nondet();
    clog!(amount);
    crate::operations::vault_process_slash(vault, amount).unwrap();
});

// =============================================================================================
// Which accounts a handler accepts
//
// Each condition is evaluated on the accounts before the program runs (validation writes no
// account, no handler writes a recorded key, and an account's key, owner and signer flag do not
// change), and a success must imply it.
//
// Where the program makes the check, the rule drives the validation the handler starts with,
// `crate::loaders::<Context>::load` (`load_implies!`): the handler returns its error, so what a
// successful `load` implies every successful handler that uses it implies. Where a check turned
// out to be missing, the rule drives the whole handler (`handler_implies!`), so that its
// counterexample is a successful instruction. `process_update_reward` is always driven whole.
// =============================================================================================

/// `$name: $condition` pairs over the vault (`$vault`, read in place) and the accounts; a
/// successful `crate::loaders::$context::load` must imply each. The accounts are the 16 of
/// `cvlr_deserialize_nondet_accounts`.
macro_rules! load_implies {
    ($rule:ident, $context:ident, |$vault:ident, $accounts:ident| { $($name:ident: $ok:expr),+ $(,)? }) => {
        #[rule]
        pub fn $rule() {
            let account_array = Box::new(cvlr_deserialize_nondet_accounts());
            let $accounts: &[AccountInfo] = &account_array[..];

            let ($($name,)+): ($(load_implies!(@bool $name),)+) = {
                let $vault = vault_of(&$accounts[0]);
                ($($ok,)+)
            };
            $( clog!($name); )+

            let context = crate::loaders::$context::load($accounts).unwrap();

            $( cvlr_assert!($name); )+

            core::mem::forget(context);
            core::mem::forget(account_array);
        }
    };
    (@bool $name:ident) => { bool };
}

/// The same for a successful `crate::processor::$handler`. The vault's recorded totals are
/// logged before the call, so that a success in the state `shares == 0 < assets` (where the
/// verified build's `mul_div_floor` returns 0 on a zero divisor and the deployed build's
/// returns an error) can be recognised. `$pre` as `assume_pre_state!` describes.
macro_rules! handler_implies {
    ($rule:ident, $handler:ident, $pre:ident, |$vault:ident, $accounts:ident| { $($name:ident: $ok:expr),+ $(,)? }) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let $accounts: &[AccountInfo] = &account_array[..];

            let (pre_shares, pre_assets, pre_solvent) = {
                let vault = vault_of(&$accounts[0]);
                (vault.num_shares(), vault.num_assets(), vault_solvent(&vault))
            };
            let ($($name,)+): ($(handler_implies!(@bool $name),)+) = {
                let $vault = vault_of(&$accounts[0]);
                ($($ok,)+)
            };
            clog!(pre_shares, pre_assets);
            $( clog!($name); )+
            assume_pre_state!($pre, pre_solvent);

            call_handler!($handler, $accounts);

            $( cvlr_assert!($name); )+

            core::mem::forget(account_array);
        }
    };
    (@bool $name:ident) => { bool };
}

// ---------------------------------------------------------------------------------------------
// user_fund_movements_require_signer (safety property)
//
// A deposit or a redemption succeeds only when the account in the handler's authority
// position, which the handler hands to the token transfer or burn as its authority, has signed
// the transaction.
// ---------------------------------------------------------------------------------------------

// `process_deposit`, `process_deposit_exact`. Accounts: vault, vault assets, assets mint,
// shares mint, user assets, authority, user shares, token program.
load_implies!(rule_requires_signer_deposit_context_load, DepositContext, |_vault, accounts| {
    authority_is_signer: accounts[5].is_signer,
});

// `process_deposit_with_fee`, `process_deposit_with_fee_exact`. Accounts: vault, vault assets,
// vault fee, assets mint, shares mint, user assets, authority, user shares, token program.
load_implies!(
    rule_requires_signer_deposit_with_fee_context_load,
    DepositWithFeeContext,
    |_vault, accounts| {
        authority_is_signer: accounts[6].is_signer,
    }
);

// `process_redeem_shares`. Accounts: vault, vault assets, assets mint, shares mint, user
// shares, authority, user assets, token program.
load_implies!(
    rule_requires_signer_redeem_shares_context_load,
    RedeemSharesContext,
    |_vault, accounts| {
        authority_is_signer: accounts[5].is_signer,
    }
);

// ---------------------------------------------------------------------------------------------
// handlers_accept_only_the_vaults_own_accounts (safety property)
//
// Every account a handler takes in a role the vault records must be the recorded one, and the
// token program must be the SPL Token program. Each named condition compares the key of the
// account in that role's position with the key the vault records.
// ---------------------------------------------------------------------------------------------

// `process_deposit`, `process_deposit_exact`.
load_implies!(rule_own_accounts_deposit_context_load, DepositContext, |vault, accounts| {
    vault_assets_is_recorded: vault.vault_assets_account == *accounts[1].key,
    assets_mint_is_recorded: vault.assets_mint == *accounts[2].key,
    shares_mint_is_recorded: vault.shares_mint == *accounts[3].key,
    token_program_is_spl_token: *accounts[7].key == spl_token::id(),
});

// `process_deposit_with_fee`, `process_deposit_with_fee_exact`.
load_implies!(
    rule_own_accounts_deposit_with_fee_context_load,
    DepositWithFeeContext,
    |vault, accounts| {
        vault_assets_is_recorded: vault.vault_assets_account == *accounts[1].key,
        fee_account_is_recorded: vault.fee_token_account == *accounts[2].key,
        assets_mint_is_recorded: vault.assets_mint == *accounts[3].key,
        shares_mint_is_recorded: vault.shares_mint == *accounts[4].key,
        token_program_is_spl_token: *accounts[8].key == spl_token::id(),
    }
);

// `process_redeem_shares`.
load_implies!(
    rule_own_accounts_redeem_shares_context_load,
    RedeemSharesContext,
    |vault, accounts| {
        vault_assets_is_recorded: vault.vault_assets_account == *accounts[1].key,
        assets_mint_is_recorded: vault.assets_mint == *accounts[2].key,
        shares_mint_is_recorded: vault.shares_mint == *accounts[3].key,
        token_program_is_spl_token: *accounts[7].key == spl_token::id(),
    }
);

// `process_update_reward`. Accounts: vault, vault assets.
handler_implies!(
    rule_own_accounts_process_update_reward,
    process_update_reward,
    any_state,
    |vault, accounts| {
        vault_assets_is_recorded: vault.vault_assets_account == *accounts[1].key,
    }
);

// `process_slash`. Accounts: vault, vault assets, user token account, assets mint, authority,
// token program. One rule per role, so that each has its own verdict.
//
// The vault assets account: `SlashContext::validate` never compares it with
// `vault.vault_assets_account`; it only runs the PDA check, whose derivation is the stand-in of
// `crate::certora::specs::invariants::pda` (an arbitrary address per call). The rule is strict
// and cannot be proved under that stand-in (see the commentary).
handler_implies!(
    rule_own_accounts_process_slash_vault_assets,
    process_slash,
    reachable_state,
    |vault, accounts| {
        vault_assets_is_recorded: vault.vault_assets_account == *accounts[1].key,
    }
);

handler_implies!(
    rule_own_accounts_process_slash_assets_mint,
    process_slash,
    reachable_state,
    |vault, accounts| {
        assets_mint_is_recorded: vault.assets_mint == *accounts[3].key,
    }
);

load_implies!(
    rule_own_accounts_slash_context_load_token_program,
    SlashContext,
    |_vault, accounts| {
        token_program_is_spl_token: *accounts[5].key == spl_token::id(),
    }
);

// ---------------------------------------------------------------------------------------------
// vault_account_owned_by_program (safety property)
//
// A successful handler implies that the vault account (the first account of every handler's
// account list), which the handler deserializes and trusts, is owned by this program.
// ---------------------------------------------------------------------------------------------

macro_rules! vault_owned_by_program {
    ($rule:ident, $handler:ident) => {
        handler_implies!($rule, $handler, reachable_state, |_vault, accounts| {
            vault_owner_is_program: *accounts[0].owner == crate::ID,
        });
    };
}

vault_owned_by_program!(rule_vault_owned_by_program_process_deposit, process_deposit);
vault_owned_by_program!(
    rule_vault_owned_by_program_process_deposit_exact,
    process_deposit_exact
);
vault_owned_by_program!(
    rule_vault_owned_by_program_process_deposit_with_fee,
    process_deposit_with_fee
);
vault_owned_by_program!(
    rule_vault_owned_by_program_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact
);
vault_owned_by_program!(
    rule_vault_owned_by_program_process_redeem_shares,
    process_redeem_shares
);
vault_owned_by_program!(
    rule_vault_owned_by_program_process_update_reward,
    process_update_reward
);
vault_owned_by_program!(rule_vault_owned_by_program_process_slash, process_slash);
