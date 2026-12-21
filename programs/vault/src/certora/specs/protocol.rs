//! The rules for the `protocol` component: the properties that two or more
//! components state, each written once and instantiated per handler.
//!
//! Token balances and the mint supply are read through the same stand-ins the
//! program's CPI wrappers call under the `certora` feature
//! (`invariants::token_mocks`), so every statement about a balance is about
//! that model of the SPL Token program.
//!
//! Every rule builds one slice of nondet accounts, hands it to one handler and
//! reads the accounts at the positions that handler reads them
//! (`invariants::accounts`).

use cvlr::mathint::NativeInt;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;
use solana_program::{account_info::AccountInfo, entrypoint::ProgramResult};

use crate::certora::specs::invariants::accounts::{
    deposit, deposit_with_fee, redeem, slash, update_reward,
};
use crate::certora::specs::invariants::{
    mint_supply, token_amount, vault_assets_in, vault_names_assets_account,
    vault_names_assets_mint, vault_names_fee_account, vault_names_shares_mint, vault_shares_in,
    vault_shares_value_in,
};
use crate::processor::{
    process_deposit, process_deposit_exact, process_deposit_with_fee,
    process_deposit_with_fee_exact, process_redeem_shares, process_slash, process_update_reward,
};

// ---------------------------------------------------------------------------
// One way to run each handler from arbitrary inputs.
// ---------------------------------------------------------------------------

/// Runs the handler with an arbitrary amount and returns what it returned,
/// with the amount.
macro_rules! try_handler {
    ($name:ident, $handler:ident) => {
        fn $name<'a>(accs: &[AccountInfo<'a>]) -> (ProgramResult, u64) {
            let amount: u64 = nondet();
            clog!(amount);
            ($handler(accs, amount), amount)
        }
    };
}

try_handler!(try_deposit, process_deposit);
try_handler!(try_deposit_exact, process_deposit_exact);
try_handler!(try_deposit_with_fee, process_deposit_with_fee);
try_handler!(try_deposit_with_fee_exact, process_deposit_with_fee_exact);
try_handler!(try_redeem_shares, process_redeem_shares);
try_handler!(try_slash, process_slash);

/// `process_update_reward` takes no amount; the amount returned is zero.
fn try_update_reward<'a>(accs: &[AccountInfo<'a>]) -> (ProgramResult, u64) {
    (process_update_reward(accs), 0)
}

// ---------------------------------------------------------------------------
// vault_consistent_with_token_accounts
// ---------------------------------------------------------------------------

/// If recorded assets are at most the balance of the vault's asset account and
/// recorded shares equal the share mint's supply before the handler, the same
/// holds after it succeeds. A handler that is not given the share mint
/// (`shares_mint: None`) must leave recorded shares unchanged instead.
macro_rules! vault_consistent_with_token_accounts {
    ($rule:ident, $run:ident, vault: $vault:expr, vault_assets: $vault_assets:expr,
     shares_mint: $shares_mint:expr) => {
        #[rule]
        pub fn $rule() {
            let accs = cvlr_deserialize_nondet_accounts();
            let shares_mint: Option<usize> = $shares_mint;

            let recorded_assets_pre = vault_assets_in(&accs[$vault]);
            let recorded_shares_pre = vault_shares_in(&accs[$vault]);
            let balance_pre = token_amount(&accs[$vault_assets]);
            cvlr_assume!(recorded_assets_pre <= balance_pre);
            if let Some(mint) = shares_mint {
                cvlr_assume!(recorded_shares_pre == mint_supply(&accs[mint]));
            }
            clog!(recorded_assets_pre, balance_pre, recorded_shares_pre);

            $run(&accs).0.unwrap();

            let recorded_assets_post = vault_assets_in(&accs[$vault]);
            let recorded_shares_post = vault_shares_in(&accs[$vault]);
            let balance_post = token_amount(&accs[$vault_assets]);
            clog!(recorded_assets_post, balance_post, recorded_shares_post);

            cvlr_assert!(recorded_assets_post <= balance_post);
            if let Some(mint) = shares_mint {
                let supply_post = mint_supply(&accs[mint]);
                clog!(supply_post);
                cvlr_assert!(recorded_shares_post == supply_post);
            } else {
                cvlr_assert!(recorded_shares_post == recorded_shares_pre);
            }
        }
    };
}

vault_consistent_with_token_accounts!(
    vault_consistent_with_token_accounts_process_deposit, try_deposit,
    vault: deposit::VAULT, vault_assets: deposit::VAULT_ASSETS,
    shares_mint: Some(deposit::SHARES_MINT)
);
vault_consistent_with_token_accounts!(
    vault_consistent_with_token_accounts_process_deposit_exact, try_deposit_exact,
    vault: deposit::VAULT, vault_assets: deposit::VAULT_ASSETS,
    shares_mint: Some(deposit::SHARES_MINT)
);
vault_consistent_with_token_accounts!(
    vault_consistent_with_token_accounts_process_deposit_with_fee, try_deposit_with_fee,
    vault: deposit_with_fee::VAULT, vault_assets: deposit_with_fee::VAULT_ASSETS,
    shares_mint: Some(deposit_with_fee::SHARES_MINT)
);
vault_consistent_with_token_accounts!(
    vault_consistent_with_token_accounts_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    vault: deposit_with_fee::VAULT, vault_assets: deposit_with_fee::VAULT_ASSETS,
    shares_mint: Some(deposit_with_fee::SHARES_MINT)
);
vault_consistent_with_token_accounts!(
    vault_consistent_with_token_accounts_process_redeem_shares, try_redeem_shares,
    vault: redeem::VAULT, vault_assets: redeem::VAULT_ASSETS,
    shares_mint: Some(redeem::SHARES_MINT)
);
vault_consistent_with_token_accounts!(
    vault_consistent_with_token_accounts_process_update_reward, try_update_reward,
    vault: update_reward::VAULT, vault_assets: update_reward::VAULT_ASSETS,
    shares_mint: None
);
vault_consistent_with_token_accounts!(
    vault_consistent_with_token_accounts_process_slash, try_slash,
    vault: slash::VAULT, vault_assets: slash::VAULT_ASSETS,
    shares_mint: None
);

// ---------------------------------------------------------------------------
// no_dilution_except_slash
// ---------------------------------------------------------------------------

/// A handler that succeeds does not lower the ratio of recorded assets to
/// recorded shares: `assets_before * shares_after <= assets_after * shares_before`.
/// Every handler reads the vault at position 0.
macro_rules! no_dilution_except_slash {
    ($rule:ident, $run:ident) => {
        #[rule]
        pub fn $rule() {
            let accs = cvlr_deserialize_nondet_accounts();
            let assets_pre = NativeInt::from(vault_assets_in(&accs[0]));
            let shares_pre = NativeInt::from(vault_shares_in(&accs[0]));

            $run(&accs).0.unwrap();

            let assets_post = NativeInt::from(vault_assets_in(&accs[0]));
            let shares_post = NativeInt::from(vault_shares_in(&accs[0]));
            clog!(assets_pre, shares_pre, assets_post, shares_post);

            cvlr_assert!(assets_pre * shares_post <= assets_post * shares_pre);
        }
    };
}

no_dilution_except_slash!(no_dilution_except_slash_process_deposit, try_deposit);
no_dilution_except_slash!(no_dilution_except_slash_process_deposit_exact, try_deposit_exact);
no_dilution_except_slash!(no_dilution_except_slash_process_deposit_with_fee, try_deposit_with_fee);
no_dilution_except_slash!(
    no_dilution_except_slash_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact
);
no_dilution_except_slash!(no_dilution_except_slash_process_redeem_shares, try_redeem_shares);
no_dilution_except_slash!(no_dilution_except_slash_process_update_reward, try_update_reward);

// ---------------------------------------------------------------------------
// Success implies a condition on the accounts the handler was given.
// ---------------------------------------------------------------------------

/// The handler succeeds only if `$condition` held of the accounts it was given.
/// The condition is evaluated before the call, on the accounts as passed.
macro_rules! succeeds_only_if {
    ($rule:ident, $run:ident, |$accs:ident| $condition:expr) => {
        #[rule]
        pub fn $rule() {
            let $accs = cvlr_deserialize_nondet_accounts();
            let condition: bool = $condition;

            $run(&$accs).0.unwrap();

            clog!(condition);
            cvlr_assert!(condition);
        }
    };
}

// -- accounts_match_vault_record: each account given in a role the vault records is the one
//    the vault names. One rule per handler and role, so a failure names the role.

succeeds_only_if!(accounts_match_vault_record_assets_account_process_deposit, try_deposit,
    |accs| vault_names_assets_account(&accs[deposit::VAULT], accs[deposit::VAULT_ASSETS].key));
succeeds_only_if!(accounts_match_vault_record_assets_mint_process_deposit, try_deposit,
    |accs| vault_names_assets_mint(&accs[deposit::VAULT], accs[deposit::ASSETS_MINT].key));
succeeds_only_if!(accounts_match_vault_record_shares_mint_process_deposit, try_deposit,
    |accs| vault_names_shares_mint(&accs[deposit::VAULT], accs[deposit::SHARES_MINT].key));

succeeds_only_if!(accounts_match_vault_record_assets_account_process_deposit_exact,
    try_deposit_exact,
    |accs| vault_names_assets_account(&accs[deposit::VAULT], accs[deposit::VAULT_ASSETS].key));
succeeds_only_if!(accounts_match_vault_record_assets_mint_process_deposit_exact,
    try_deposit_exact,
    |accs| vault_names_assets_mint(&accs[deposit::VAULT], accs[deposit::ASSETS_MINT].key));
succeeds_only_if!(accounts_match_vault_record_shares_mint_process_deposit_exact,
    try_deposit_exact,
    |accs| vault_names_shares_mint(&accs[deposit::VAULT], accs[deposit::SHARES_MINT].key));

succeeds_only_if!(accounts_match_vault_record_assets_account_process_deposit_with_fee,
    try_deposit_with_fee,
    |accs| vault_names_assets_account(
        &accs[deposit_with_fee::VAULT], accs[deposit_with_fee::VAULT_ASSETS].key));
succeeds_only_if!(accounts_match_vault_record_assets_mint_process_deposit_with_fee,
    try_deposit_with_fee,
    |accs| vault_names_assets_mint(
        &accs[deposit_with_fee::VAULT], accs[deposit_with_fee::ASSETS_MINT].key));
succeeds_only_if!(accounts_match_vault_record_shares_mint_process_deposit_with_fee,
    try_deposit_with_fee,
    |accs| vault_names_shares_mint(
        &accs[deposit_with_fee::VAULT], accs[deposit_with_fee::SHARES_MINT].key));
succeeds_only_if!(accounts_match_vault_record_fee_account_process_deposit_with_fee,
    try_deposit_with_fee,
    |accs| vault_names_fee_account(
        &accs[deposit_with_fee::VAULT], accs[deposit_with_fee::FEE_ACCOUNT].key));

succeeds_only_if!(accounts_match_vault_record_assets_account_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    |accs| vault_names_assets_account(
        &accs[deposit_with_fee::VAULT], accs[deposit_with_fee::VAULT_ASSETS].key));
succeeds_only_if!(accounts_match_vault_record_assets_mint_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    |accs| vault_names_assets_mint(
        &accs[deposit_with_fee::VAULT], accs[deposit_with_fee::ASSETS_MINT].key));
succeeds_only_if!(accounts_match_vault_record_shares_mint_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    |accs| vault_names_shares_mint(
        &accs[deposit_with_fee::VAULT], accs[deposit_with_fee::SHARES_MINT].key));
succeeds_only_if!(accounts_match_vault_record_fee_account_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    |accs| vault_names_fee_account(
        &accs[deposit_with_fee::VAULT], accs[deposit_with_fee::FEE_ACCOUNT].key));

succeeds_only_if!(accounts_match_vault_record_assets_account_process_redeem_shares,
    try_redeem_shares,
    |accs| vault_names_assets_account(&accs[redeem::VAULT], accs[redeem::VAULT_ASSETS].key));
succeeds_only_if!(accounts_match_vault_record_assets_mint_process_redeem_shares,
    try_redeem_shares,
    |accs| vault_names_assets_mint(&accs[redeem::VAULT], accs[redeem::ASSETS_MINT].key));
succeeds_only_if!(accounts_match_vault_record_shares_mint_process_redeem_shares,
    try_redeem_shares,
    |accs| vault_names_shares_mint(&accs[redeem::VAULT], accs[redeem::SHARES_MINT].key));

succeeds_only_if!(accounts_match_vault_record_assets_account_process_update_reward,
    try_update_reward,
    |accs| vault_names_assets_account(
        &accs[update_reward::VAULT], accs[update_reward::VAULT_ASSETS].key));

succeeds_only_if!(accounts_match_vault_record_assets_account_process_slash, try_slash,
    |accs| vault_names_assets_account(&accs[slash::VAULT], accs[slash::VAULT_ASSETS].key));
succeeds_only_if!(accounts_match_vault_record_assets_mint_process_slash, try_slash,
    |accs| vault_names_assets_mint(&accs[slash::VAULT], accs[slash::ASSETS_MINT].key));

// -- user_operations_require_signature: the authority account signed.

succeeds_only_if!(user_operations_require_signature_process_deposit, try_deposit,
    |accs| accs[deposit::AUTHORITY].is_signer);
succeeds_only_if!(user_operations_require_signature_process_deposit_exact, try_deposit_exact,
    |accs| accs[deposit::AUTHORITY].is_signer);
succeeds_only_if!(user_operations_require_signature_process_deposit_with_fee,
    try_deposit_with_fee,
    |accs| accs[deposit_with_fee::AUTHORITY].is_signer);
succeeds_only_if!(user_operations_require_signature_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    |accs| accs[deposit_with_fee::AUTHORITY].is_signer);
succeeds_only_if!(user_operations_require_signature_process_redeem_shares, try_redeem_shares,
    |accs| accs[redeem::AUTHORITY].is_signer);

// -- vault_account_owned_by_program: the vault account read is owned by this program.
//    Every handler reads the vault at position 0.

succeeds_only_if!(vault_account_owned_by_program_process_deposit, try_deposit,
    |accs| accs[0].owner == &crate::ID);
succeeds_only_if!(vault_account_owned_by_program_process_deposit_exact, try_deposit_exact,
    |accs| accs[0].owner == &crate::ID);
succeeds_only_if!(vault_account_owned_by_program_process_deposit_with_fee, try_deposit_with_fee,
    |accs| accs[0].owner == &crate::ID);
succeeds_only_if!(vault_account_owned_by_program_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    |accs| accs[0].owner == &crate::ID);
succeeds_only_if!(vault_account_owned_by_program_process_redeem_shares, try_redeem_shares,
    |accs| accs[0].owner == &crate::ID);
succeeds_only_if!(vault_account_owned_by_program_process_update_reward, try_update_reward,
    |accs| accs[0].owner == &crate::ID);
succeeds_only_if!(vault_account_owned_by_program_process_slash, try_slash,
    |accs| accs[0].owner == &crate::ID);

// -- token_cpi_targets_spl_token_program: the token program account is the SPL Token program.

succeeds_only_if!(token_cpi_targets_spl_token_program_process_deposit, try_deposit,
    |accs| accs[deposit::TOKEN_PROGRAM].key == &spl_token::ID);
succeeds_only_if!(token_cpi_targets_spl_token_program_process_deposit_exact, try_deposit_exact,
    |accs| accs[deposit::TOKEN_PROGRAM].key == &spl_token::ID);
succeeds_only_if!(token_cpi_targets_spl_token_program_process_deposit_with_fee,
    try_deposit_with_fee,
    |accs| accs[deposit_with_fee::TOKEN_PROGRAM].key == &spl_token::ID);
succeeds_only_if!(token_cpi_targets_spl_token_program_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    |accs| accs[deposit_with_fee::TOKEN_PROGRAM].key == &spl_token::ID);
succeeds_only_if!(token_cpi_targets_spl_token_program_process_redeem_shares, try_redeem_shares,
    |accs| accs[redeem::TOKEN_PROGRAM].key == &spl_token::ID);
succeeds_only_if!(token_cpi_targets_spl_token_program_process_slash, try_slash,
    |accs| accs[slash::TOKEN_PROGRAM].key == &spl_token::ID);

// -- vault_asset_account_not_usable_as_user_account: the caller's asset account is not the
//    vault's asset account.

succeeds_only_if!(vault_asset_account_not_usable_as_user_account_process_deposit, try_deposit,
    |accs| accs[deposit::USER_ASSETS].key != accs[deposit::VAULT_ASSETS].key);
succeeds_only_if!(vault_asset_account_not_usable_as_user_account_process_deposit_exact,
    try_deposit_exact,
    |accs| accs[deposit::USER_ASSETS].key != accs[deposit::VAULT_ASSETS].key);
succeeds_only_if!(vault_asset_account_not_usable_as_user_account_process_deposit_with_fee,
    try_deposit_with_fee,
    |accs| accs[deposit_with_fee::USER_ASSETS].key != accs[deposit_with_fee::VAULT_ASSETS].key);
succeeds_only_if!(vault_asset_account_not_usable_as_user_account_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    |accs| accs[deposit_with_fee::USER_ASSETS].key != accs[deposit_with_fee::VAULT_ASSETS].key);
succeeds_only_if!(vault_asset_account_not_usable_as_user_account_process_redeem_shares,
    try_redeem_shares,
    |accs| accs[redeem::USER_ASSETS].key != accs[redeem::VAULT_ASSETS].key);

// ---------------------------------------------------------------------------
// depositor_rounding_loss_at_most_one_atom
// ---------------------------------------------------------------------------

/// After a successful deposit, the shares that arrived in the depositor's share
/// account are redeemable, at the vault's ratio right after the deposit
/// (`Vault::convert_shares_to_assets` on the post-state), for at least the
/// assets that arrived in the vault's asset account less one atom. The one atom
/// is the bound the README states for the exact deposit.
macro_rules! depositor_rounding_loss_at_most_one_atom {
    ($rule:ident, $run:ident, vault: $vault:expr, vault_assets: $vault_assets:expr,
     user_shares: $user_shares:expr) => {
        #[rule]
        pub fn $rule() {
            let accs = cvlr_deserialize_nondet_accounts();
            let balance_pre = token_amount(&accs[$vault_assets]);
            let user_shares_pre = token_amount(&accs[$user_shares]);

            $run(&accs).0.unwrap();

            let balance_post = token_amount(&accs[$vault_assets]);
            let user_shares_post = token_amount(&accs[$user_shares]);
            cvlr_assert!(balance_post >= balance_pre);
            cvlr_assert!(user_shares_post >= user_shares_pre);
            let credited = balance_post - balance_pre;
            let received = user_shares_post - user_shares_pre;
            let value = vault_shares_value_in(&accs[$vault], received).unwrap();
            clog!(credited, received, value);
            clog!(vault_assets_in(&accs[$vault]), vault_shares_in(&accs[$vault]));

            cvlr_assert!(NativeInt::from(value) + NativeInt::from(1u64) >= NativeInt::from(credited));
        }
    };
}

depositor_rounding_loss_at_most_one_atom!(
    depositor_rounding_loss_at_most_one_atom_process_deposit, try_deposit,
    vault: deposit::VAULT, vault_assets: deposit::VAULT_ASSETS,
    user_shares: deposit::USER_SHARES
);
depositor_rounding_loss_at_most_one_atom!(
    depositor_rounding_loss_at_most_one_atom_process_deposit_exact, try_deposit_exact,
    vault: deposit::VAULT, vault_assets: deposit::VAULT_ASSETS,
    user_shares: deposit::USER_SHARES
);
depositor_rounding_loss_at_most_one_atom!(
    depositor_rounding_loss_at_most_one_atom_process_deposit_with_fee, try_deposit_with_fee,
    vault: deposit_with_fee::VAULT, vault_assets: deposit_with_fee::VAULT_ASSETS,
    user_shares: deposit_with_fee::USER_SHARES
);
depositor_rounding_loss_at_most_one_atom!(
    depositor_rounding_loss_at_most_one_atom_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    vault: deposit_with_fee::VAULT, vault_assets: deposit_with_fee::VAULT_ASSETS,
    user_shares: deposit_with_fee::USER_SHARES
);

// ---------------------------------------------------------------------------
// deposit_possible_with_no_shares_outstanding
// ---------------------------------------------------------------------------

/// The state the property is about can be produced: a reward sync on a vault
/// with no shares and no recorded assets can leave it with recorded assets and
/// still no shares.
#[rule]
pub fn deposit_possible_with_no_shares_outstanding_state_reached_by_reward_sync() {
    let accs = cvlr_deserialize_nondet_accounts();
    cvlr_assume!(vault_shares_in(&accs[update_reward::VAULT]) == 0);
    cvlr_assume!(vault_assets_in(&accs[update_reward::VAULT]) == 0);

    process_update_reward(&accs).unwrap();

    let shares_post = vault_shares_in(&accs[update_reward::VAULT]);
    let assets_post = vault_assets_in(&accs[update_reward::VAULT]);
    clog!(shares_post, assets_post);
    cvlr_satisfy!(shares_post == 0 && assets_post > 0);
}

/// Three probes per deposit handler, on a vault with no shares outstanding and
/// a positive deposit:
///
/// * `$empty`: recorded assets are zero too (a new vault). The deposit can
///   succeed.
/// * `$synced`: recorded assets are positive (the state the rule above
///   reaches). The deposit can succeed.
/// * `$control`: the assumptions of `$synced` with no call, so that an
///   unreachable `$synced` is evidence about the handler and not about the
///   assumptions.
macro_rules! deposit_possible_with_no_shares_outstanding {
    ($empty:ident, $synced:ident, $control:ident, $run:ident) => {
        #[rule]
        pub fn $empty() {
            let accs = cvlr_deserialize_nondet_accounts();
            cvlr_assume!(vault_shares_in(&accs[0]) == 0);
            cvlr_assume!(vault_assets_in(&accs[0]) == 0);

            let (result, amount) = $run(&accs);
            cvlr_satisfy!(amount > 0 && result.is_ok());
        }

        #[rule]
        pub fn $synced() {
            let accs = cvlr_deserialize_nondet_accounts();
            cvlr_assume!(vault_shares_in(&accs[0]) == 0);
            cvlr_assume!(vault_assets_in(&accs[0]) > 0);

            let (result, amount) = $run(&accs);
            cvlr_satisfy!(amount > 0 && result.is_ok());
        }

        #[rule]
        pub fn $control() {
            let accs = cvlr_deserialize_nondet_accounts();
            cvlr_assume!(vault_shares_in(&accs[0]) == 0);
            cvlr_assume!(vault_assets_in(&accs[0]) > 0);
            let amount: u64 = nondet();

            cvlr_satisfy!(amount > 0);
        }
    };
}

deposit_possible_with_no_shares_outstanding!(
    deposit_possible_with_no_shares_outstanding_empty_process_deposit,
    deposit_possible_with_no_shares_outstanding_synced_process_deposit,
    deposit_possible_with_no_shares_outstanding_control_process_deposit,
    try_deposit
);
deposit_possible_with_no_shares_outstanding!(
    deposit_possible_with_no_shares_outstanding_empty_process_deposit_exact,
    deposit_possible_with_no_shares_outstanding_synced_process_deposit_exact,
    deposit_possible_with_no_shares_outstanding_control_process_deposit_exact,
    try_deposit_exact
);
deposit_possible_with_no_shares_outstanding!(
    deposit_possible_with_no_shares_outstanding_empty_process_deposit_with_fee,
    deposit_possible_with_no_shares_outstanding_synced_process_deposit_with_fee,
    deposit_possible_with_no_shares_outstanding_control_process_deposit_with_fee,
    try_deposit_with_fee
);
deposit_possible_with_no_shares_outstanding!(
    deposit_possible_with_no_shares_outstanding_empty_process_deposit_with_fee_exact,
    deposit_possible_with_no_shares_outstanding_synced_process_deposit_with_fee_exact,
    deposit_possible_with_no_shares_outstanding_control_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact
);

// ---------------------------------------------------------------------------
// deposit_never_takes_more_than_offered
// ---------------------------------------------------------------------------

/// After a successful deposit, what left the depositor's asset account, to the
/// vault and to the fee account together, is at most the amount passed to the
/// instruction.
macro_rules! deposit_never_takes_more_than_offered {
    ($rule:ident, $run:ident, user_assets: $user_assets:expr) => {
        #[rule]
        pub fn $rule() {
            let accs = cvlr_deserialize_nondet_accounts();
            let user_assets_pre = NativeInt::from(token_amount(&accs[$user_assets]));

            let (result, amount) = $run(&accs);
            result.unwrap();

            let user_assets_post = NativeInt::from(token_amount(&accs[$user_assets]));
            clog!(amount, user_assets_pre, user_assets_post);

            cvlr_assert!(user_assets_post + NativeInt::from(amount) >= user_assets_pre);
        }
    };
}

deposit_never_takes_more_than_offered!(
    deposit_never_takes_more_than_offered_process_deposit, try_deposit,
    user_assets: deposit::USER_ASSETS
);
deposit_never_takes_more_than_offered!(
    deposit_never_takes_more_than_offered_process_deposit_exact, try_deposit_exact,
    user_assets: deposit::USER_ASSETS
);
deposit_never_takes_more_than_offered!(
    deposit_never_takes_more_than_offered_process_deposit_with_fee, try_deposit_with_fee,
    user_assets: deposit_with_fee::USER_ASSETS
);
deposit_never_takes_more_than_offered!(
    deposit_never_takes_more_than_offered_process_deposit_with_fee_exact,
    try_deposit_with_fee_exact,
    user_assets: deposit_with_fee::USER_ASSETS
);
