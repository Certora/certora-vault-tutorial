//! The rules for the `deposits` component: `crate::processor::process_deposit` and
//! `crate::processor::process_deposit_exact`.
//!
//! Two kinds of rule, and each rule's doc comment says which it is:
//!
//! * **Handler rules** drive `crate::processor::process_deposit` or
//!   `crate::processor::process_deposit_exact` on exactly the eight accounts the handler takes
//!   (`crate::certora_handler_accounts!`: one `cvlr_solana::cvlr_new_account_info()` per
//!   account, in the loader's order), in the "success implies" shape (call, `.unwrap()`,
//!   assert). Token amounts are read from the token accounts' data with the cvlr-solana
//!   accessor, before and after the call, so "minted to the depositor", "taken from the
//!   depositor" and "entered the vault" are what the token CPI stand-ins
//!   (`crate::certora::specs::invariants::cpi`) moved.
//! * **Accounting rules** drive the program's accounting function
//!   `crate::operations::vault_deposit_assets` or
//!   `crate::operations::vault_deposit_assets_exact` on a nondeterministic `Vault`. What that
//!   narrowing leaves out: account validation (`DepositContext::load`), the self-transfer guard
//!   of `process_deposit_exact`, and the token movement. The handler rules
//!   `rule_deposit_token_movements_*` tie the tokens a deposit moves to the amounts the vault
//!   records, which is what the accounting rules speak about.
//!
//! Account positions (`DepositContext::load`): 0 vault, 1 vault assets account, 2 assets mint,
//! 3 shares mint, 4 user assets account, 5 authority (signer), 6 user shares account, 7 token
//! program. Accounts occupy disjoint memory and their keys may coincide, so "the same account
//! in two positions" appears as equal keys only.
//!
//! In the verified build the program's `require*!` guards panic, and a path that panics or
//! returns `Err` (caught by `.unwrap()`) is pruned, as the runtime reverts it. The program's two
//! PDA derivations are the stand-ins of `crate::certora::specs::invariants::pda` (an arbitrary
//! well-formed result), so no rule here rests on which address is derived.

use cvlr::mathint::NativeInt;
use cvlr::prelude::*;
use cvlr_solana::token::spl_token_account_get_amount;
use solana_program::account_info::AccountInfo;

use crate::certora::specs::invariants::support::vault_of;
use crate::certora::specs::invariants::vault_solvent;
use crate::state::Vault;

const VAULT: usize = 0;
const VAULT_ASSETS: usize = 1;
const USER_ASSETS: usize = 4;
const USER_SHARES: usize = 6;

/// The vault's recorded shares and assets, and the shared invariant `vault_solvent` on it. The
/// borrow of the vault account ends before this returns.
#[inline(always)]
fn recorded(accounts: &[AccountInfo]) -> (u64, u64, bool) {
    let vault = vault_of(&accounts[VAULT]);
    (vault.num_shares(), vault.num_assets(), vault_solvent(&vault))
}

/// Whether the depositor's assets account is the vault's assets account: the same key in both
/// positions, which is the comparison `process_deposit_exact` itself makes.
#[inline(always)]
fn source_is_vault_assets_account(accounts: &[AccountInfo]) -> bool {
    accounts[USER_ASSETS].key == accounts[VAULT_ASSETS].key
}

#[inline(always)]
fn int(value: u64) -> NativeInt {
    NativeInt::from(value)
}

// ---------------------------------------------------------------------------------------------
// deposit_rejects_vault_assets_account_as_source
// ---------------------------------------------------------------------------------------------

/// Handler rule. A successful deposit did not have the vault's own assets account as the
/// depositor's assets account. Nothing is assumed about the pre-state. The keys are compared
/// before the call (an account's key does not change) and the comparison is asserted false
/// after the handler has succeeded.
macro_rules! rejects_vault_assets_account_as_source {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let source_is_vault_assets_account = source_is_vault_assets_account(accounts);
            let (shares_before, assets_before, _) = recorded(accounts);
            let amount: u64 = nondet();
            clog!(shares_before, assets_before, amount, source_is_vault_assets_account);

            crate::processor::$handler(accounts, amount).unwrap();

            let (shares_after, assets_after, _) = recorded(accounts);
            clog!(shares_after, assets_after);
            cvlr_assert!(!source_is_vault_assets_account);

            core::mem::forget(account_array);
        }
    };
}

rejects_vault_assets_account_as_source!(
    rule_deposit_rejects_vault_assets_account_as_source_process_deposit,
    process_deposit
);
rejects_vault_assets_account_as_source!(
    rule_deposit_rejects_vault_assets_account_as_source_process_deposit_exact,
    process_deposit_exact
);

// ---------------------------------------------------------------------------------------------
// deposit_mints_at_most_proportional_shares
// ---------------------------------------------------------------------------------------------

/// Handler rule. After a successful deposit into a solvent vault, the share tokens credited to
/// the depositor's shares account (`minted`) and the asset tokens that arrived in the vault's
/// assets account (`assets_taken`) satisfy
/// `minted * assets_before <= assets_taken * shares_before`.
///
/// The only assumption of the strict rules (`$distinct_source` false) is `vault_solvent` on the
/// pre-state, the property's own hypothesis.
///
/// With `$distinct_source` true the rule also assumes that the depositor's assets account is
/// not the vault's assets account. That assumption is not claimed to hold of `process_deposit`
/// (which does not check it): it excludes exactly the case on which the strict rule
/// `rule_deposit_mints_at_most_proportional_shares_process_deposit` fails, and that strict rule
/// stays beside it and keeps the case in view.
macro_rules! mints_at_most_proportional_shares {
    ($rule:ident, $handler:ident, $distinct_source:literal) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let source_is_vault_assets_account = source_is_vault_assets_account(accounts);
            if $distinct_source {
                cvlr_assume!(!source_is_vault_assets_account);
            }
            let (shares_before, assets_before, solvent) = recorded(accounts);
            cvlr_assume!(solvent);
            let vault_tokens_before = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let user_shares_before = spl_token_account_get_amount(&accounts[USER_SHARES]);
            let amount: u64 = nondet();
            clog!(shares_before, assets_before, amount, source_is_vault_assets_account);
            clog!(vault_tokens_before, user_shares_before);

            crate::processor::$handler(accounts, amount).unwrap();

            let vault_tokens_after = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let user_shares_after = spl_token_account_get_amount(&accounts[USER_SHARES]);
            clog!(vault_tokens_after, user_shares_after);

            // "minted" and "taken" are increases.
            cvlr_assert!(user_shares_after >= user_shares_before);
            cvlr_assert!(vault_tokens_after >= vault_tokens_before);
            let minted = user_shares_after - user_shares_before;
            let assets_taken = vault_tokens_after - vault_tokens_before;
            clog!(minted, assets_taken);

            cvlr_assert!(
                int(minted) * int(assets_before) <= int(assets_taken) * int(shares_before)
            );

            core::mem::forget(account_array);
        }
    };
}

mints_at_most_proportional_shares!(
    rule_deposit_mints_at_most_proportional_shares_process_deposit,
    process_deposit,
    false
);
mints_at_most_proportional_shares!(
    rule_deposit_mints_at_most_proportional_shares_process_deposit_exact,
    process_deposit_exact,
    false
);
// Companion of the strict `process_deposit` rule: the same statement for every source other
// than the vault's assets account.
mints_at_most_proportional_shares!(
    rule_deposit_mints_at_most_proportional_shares_process_deposit_distinct_source,
    process_deposit,
    true
);

/// Handler rule, the empty-vault clause. After a successful deposit into an empty vault (zero
/// recorded shares and zero recorded assets, the clause's own hypothesis), the share tokens
/// credited to the depositor's shares account (`minted`) equal the asset tokens that arrived in
/// the vault's assets account (`assets_taken`): exactly one share per asset taken.
///
/// `$distinct_source` is as in `mints_at_most_proportional_shares!`: the strict rules assume
/// nothing else; the companion also assumes that the depositor's assets account is not the
/// vault's assets account, which excludes exactly the case on which the strict
/// `process_deposit` rule fails, and that strict rule keeps the case in view.
macro_rules! empty_vault_one_share_per_asset {
    ($rule:ident, $handler:ident, $distinct_source:literal) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let source_is_vault_assets_account = source_is_vault_assets_account(accounts);
            if $distinct_source {
                cvlr_assume!(!source_is_vault_assets_account);
            }
            let (shares_before, assets_before, _) = recorded(accounts);
            cvlr_assume!(shares_before == 0);
            cvlr_assume!(assets_before == 0);
            let vault_tokens_before = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let user_shares_before = spl_token_account_get_amount(&accounts[USER_SHARES]);
            let amount: u64 = nondet();
            clog!(shares_before, assets_before, amount, source_is_vault_assets_account);
            clog!(vault_tokens_before, user_shares_before);

            crate::processor::$handler(accounts, amount).unwrap();

            let vault_tokens_after = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
            let user_shares_after = spl_token_account_get_amount(&accounts[USER_SHARES]);
            clog!(vault_tokens_after, user_shares_after);

            // "minted" and "taken" are increases.
            cvlr_assert!(user_shares_after >= user_shares_before);
            cvlr_assert!(vault_tokens_after >= vault_tokens_before);
            let minted = user_shares_after - user_shares_before;
            let assets_taken = vault_tokens_after - vault_tokens_before;
            clog!(minted, assets_taken);

            cvlr_assert!(minted == assets_taken);

            core::mem::forget(account_array);
        }
    };
}

empty_vault_one_share_per_asset!(
    rule_deposit_empty_vault_one_share_per_asset_process_deposit,
    process_deposit,
    false
);
empty_vault_one_share_per_asset!(
    rule_deposit_empty_vault_one_share_per_asset_process_deposit_exact,
    process_deposit_exact,
    false
);
// Companion of the strict `process_deposit` rule: the same statement for every source other
// than the vault's assets account.
empty_vault_one_share_per_asset!(
    rule_deposit_empty_vault_one_share_per_asset_process_deposit_distinct_source,
    process_deposit,
    true
);

/// Accounting rule. After a successful `$op` on a solvent vault, the shares it tells the handler
/// to mint and the assets it tells the handler to take satisfy
/// `shares_to_user * assets_before <= assets_to_vault * shares_before`.
macro_rules! accounting_mints_at_most_proportional_shares {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault: Vault = nondet();
            let shares_before = vault.num_shares();
            let assets_before = vault.num_assets();
            cvlr_assume!(vault_solvent(&vault));
            let amount: u64 = nondet();
            clog!(shares_before, assets_before, amount);

            let effect = crate::operations::$op(&mut vault, amount).unwrap();

            let minted = effect.shares_to_user;
            let assets_taken = effect.assets_to_vault;
            clog!(minted, assets_taken);
            cvlr_assert!(int(minted) * int(assets_before) <= int(assets_taken) * int(shares_before));
        }
    };
}

accounting_mints_at_most_proportional_shares!(
    rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets,
    vault_deposit_assets
);
accounting_mints_at_most_proportional_shares!(
    rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets_exact,
    vault_deposit_assets_exact
);

/// Accounting rule. A successful `$op` on an empty vault (zero shares and zero assets) mints
/// exactly one share per asset taken.
macro_rules! accounting_empty_vault_one_share_per_asset {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault: Vault = nondet();
            let shares_before = vault.num_shares();
            let assets_before = vault.num_assets();
            cvlr_assume!(shares_before == 0);
            cvlr_assume!(assets_before == 0);
            let amount: u64 = nondet();
            clog!(shares_before, assets_before, amount);

            let effect = crate::operations::$op(&mut vault, amount).unwrap();

            let minted = effect.shares_to_user;
            let assets_taken = effect.assets_to_vault;
            clog!(minted, assets_taken);
            cvlr_assert!(minted == assets_taken);
        }
    };
}

accounting_empty_vault_one_share_per_asset!(
    rule_deposit_empty_vault_one_share_per_asset_vault_deposit_assets,
    vault_deposit_assets
);
accounting_empty_vault_one_share_per_asset!(
    rule_deposit_empty_vault_one_share_per_asset_vault_deposit_assets_exact,
    vault_deposit_assets_exact
);

// ---------------------------------------------------------------------------------------------
// deposit_shares_not_short_beyond_rounding
// ---------------------------------------------------------------------------------------------

/// Handler rule. After a successful deposit with argument `amount` into a solvent vault with
/// outstanding shares, the share tokens credited to the depositor's shares account (`minted`)
/// satisfy `(minted + 1) * assets_before > amount * shares_before`. The two assumptions
/// (`vault_solvent`, `shares_before > 0`) are the property's own hypotheses. It reads one token
/// account (the depositor's shares account) and the vault.
macro_rules! shares_not_short_beyond_rounding {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_before, assets_before, solvent) = recorded(accounts);
            cvlr_assume!(solvent);
            cvlr_assume!(shares_before > 0);
            let user_shares_before = spl_token_account_get_amount(&accounts[USER_SHARES]);
            let amount: u64 = nondet();
            clog!(shares_before, assets_before, amount, user_shares_before);

            crate::processor::$handler(accounts, amount).unwrap();

            let user_shares_after = spl_token_account_get_amount(&accounts[USER_SHARES]);
            clog!(user_shares_after);

            // "minted" is an increase.
            cvlr_assert!(user_shares_after >= user_shares_before);
            let minted = user_shares_after - user_shares_before;
            clog!(minted);

            cvlr_assert!(
                (int(minted) + int(1)) * int(assets_before) > int(amount) * int(shares_before)
            );

            core::mem::forget(account_array);
        }
    };
}

shares_not_short_beyond_rounding!(
    rule_deposit_shares_not_short_beyond_rounding_process_deposit,
    process_deposit
);
shares_not_short_beyond_rounding!(
    rule_deposit_shares_not_short_beyond_rounding_process_deposit_exact,
    process_deposit_exact
);

/// Accounting rule. After a successful `$op` with argument `amount` on a solvent vault with
/// outstanding shares, `(shares_to_user + 1) * assets_before > amount * shares_before`.
macro_rules! accounting_shares_not_short_beyond_rounding {
    ($rule:ident, $op:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault: Vault = nondet();
            let shares_before = vault.num_shares();
            let assets_before = vault.num_assets();
            cvlr_assume!(vault_solvent(&vault));
            cvlr_assume!(shares_before > 0);
            let amount: u64 = nondet();
            clog!(shares_before, assets_before, amount);

            let effect = crate::operations::$op(&mut vault, amount).unwrap();

            let minted = effect.shares_to_user;
            clog!(minted);
            cvlr_assert!(
                (int(minted) + int(1)) * int(assets_before) > int(amount) * int(shares_before)
            );
        }
    };
}

accounting_shares_not_short_beyond_rounding!(
    rule_deposit_shares_not_short_beyond_rounding_vault_deposit_assets,
    vault_deposit_assets
);
accounting_shares_not_short_beyond_rounding!(
    rule_deposit_shares_not_short_beyond_rounding_vault_deposit_assets_exact,
    vault_deposit_assets_exact
);

// ---------------------------------------------------------------------------------------------
// deposit_takes_what_was_agreed_and_mints_something
// ---------------------------------------------------------------------------------------------

/// Handler rule. A successful `process_deposit` with argument `amount` decreases the
/// depositor's assets account by exactly `amount`. Nothing is assumed about the pre-state.
#[rule]
pub fn rule_deposit_takes_exactly_amount_process_deposit() {
    let account_array = crate::certora_handler_accounts!(process_deposit);
    let accounts: &[AccountInfo] = &account_array[..];

    let source_is_vault_assets_account = source_is_vault_assets_account(accounts);
    let (shares_before, assets_before, _) = recorded(accounts);
    let user_assets_before = spl_token_account_get_amount(&accounts[USER_ASSETS]);
    let vault_tokens_before = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
    let user_shares_before = spl_token_account_get_amount(&accounts[USER_SHARES]);
    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount, source_is_vault_assets_account);
    clog!(user_assets_before, vault_tokens_before, user_shares_before);

    crate::processor::process_deposit(accounts, amount).unwrap();

    let (shares_after, assets_after, _) = recorded(accounts);
    let user_assets_after = spl_token_account_get_amount(&accounts[USER_ASSETS]);
    let vault_tokens_after = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
    let user_shares_after = spl_token_account_get_amount(&accounts[USER_SHARES]);
    clog!(shares_after, assets_after);
    clog!(user_assets_after, vault_tokens_after, user_shares_after);

    cvlr_assert!(int(user_assets_before) == int(user_assets_after) + int(amount));

    core::mem::forget(account_array);
}

/// Handler rule. A successful `process_deposit_exact` with argument `amount` decreases the
/// depositor's assets account by no more than `amount`. Nothing is assumed about the pre-state.
#[rule]
pub fn rule_deposit_exact_takes_at_most_amount_process_deposit_exact() {
    let account_array = crate::certora_handler_accounts!(process_deposit_exact);
    let accounts: &[AccountInfo] = &account_array[..];

    let (shares_before, assets_before, _) = recorded(accounts);
    let user_assets_before = spl_token_account_get_amount(&accounts[USER_ASSETS]);
    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount, user_assets_before);

    crate::processor::process_deposit_exact(accounts, amount).unwrap();

    let user_assets_after = spl_token_account_get_amount(&accounts[USER_ASSETS]);
    clog!(user_assets_after);
    cvlr_assert!(int(user_assets_before) <= int(user_assets_after) + int(amount));

    core::mem::forget(account_array);
}

/// Handler rule, shares side of what a successful deposit moves: the depositor's shares account
/// gains at least one share token, and exactly as many as the vault's recorded `shares` grow.
/// Nothing is assumed about the pre-state. It reads one token account (the depositor's shares
/// account) and the vault.
macro_rules! token_movements_shares {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let (shares_before, _, _) = recorded(accounts);
            let user_shares_before = spl_token_account_get_amount(&accounts[USER_SHARES]);
            let amount: u64 = nondet();
            clog!(shares_before, user_shares_before, amount);

            crate::processor::$handler(accounts, amount).unwrap();

            let (shares_after, _, _) = recorded(accounts);
            let user_shares_after = spl_token_account_get_amount(&accounts[USER_SHARES]);
            clog!(shares_after, user_shares_after);

            // At least one share token is credited to the depositor.
            cvlr_assert!(int(user_shares_after) >= int(user_shares_before) + int(1));
            // The share tokens credited are the shares the vault records as minted.
            cvlr_assert!(
                int(user_shares_after) + int(shares_before)
                    == int(user_shares_before) + int(shares_after)
            );

            core::mem::forget(account_array);
        }
    };
}

token_movements_shares!(
    rule_deposit_token_movements_shares_process_deposit,
    process_deposit
);
token_movements_shares!(
    rule_deposit_token_movements_shares_process_deposit_exact,
    process_deposit_exact
);

/// Handler rule, assets side of what a successful `process_deposit` moves, when the depositor's
/// assets account is not the vault's assets account: the depositor's assets account loses
/// exactly `amount`; what it loses arrives in the vault's assets account; and what arrives
/// there is what the vault's recorded `assets` grow by. It reads two token accounts (the
/// depositor's and the vault's assets accounts) and the vault.
///
/// The one assumption, that the depositor's assets account is not the vault's assets account,
/// is not claimed to hold of `process_deposit`, which does not check it. It excludes exactly
/// the case of the finding stated by
/// `rule_deposit_rejects_vault_assets_account_as_source_process_deposit`, and
/// `rule_deposit_takes_exactly_amount_process_deposit`, which assumes nothing and fails on
/// exactly the excluded case, keeps that case in view.
#[rule]
pub fn rule_deposit_token_movements_assets_process_deposit_distinct_source() {
    let account_array = crate::certora_handler_accounts!(process_deposit);
    let accounts: &[AccountInfo] = &account_array[..];

    cvlr_assume!(!source_is_vault_assets_account(accounts));
    let (_, assets_before, _) = recorded(accounts);
    let user_assets_before = spl_token_account_get_amount(&accounts[USER_ASSETS]);
    let vault_tokens_before = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
    let amount: u64 = nondet();
    clog!(assets_before, user_assets_before, vault_tokens_before, amount);

    crate::processor::process_deposit(accounts, amount).unwrap();

    let (_, assets_after, _) = recorded(accounts);
    let user_assets_after = spl_token_account_get_amount(&accounts[USER_ASSETS]);
    let vault_tokens_after = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
    clog!(assets_after, user_assets_after, vault_tokens_after);

    // The depositor pays exactly `amount`.
    cvlr_assert!(int(user_assets_before) == int(user_assets_after) + int(amount));
    // What leaves the depositor's assets account arrives in the vault's.
    cvlr_assert!(
        int(user_assets_before) + int(vault_tokens_before)
            == int(user_assets_after) + int(vault_tokens_after)
    );
    // What arrives in the vault's assets account is what the vault records.
    cvlr_assert!(
        int(vault_tokens_after) + int(assets_before) == int(vault_tokens_before) + int(assets_after)
    );

    core::mem::forget(account_array);
}

/// Handler rule, assets side of what a successful `process_deposit_exact` moves, seen on the
/// depositor's assets account: it loses at least one asset token, and exactly as many as the
/// vault's recorded `assets` grow. Nothing is assumed about the pre-state
/// (`process_deposit_exact` has the self-transfer guard). It reads one token account (the
/// depositor's assets account) and the vault.
#[rule]
pub fn rule_deposit_token_movements_assets_from_user_process_deposit_exact() {
    let account_array = crate::certora_handler_accounts!(process_deposit_exact);
    let accounts: &[AccountInfo] = &account_array[..];

    let (_, assets_before, _) = recorded(accounts);
    let user_assets_before = spl_token_account_get_amount(&accounts[USER_ASSETS]);
    let amount: u64 = nondet();
    clog!(assets_before, user_assets_before, amount);

    crate::processor::process_deposit_exact(accounts, amount).unwrap();

    let (_, assets_after, _) = recorded(accounts);
    let user_assets_after = spl_token_account_get_amount(&accounts[USER_ASSETS]);
    clog!(assets_after, user_assets_after);

    // The depositor pays at least one asset.
    cvlr_assert!(int(user_assets_after) + int(1) <= int(user_assets_before));
    // What leaves the depositor's assets account is what the vault records.
    cvlr_assert!(
        int(user_assets_before) + int(assets_before) == int(user_assets_after) + int(assets_after)
    );

    core::mem::forget(account_array);
}

/// Handler rule, assets side of what a successful `process_deposit_exact` moves, seen on the
/// vault's assets account: it gains exactly as many asset tokens as the vault's recorded
/// `assets` grow. Nothing is assumed about the pre-state. It reads one token account (the
/// vault's assets account) and the vault.
#[rule]
pub fn rule_deposit_token_movements_assets_to_vault_process_deposit_exact() {
    let account_array = crate::certora_handler_accounts!(process_deposit_exact);
    let accounts: &[AccountInfo] = &account_array[..];

    let (_, assets_before, _) = recorded(accounts);
    let vault_tokens_before = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
    let amount: u64 = nondet();
    clog!(assets_before, vault_tokens_before, amount);

    crate::processor::process_deposit_exact(accounts, amount).unwrap();

    let (_, assets_after, _) = recorded(accounts);
    let vault_tokens_after = spl_token_account_get_amount(&accounts[VAULT_ASSETS]);
    clog!(assets_after, vault_tokens_after);

    // What arrives in the vault's assets account is what the vault records.
    cvlr_assert!(
        int(vault_tokens_after) + int(assets_before) == int(vault_tokens_before) + int(assets_after)
    );

    core::mem::forget(account_array);
}

/// Accounting rule. A successful `vault_deposit_assets` with argument `amount` tells the handler
/// to take exactly `amount` and to mint at least one share, and records exactly those two
/// amounts in the vault. Nothing is assumed about the vault.
#[rule]
pub fn rule_deposit_accounting_takes_amount_and_mints_vault_deposit_assets() {
    let mut vault: Vault = nondet();
    let shares_before = vault.num_shares();
    let assets_before = vault.num_assets();
    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount);

    let effect = crate::operations::vault_deposit_assets(&mut vault, amount).unwrap();

    let minted = effect.shares_to_user;
    let assets_taken = effect.assets_to_vault;
    let shares_after = vault.num_shares();
    let assets_after = vault.num_assets();
    clog!(minted, assets_taken, shares_after, assets_after);
    cvlr_assert!(assets_taken == amount);
    cvlr_assert!(minted >= 1);
    cvlr_assert!(int(shares_after) == int(shares_before) + int(minted));
    cvlr_assert!(int(assets_after) == int(assets_before) + int(assets_taken));
}

/// Accounting rule. A successful `vault_deposit_assets_exact` tells the handler to take at least
/// one asset and to mint at least one share, and records exactly those two amounts in the
/// vault. Nothing is assumed about the vault.
#[rule]
pub fn rule_deposit_accounting_takes_and_mints_at_least_one_vault_deposit_assets_exact() {
    let mut vault: Vault = nondet();
    let shares_before = vault.num_shares();
    let assets_before = vault.num_assets();
    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount);

    let effect = crate::operations::vault_deposit_assets_exact(&mut vault, amount).unwrap();

    let minted = effect.shares_to_user;
    let assets_taken = effect.assets_to_vault;
    let shares_after = vault.num_shares();
    let assets_after = vault.num_assets();
    clog!(minted, assets_taken, shares_after, assets_after);
    cvlr_assert!(assets_taken >= 1);
    cvlr_assert!(minted >= 1);
    cvlr_assert!(int(shares_after) == int(shares_before) + int(minted));
    cvlr_assert!(int(assets_after) == int(assets_before) + int(assets_taken));
}

/// Accounting rule. A successful `vault_deposit_assets_exact` with argument `amount` tells the
/// handler to take no more than `amount`. Nothing is assumed about the vault.
#[rule]
pub fn rule_deposit_accounting_takes_at_most_amount_vault_deposit_assets_exact() {
    let mut vault: Vault = nondet();
    let shares_before = vault.num_shares();
    let assets_before = vault.num_assets();
    let amount: u64 = nondet();
    clog!(shares_before, assets_before, amount);

    let effect = crate::operations::vault_deposit_assets_exact(&mut vault, amount).unwrap();

    let assets_taken = effect.assets_to_vault;
    clog!(assets_taken);
    cvlr_assert!(assets_taken <= amount);
}

// ---------------------------------------------------------------------------------------------
// deposit_can_succeed
// ---------------------------------------------------------------------------------------------

/// Case (a): a solvent vault with outstanding shares and recorded assets. Pinned to 2 shares
/// and 3 recorded assets (a share price other than one) and a deposit of 3.
const WITH_SHARES: u8 = 0;
/// Case (b): an empty vault, zero shares and zero recorded assets. Any positive amount.
const EMPTY_VAULT: u8 = 1;
/// Case (c): zero shares and positive recorded assets. Any such vault, any positive amount.
const ZERO_SHARES_WITH_ASSETS: u8 = 2;

/// The assumptions of case `CASE` on the vault's recorded shares and assets and on the amount.
#[inline(always)]
fn assume_case<const CASE: u8>(shares_before: u64, assets_before: u64, amount: u64) {
    cvlr_assume!(amount > 0);
    match CASE {
        WITH_SHARES => {
            cvlr_assume!(shares_before == 2);
            cvlr_assume!(assets_before == 3);
            cvlr_assume!(amount == 3);
        }
        EMPTY_VAULT => {
            cvlr_assume!(shares_before == 0);
            cvlr_assume!(assets_before == 0);
        }
        _ => {
            cvlr_assume!(shares_before == 0);
            cvlr_assume!(assets_before > 0);
        }
    }
}

/// The pre-state of a handler probe and of its control: a solvent vault in case `CASE`, a
/// positive `amount`, and a depositor's assets account that is not the vault's assets account.
/// Returns `amount`.
///
/// "A depositor holding enough assets" is not assumed here: the transfer stand-in
/// (`invariants/cpi.rs`) assumes that the source holds at least the amount transferred, so
/// every success has it.
#[inline(always)]
fn well_formed_deposit<const CASE: u8>(accounts: &[AccountInfo]) -> u64 {
    cvlr_assume!(!source_is_vault_assets_account(accounts));
    let (shares_before, assets_before, solvent) = recorded(accounts);
    cvlr_assume!(solvent);
    let amount: u64 = nondet();
    assume_case::<CASE>(shares_before, assets_before, amount);
    clog!(shares_before, assets_before, amount);
    amount
}

/// Reachability probe (handler): from the pre-state of `well_formed_deposit::<$case>`, some
/// execution of the handler returns `Ok`. The call is not unwrapped. A witness crosses the PDA
/// stand-ins (success for some derived address, not for the real one) and the token CPI
/// stand-ins (no owner, authority or mint check).
macro_rules! probe_can_succeed {
    ($rule:ident, $handler:ident, $case:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!($handler);
            let accounts: &[AccountInfo] = &account_array[..];

            let amount = well_formed_deposit::<{ $case }>(accounts);

            let result = crate::processor::$handler(accounts, amount);
            let succeeded = result.is_ok();
            core::mem::forget(result);
            clog!(succeeded);
            cvlr_satisfy!(succeeded);

            core::mem::forget(account_array);
        }
    };
}

/// Control of the handler probes of one case: the same pre-state, with no call. Both handlers
/// take the same eight accounts, so one control per case serves the probes of both.
macro_rules! control_can_succeed {
    ($rule:ident, $case:ident) => {
        #[rule]
        pub fn $rule() {
            let account_array = crate::certora_handler_accounts!(process_deposit);
            let accounts: &[AccountInfo] = &account_array[..];

            let amount = well_formed_deposit::<{ $case }>(accounts);
            clog!(amount);
            cvlr_satisfy!(true);

            core::mem::forget(account_array);
        }
    };
}

control_can_succeed!(rule_control_deposit_can_succeed_with_shares, WITH_SHARES);
control_can_succeed!(rule_control_deposit_can_succeed_empty_vault, EMPTY_VAULT);
control_can_succeed!(
    rule_control_deposit_can_succeed_zero_shares_with_assets,
    ZERO_SHARES_WITH_ASSETS
);

probe_can_succeed!(
    rule_probe_deposit_can_succeed_with_shares_process_deposit,
    process_deposit,
    WITH_SHARES
);
probe_can_succeed!(
    rule_probe_deposit_can_succeed_empty_vault_process_deposit,
    process_deposit,
    EMPTY_VAULT
);
probe_can_succeed!(
    rule_probe_deposit_can_succeed_zero_shares_with_assets_process_deposit,
    process_deposit,
    ZERO_SHARES_WITH_ASSETS
);
probe_can_succeed!(
    rule_probe_deposit_can_succeed_with_shares_process_deposit_exact,
    process_deposit_exact,
    WITH_SHARES
);
probe_can_succeed!(
    rule_probe_deposit_can_succeed_empty_vault_process_deposit_exact,
    process_deposit_exact,
    EMPTY_VAULT
);
probe_can_succeed!(
    rule_probe_deposit_can_succeed_zero_shares_with_assets_process_deposit_exact,
    process_deposit_exact,
    ZERO_SHARES_WITH_ASSETS
);

/// The pre-state of an accounting probe and of its control: a solvent `vault` in case `CASE`
/// and a positive `amount`. Returns `amount`.
#[inline(always)]
fn well_formed_accounting_deposit<const CASE: u8>(vault: &Vault) -> u64 {
    let shares_before = vault.num_shares();
    let assets_before = vault.num_assets();
    cvlr_assume!(vault_solvent(vault));
    let amount: u64 = nondet();
    assume_case::<CASE>(shares_before, assets_before, amount);
    clog!(shares_before, assets_before, amount);
    amount
}

/// Reachability probe (accounting): from the pre-state of
/// `well_formed_accounting_deposit::<$case>`, some execution of `$op` returns `Ok`. No summary
/// and no stand-in is on its path.
macro_rules! probe_accounting_can_succeed {
    ($rule:ident, $op:ident, $case:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault: Vault = nondet();
            let amount = well_formed_accounting_deposit::<{ $case }>(&vault);

            let result = crate::operations::$op(&mut vault, amount);
            let succeeded = result.is_ok();
            clog!(succeeded);
            cvlr_satisfy!(succeeded);
        }
    };
}

/// Control of the accounting probes of one case: the same pre-state, with no call.
macro_rules! control_accounting_can_succeed {
    ($rule:ident, $case:ident) => {
        #[rule]
        pub fn $rule() {
            let vault: Vault = nondet();
            let amount = well_formed_accounting_deposit::<{ $case }>(&vault);
            clog!(amount);
            cvlr_satisfy!(true);
        }
    };
}

control_accounting_can_succeed!(rule_control_accounting_can_succeed_with_shares, WITH_SHARES);
control_accounting_can_succeed!(rule_control_accounting_can_succeed_empty_vault, EMPTY_VAULT);
control_accounting_can_succeed!(
    rule_control_accounting_can_succeed_zero_shares_with_assets,
    ZERO_SHARES_WITH_ASSETS
);

probe_accounting_can_succeed!(
    rule_probe_accounting_can_succeed_with_shares_vault_deposit_assets,
    vault_deposit_assets,
    WITH_SHARES
);
probe_accounting_can_succeed!(
    rule_probe_accounting_can_succeed_empty_vault_vault_deposit_assets,
    vault_deposit_assets,
    EMPTY_VAULT
);
probe_accounting_can_succeed!(
    rule_probe_accounting_can_succeed_zero_shares_with_assets_vault_deposit_assets,
    vault_deposit_assets,
    ZERO_SHARES_WITH_ASSETS
);
probe_accounting_can_succeed!(
    rule_probe_accounting_can_succeed_with_shares_vault_deposit_assets_exact,
    vault_deposit_assets_exact,
    WITH_SHARES
);
probe_accounting_can_succeed!(
    rule_probe_accounting_can_succeed_empty_vault_vault_deposit_assets_exact,
    vault_deposit_assets_exact,
    EMPTY_VAULT
);
probe_accounting_can_succeed!(
    rule_probe_accounting_can_succeed_zero_shares_with_assets_vault_deposit_assets_exact,
    vault_deposit_assets_exact,
    ZERO_SHARES_WITH_ASSETS
);
