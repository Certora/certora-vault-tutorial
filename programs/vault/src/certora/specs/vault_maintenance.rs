//! The rules for the `vault_maintenance` component: `process_update_reward` and
//! `process_slash`, and the deposit / update-reward / redeem sequence.
//!
//! Every handler-level rule has the "success implies" shape: exactly the accounts the handler
//! takes, on the heap (`crate::certora_handler_accounts!`, one nondeterministic account per
//! position: 2 for `process_update_reward`, 6 for `process_slash`, 8 for `process_deposit`
//! and `process_redeem_shares`), the pre-state read from the vault account's bytes in place
//! (`invariants::support::vault_of`), the program's own handler
//! `crate::processor::process_*` called and `.unwrap()`ed, the post-state read the same way.
//! In the verified build the program's `require*!` guards panic, and a path that panics or
//! returns `Err` is pruned, as the runtime reverts it. Token balances are read with the
//! cvlr-solana accessor the CPI stand-ins (`invariants::cpi`) write through. The two
//! reachability probes have the same shape and end in `cvlr_satisfy!` instead of an assertion.
//!
//! What is assumed about the pre-state:
//! * nothing, by every rule of `process_update_reward` and `process_slash`, by the rules on
//!   `crate::operations::vault_process_slash`, and by
//!   `rule_jit_reward_booked_after_deposit_was_held_before_it`;
//! * the proved shared invariant `vault_solvent` and, as the property's own text says, a vault
//!   with outstanding shares, by `rule_jit_deposit_cannot_capture_reward_accounting`;
//! * one pinned state that satisfies both, by the two pinned rules of the sequence (recorded
//!   shares 8, recorded assets 10 and 80 tokens in the vault assets account, for the
//!   reachability probe; recorded shares 11 and recorded assets 84, the state that probe
//!   reaches, for the redemption rule).
//!
//! Sums in assertions are computed over `NativeInt`: the crate is built with
//! `overflow-checks = true`, so a `u64` sum or difference in a rule would panic, and so prune,
//! exactly the executions an "exactly `amount`" assertion has to see.

use cvlr::mathint::NativeInt;
use cvlr::nondet::havoc::alloc_mut_ref_havoced;
use cvlr::prelude::*;
use cvlr_solana::token::spl_token_account_get_amount;
use solana_program::account_info::AccountInfo;

use crate::certora::specs::invariants::support::vault_of;
use crate::certora::specs::invariants::vault_solvent;
use crate::state::Vault;

// ---------------------------------------------------------------------------------------------
// Property `update_reward_books_the_vault_balance`
//
// Accounts of `process_update_reward`: 0 vault, 1 vault assets account.
// ---------------------------------------------------------------------------------------------

/// After a successful `process_update_reward` the vault's recorded assets equal the balance
/// of the vault assets account it was given (account 1).
#[rule]
pub fn rule_update_reward_assets_equal_vault_assets_account_balance() {
    let account_array = crate::certora_handler_accounts!(process_update_reward);
    let accounts: &[AccountInfo] = &account_array[..];

    let pre_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    let pre_balance: u64 = spl_token_account_get_amount(&accounts[1]);
    clog!(pre_assets, pre_balance);

    crate::processor::process_update_reward(accounts).unwrap();

    let post_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    let post_balance: u64 = spl_token_account_get_amount(&accounts[1]);
    clog!(post_assets, post_balance);
    cvlr_assert!(post_assets == post_balance);

    core::mem::forget(account_array);
}

/// After a successful `process_update_reward` the vault's recorded assets are never lower
/// than before the call.
#[rule]
pub fn rule_update_reward_assets_not_lower() {
    let account_array = crate::certora_handler_accounts!(process_update_reward);
    let accounts: &[AccountInfo] = &account_array[..];

    let pre_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    clog!(pre_assets);

    crate::processor::process_update_reward(accounts).unwrap();

    let post_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    clog!(post_assets);
    cvlr_assert!(post_assets >= pre_assets);

    core::mem::forget(account_array);
}

/// A successful `process_update_reward` leaves the vault's recorded shares unchanged.
#[rule]
pub fn rule_update_reward_shares_unchanged() {
    let account_array = crate::certora_handler_accounts!(process_update_reward);
    let accounts: &[AccountInfo] = &account_array[..];

    let pre_shares: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_shares()
    };
    clog!(pre_shares);

    crate::processor::process_update_reward(accounts).unwrap();

    let post_shares: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_shares()
    };
    clog!(post_shares);
    cvlr_assert!(post_shares == pre_shares);

    core::mem::forget(account_array);
}

// ---------------------------------------------------------------------------------------------
// Property `reward_not_capturable_by_just_in_time_deposit` (attack vector, spans a sequence)
//
// The two rules that state the property (`rule_jit_deposit_cannot_capture_reward_accounting`
// on the program's accounting functions, and
// `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` on the redemption
// handler) are written in the "the attack cannot occur" direction: VERIFIED when the
// redemption of the shares just minted pays out no more than the deposit took, VIOLATED when
// the sequence can extract value.
//
// Between them stand the handler-level rules of the first two steps, in which the vault
// assets account exists with its own token balance BEFORE the deposit and nothing but the
// handlers moves it.
// ---------------------------------------------------------------------------------------------

/// The sequence on the program's accounting functions, on one arbitrary `Vault` in place:
/// `crate::operations::vault_deposit_assets`, then `crate::operations::vault_update_reward`
/// with an arbitrary new balance of the vault assets account, then
/// `crate::operations::vault_redeem_shares` of exactly the shares the deposit minted. The
/// redemption must pay out no more assets than the deposit took.
///
/// Assumes `vault_solvent` (proved by the seven `rule_vault_solvent_process_*` step rules of
/// `invariant_rules.rs`) and outstanding shares (the property's own precondition). The new
/// balance is unconstrained: `vault_update_reward` itself refuses one below the recorded
/// assets, and that path is pruned by `.unwrap()`.
#[rule]
pub fn rule_jit_deposit_cannot_capture_reward_accounting() {
    let vault: &mut Vault = alloc_mut_ref_havoced();

    let pre_shares: u64 = vault.num_shares();
    let pre_assets: u64 = vault.num_assets();
    cvlr_assume!(vault_solvent(vault));
    cvlr_assume!(pre_shares > 0);

    let deposit_amount: u64 = nondet();
    let new_vault_assets_account_balance: u64 = nondet();
    clog!(pre_shares, pre_assets, deposit_amount, new_vault_assets_account_balance);

    let deposit = crate::operations::vault_deposit_assets(vault, deposit_amount).unwrap();
    let deposit_took: u64 = deposit.assets_to_vault;
    let shares_minted: u64 = deposit.shares_to_user;
    let shares_after_deposit: u64 = vault.num_shares();
    let assets_after_deposit: u64 = vault.num_assets();
    clog!(deposit_took, shares_minted, shares_after_deposit, assets_after_deposit);

    crate::operations::vault_update_reward(vault, new_vault_assets_account_balance).unwrap();
    let assets_after_reward: u64 = vault.num_assets();
    clog!(assets_after_reward);

    let redeem = crate::operations::vault_redeem_shares(vault, shares_minted).unwrap();
    let redeem_paid: u64 = redeem.assets_to_user;
    let shares_after_redeem: u64 = vault.num_shares();
    let assets_after_redeem: u64 = vault.num_assets();
    clog!(redeem_paid, shares_after_redeem, assets_after_redeem);

    cvlr_assert!(redeem_paid <= deposit_took);
}

// The handler-level rules of the sequence.
//
// One rule that calls all three handlers (`crate::processor::process_deposit`,
// `crate::processor::process_update_reward`, `crate::processor::process_redeem_shares`, the
// redemption on a second boxed array of `AccountInfo::clone`s of the same eight accounts with
// the two user token accounts exchanged) timed out at the 60-minute job limit, pinned to
// recorded shares 8, recorded assets 10 and a deposit of 4, and is not in the module (the
// commentary has the job and the text). The sequence is therefore split at the state the
// first two handlers leave:
//
// * `rule_jit_reward_booked_after_deposit_was_held_before_it`: on the handlers, for every
//   pre-state, what `process_update_reward` books right after a `process_deposit` is the
//   balance the vault assets account held BEFORE the deposit, plus the deposit. So the
//   reward the booking adds was in the account before the deposit.
// * `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` (a `satisfy` rule): from
//   recorded shares 8, recorded assets 10 and 80 tokens in the vault assets account (70 of
//   them not booked), `process_deposit(4)` and `process_update_reward` succeed and leave
//   recorded shares 11 and recorded assets 84, the depositor having paid exactly 4.
// * `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned`: from recorded
//   shares 11 and recorded assets 84, `process_redeem_shares` of the 3 shares the deposit
//   minted must pay the redeemer no more than the 4 the deposit took.
//
// Accounts of `process_deposit`: 0 vault, 1 vault assets account, 2 assets mint, 3 shares
// mint, 4 user assets account, 5 authority, 6 user shares account, 7 token program.
// `process_update_reward` is given the same array and reads accounts 0 and 1 only.
// Accounts of `process_redeem_shares`: 0 vault, 1 vault assets account, 2 assets mint,
// 3 shares mint, 4 user shares account, 5 authority, 6 user assets account, 7 token program.

/// What `crate::processor::process_update_reward` books right after a
/// `crate::processor::process_deposit` on the same accounts is exactly the token balance the
/// vault assets account (account 1) held BEFORE the deposit, plus the deposit: after both
/// succeed, the vault's recorded assets equal that balance plus `deposit_amount`. The deposit
/// neither reads nor books what was already in the account, and the booking then books all of
/// it; with nothing else moving the balance, any reward the booking adds was in the account
/// before the deposit was made.
///
/// No assumption about the pre-state. Two cases are outside the assertion, each decided by a
/// value the rule reads:
/// * the depositor's assets account (account 4) has the key of the vault assets account
///   (account 1): the transfer stand-in then moves nothing (the `deposits` component's
///   finding); a successful `process_redeem_shares` into that account is refused by its
///   `SelfTransfer` guard, so the case is not part of the sequence;
/// * the recorded shares are unchanged by the deposit: a deposit of the program always mints
///   at least one share (`Vault::mint_shares` requires a non-zero amount), so this is only
///   the model's spurious success of `process_deposit`, which changes nothing (see the
///   comment at property `slash_removes_exactly_the_amount`).
#[rule]
pub fn rule_jit_reward_booked_after_deposit_was_held_before_it() {
    let account_array = crate::certora_handler_accounts!(process_deposit);
    let accounts: &[AccountInfo] = &account_array[..];

    let (pre_shares, pre_assets): (u64, u64) = {
        let vault = vault_of(&accounts[0]);
        (vault.num_shares(), vault.num_assets())
    };
    let depositor_account_is_vault_assets_account: bool = accounts[4].key == accounts[1].key;
    let pre_vault_assets_account_balance: u64 = spl_token_account_get_amount(&accounts[1]);
    let deposit_amount: u64 = nondet();
    clog!(pre_shares, pre_assets, deposit_amount);
    clog!(depositor_account_is_vault_assets_account, pre_vault_assets_account_balance);

    crate::processor::process_deposit(accounts, deposit_amount).unwrap();

    let shares_after_deposit: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_shares()
    };
    clog!(shares_after_deposit);

    crate::processor::process_update_reward(accounts).unwrap();

    let assets_after_reward: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    clog!(assets_after_reward);
    if !depositor_account_is_vault_assets_account && shares_after_deposit != pre_shares {
        cvlr_assert!(
            NativeInt::from(assets_after_reward)
                == NativeInt::from(pre_vault_assets_account_balance)
                    + NativeInt::from(deposit_amount)
        );
    }

    core::mem::forget(account_array);
}

/// Reachability of the state the attack redeems from (a `satisfy` rule: it shows ONE
/// execution). Pre-state: recorded shares 8, recorded assets 10 (a solvent vault with
/// outstanding shares), and 80 tokens in the vault assets account (account 1), so a reward of
/// 70 is in the account and not booked BEFORE the deposit. Some execution of
/// `crate::processor::process_deposit(4)` followed by
/// `crate::processor::process_update_reward`, with a depositor's assets account (account 4)
/// that is not the vault assets account, succeeds and leaves recorded shares 11 (3 minted),
/// recorded assets 84, and the depositor's assets account lower by exactly the 4 deposited.
/// The model's spurious success of `process_deposit` mints nothing, so it cannot be this
/// witness.
#[rule]
pub fn rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit() {
    let account_array = crate::certora_handler_accounts!(process_deposit);
    let accounts: &[AccountInfo] = &account_array[..];

    let (pre_shares, pre_assets): (u64, u64) = {
        let vault = vault_of(&accounts[0]);
        (vault.num_shares(), vault.num_assets())
    };
    cvlr_assume!(pre_shares == 8);
    cvlr_assume!(pre_assets == 10);
    let depositor_account_is_vault_assets_account: bool = accounts[4].key == accounts[1].key;
    let pre_vault_assets_account_balance: u64 = spl_token_account_get_amount(&accounts[1]);
    cvlr_assume!(pre_vault_assets_account_balance == 80);
    let pre_user_assets_balance: u64 = spl_token_account_get_amount(&accounts[4]);
    let deposit_amount: u64 = 4;
    clog!(pre_shares, pre_assets, deposit_amount);
    clog!(depositor_account_is_vault_assets_account, pre_vault_assets_account_balance);
    clog!(pre_user_assets_balance);

    crate::processor::process_deposit(accounts, deposit_amount).unwrap();
    crate::processor::process_update_reward(accounts).unwrap();

    let (shares_after_reward, assets_after_reward): (u64, u64) = {
        let vault = vault_of(&accounts[0]);
        (vault.num_shares(), vault.num_assets())
    };
    let post_user_assets_balance: u64 = spl_token_account_get_amount(&accounts[4]);
    clog!(shares_after_reward, assets_after_reward, post_user_assets_balance);
    let reached: bool = !depositor_account_is_vault_assets_account
        && shares_after_reward == 11
        && assets_after_reward == 84
        && NativeInt::from(post_user_assets_balance) + NativeInt::from(deposit_amount)
            == NativeInt::from(pre_user_assets_balance);
    clog!(reached);
    cvlr_satisfy!(reached);

    core::mem::forget(account_array);
}

/// The last step of the sequence on its handler, from the recorded state the first two steps
/// reach (`rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit`: recorded shares 11,
/// recorded assets 84, after a deposit that took 4 and minted 3 shares). A successful
/// `crate::processor::process_redeem_shares` of those 3 shares must leave the redeemer's
/// assets account (account 6) with no more than its balance before the call plus the 4 the
/// deposit took.
///
/// Assumes exactly that recorded state (it satisfies `vault_solvent` and has outstanding
/// shares). Every account, key and token balance is free. That the accounts are the ones the
/// first two steps ran on is not expressed: this rule and the reachability rule share the
/// recorded state, not an execution.
#[rule]
pub fn rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned() {
    let account_array = crate::certora_handler_accounts!(process_redeem_shares);
    let accounts: &[AccountInfo] = &account_array[..];

    let (pre_shares, pre_assets): (u64, u64) = {
        let vault = vault_of(&accounts[0]);
        (vault.num_shares(), vault.num_assets())
    };
    cvlr_assume!(pre_shares == 11);
    cvlr_assume!(pre_assets == 84);
    let deposit_took: u64 = 4;
    let shares_minted: u64 = 3;
    let pre_user_assets_balance: u64 = spl_token_account_get_amount(&accounts[6]);
    clog!(pre_shares, pre_assets, deposit_took, shares_minted, pre_user_assets_balance);

    crate::processor::process_redeem_shares(accounts, shares_minted).unwrap();

    let (post_shares, post_assets): (u64, u64) = {
        let vault = vault_of(&accounts[0]);
        (vault.num_shares(), vault.num_assets())
    };
    let post_user_assets_balance: u64 = spl_token_account_get_amount(&accounts[6]);
    clog!(post_shares, post_assets, post_user_assets_balance);
    cvlr_assert!(
        NativeInt::from(post_user_assets_balance)
            <= NativeInt::from(pre_user_assets_balance) + NativeInt::from(deposit_took)
    );

    core::mem::forget(account_array);
}

// ---------------------------------------------------------------------------------------------
// Property `slash_only_by_slash_admin`
//
// Accounts of `process_slash`: 0 vault, 1 vault assets account, 2 destination token account,
// 3 assets mint, 4 authority, 5 token program.
// ---------------------------------------------------------------------------------------------

/// `process_slash` succeeds only when its authority account (account 4) has signed.
#[rule]
pub fn rule_slash_authority_is_signer() {
    let account_array = crate::certora_handler_accounts!(process_slash);
    let accounts: &[AccountInfo] = &account_array[..];

    let authority_is_signer: bool = accounts[4].is_signer;
    let amount: u64 = nondet();
    clog!(authority_is_signer, amount);

    crate::processor::process_slash(accounts, amount).unwrap();

    cvlr_assert!(authority_is_signer);

    core::mem::forget(account_array);
}

/// `process_slash` succeeds only when the key of its authority account (account 4) is the
/// `slash_admin` recorded in the vault before the call. The two keys are compared in place
/// (the vault account's bytes against the account's key), before the handler runs.
#[rule]
pub fn rule_slash_authority_is_slash_admin() {
    let account_array = crate::certora_handler_accounts!(process_slash);
    let accounts: &[AccountInfo] = &account_array[..];

    let authority_is_slash_admin: bool = {
        let vault = vault_of(&accounts[0]);
        &vault.slash_admin == accounts[4].key
    };
    let amount: u64 = nondet();
    clog!(authority_is_slash_admin, amount);

    crate::processor::process_slash(accounts, amount).unwrap();

    cvlr_assert!(authority_is_slash_admin);

    core::mem::forget(account_array);
}

// ---------------------------------------------------------------------------------------------
// Property `slash_removes_exactly_the_amount`
//
// Three strict handler-level rules, one per conjunct of the property
// (`rule_slash_assets_decrease_by_amount`, `rule_slash_shares_unchanged`,
// `rule_slash_destination_receives_amount`). Then rules that stand BESIDE the two strict
// rules the prover reports VIOLATED, never in their place: two weaker handler-level rules, a
// reachability probe of the real success path, and two rules on the accounting function
// below the handler, `crate::operations::vault_process_slash`.
//
// Why two strict rules are VIOLATED in this build (a limitation of the model, not a behaviour
// of the program; the commentary has the counterexamples, the disassembly and the probe job):
// when the PDA derivation in `VaultAssetsAccount::check_vault` fails, `?` converts the
// `PubkeyError` to a `ProgramError`, and the compiled conversion loads the `ProgramError`'s
// tag from a three-entry table in the binary's read-only data. The prover leaves the value of
// that load unconstrained, so the error can come back with the bit pattern of `Ok(())`:
// `process_slash` returns out of its validation, having slashed nothing, and its result reads
// as a success. In the program that path returns `Err(ProgramError::InvalidSeeds)`.
// ---------------------------------------------------------------------------------------------

/// A successful `process_slash` with argument `amount` decreases the vault's recorded assets
/// by exactly `amount`.
#[rule]
pub fn rule_slash_assets_decrease_by_amount() {
    let account_array = crate::certora_handler_accounts!(process_slash);
    let accounts: &[AccountInfo] = &account_array[..];

    let pre_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    let amount: u64 = nondet();
    clog!(pre_assets, amount);

    crate::processor::process_slash(accounts, amount).unwrap();

    let post_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    clog!(post_assets);
    cvlr_assert!(NativeInt::from(post_assets) + NativeInt::from(amount) == NativeInt::from(pre_assets));

    core::mem::forget(account_array);
}

/// A successful `process_slash` leaves the vault's recorded shares unchanged.
#[rule]
pub fn rule_slash_shares_unchanged() {
    let account_array = crate::certora_handler_accounts!(process_slash);
    let accounts: &[AccountInfo] = &account_array[..];

    let pre_shares: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_shares()
    };
    let amount: u64 = nondet();
    clog!(pre_shares, amount);

    crate::processor::process_slash(accounts, amount).unwrap();

    let post_shares: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_shares()
    };
    clog!(post_shares);
    cvlr_assert!(post_shares == pre_shares);

    core::mem::forget(account_array);
}

/// A successful `process_slash` with argument `amount` increases the destination token
/// account (account 2) by exactly `amount`, when the destination is not the vault assets
/// account the handler was given (account 1; "is not" is a difference of account keys).
#[rule]
pub fn rule_slash_destination_receives_amount() {
    let account_array = crate::certora_handler_accounts!(process_slash);
    let accounts: &[AccountInfo] = &account_array[..];

    let destination_is_vault_assets_account: bool = accounts[2].key == accounts[1].key;
    let pre_destination_balance: u64 = spl_token_account_get_amount(&accounts[2]);
    let amount: u64 = nondet();
    clog!(destination_is_vault_assets_account, pre_destination_balance, amount);

    crate::processor::process_slash(accounts, amount).unwrap();

    let post_destination_balance: u64 = spl_token_account_get_amount(&accounts[2]);
    clog!(post_destination_balance);
    if !destination_is_vault_assets_account {
        cvlr_assert!(
            NativeInt::from(post_destination_balance)
                == NativeInt::from(pre_destination_balance) + NativeInt::from(amount)
        );
    }

    core::mem::forget(account_array);
}

/// `rule_slash_assets_decrease_by_amount` in the form the model's spurious success cannot
/// fail: a successful `process_slash` either leaves the vault's recorded assets as they were
/// or decreases them by exactly `amount`. It is WEAKER than the property (it does not say
/// that a successful slash of a non-zero amount moves anything) and stands beside the strict
/// rule, not in its place.
#[rule]
pub fn rule_slash_assets_unchanged_or_decrease_by_amount() {
    let account_array = crate::certora_handler_accounts!(process_slash);
    let accounts: &[AccountInfo] = &account_array[..];

    let pre_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    let amount: u64 = nondet();
    clog!(pre_assets, amount);

    crate::processor::process_slash(accounts, amount).unwrap();

    let post_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    clog!(post_assets);
    cvlr_assert!(
        post_assets == pre_assets
            || NativeInt::from(post_assets) + NativeInt::from(amount) == NativeInt::from(pre_assets)
    );

    core::mem::forget(account_array);
}

/// The two "exactly `amount`" conjuncts together, in the form the model's spurious success
/// cannot fail: after a successful `process_slash` whose destination (account 2) is not the
/// vault assets account (account 1; a difference of account keys), EITHER the recorded assets
/// and the destination's balance are both what they were, OR the recorded assets are lower by
/// exactly `amount` and the destination's balance is higher by exactly `amount`. So no
/// success books a decrease without paying the destination the same amount, or pays without
/// booking. WEAKER than the property in the first alternative only (it does not say that a
/// successful slash of a non-zero amount moves anything); beside the strict rules, not in
/// their place.
#[rule]
pub fn rule_slash_books_and_pays_amount_or_changes_nothing() {
    let account_array = crate::certora_handler_accounts!(process_slash);
    let accounts: &[AccountInfo] = &account_array[..];

    let pre_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    let destination_is_vault_assets_account: bool = accounts[2].key == accounts[1].key;
    let pre_destination_balance: u64 = spl_token_account_get_amount(&accounts[2]);
    let amount: u64 = nondet();
    clog!(destination_is_vault_assets_account, pre_assets, pre_destination_balance, amount);

    crate::processor::process_slash(accounts, amount).unwrap();

    let post_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    let post_destination_balance: u64 = spl_token_account_get_amount(&accounts[2]);
    clog!(post_assets, post_destination_balance);
    if !destination_is_vault_assets_account {
        let nothing_changed: bool =
            post_assets == pre_assets && post_destination_balance == pre_destination_balance;
        let booked_and_paid_amount: bool = NativeInt::from(post_assets) + NativeInt::from(amount)
            == NativeInt::from(pre_assets)
            && NativeInt::from(post_destination_balance)
                == NativeInt::from(pre_destination_balance) + NativeInt::from(amount);
        clog!(nothing_changed, booked_and_paid_amount);
        cvlr_assert!(nothing_changed || booked_and_paid_amount);
    }

    core::mem::forget(account_array);
}

/// Reachability probe of the real success path (a `satisfy` rule: it shows ONE execution, not
/// that every success is of this kind): some successful `process_slash` with a non-zero
/// `amount` and a destination (account 2) that is not the vault assets account (account 1)
/// lowers the vault's recorded assets and raises the destination's balance. The model's
/// spurious success changes nothing, so it cannot be this witness: a reached probe shows that
/// the path through `crate::operations::vault_process_slash` and the token transfer exists in
/// the model, which the vacuity check of the other `process_slash` rules does not show.
#[rule]
pub fn rule_slash_can_book_and_pay_a_nonzero_amount() {
    let account_array = crate::certora_handler_accounts!(process_slash);
    let accounts: &[AccountInfo] = &account_array[..];

    let pre_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    let destination_is_vault_assets_account: bool = accounts[2].key == accounts[1].key;
    let pre_destination_balance: u64 = spl_token_account_get_amount(&accounts[2]);
    let amount: u64 = nondet();
    clog!(destination_is_vault_assets_account, pre_assets, pre_destination_balance, amount);

    crate::processor::process_slash(accounts, amount).unwrap();

    let post_assets: u64 = {
        let vault = vault_of(&accounts[0]);
        vault.num_assets()
    };
    let post_destination_balance: u64 = spl_token_account_get_amount(&accounts[2]);
    clog!(post_assets, post_destination_balance);
    let booked_and_paid: bool = amount > 0
        && !destination_is_vault_assets_account
        && post_assets < pre_assets
        && post_destination_balance > pre_destination_balance;
    clog!(booked_and_paid);
    cvlr_satisfy!(booked_and_paid);

    core::mem::forget(account_array);
}

/// The accounting function below the handler, `crate::operations::vault_process_slash`, on
/// one arbitrary `Vault` in place: when it succeeds with argument `amount`, the recorded
/// assets have decreased by exactly `amount`. No assumption. Account validation, the
/// authority check and the token transfer of `process_slash` are outside this rule.
#[rule]
pub fn rule_slash_accounting_assets_decrease_by_amount() {
    let vault: &mut Vault = alloc_mut_ref_havoced();

    let pre_assets: u64 = vault.num_assets();
    let amount: u64 = nondet();
    clog!(pre_assets, amount);

    crate::operations::vault_process_slash(vault, amount).unwrap();

    let post_assets: u64 = vault.num_assets();
    clog!(post_assets);
    cvlr_assert!(NativeInt::from(post_assets) + NativeInt::from(amount) == NativeInt::from(pre_assets));
}

/// The accounting function below the handler, `crate::operations::vault_process_slash`: when
/// it succeeds with argument `amount`, the amount it tells the handler to transfer out of the
/// vault assets account (`VaultEffect::assets_to_user`, the only amount `process_slash` passes
/// to its token transfer) is exactly `amount`. No assumption. The transfer itself is outside
/// this rule.
#[rule]
pub fn rule_slash_accounting_transfers_exactly_amount() {
    let vault: &mut Vault = alloc_mut_ref_havoced();

    let amount: u64 = nondet();
    clog!(amount);

    let effect = crate::operations::vault_process_slash(vault, amount).unwrap();

    let assets_to_user: u64 = effect.assets_to_user;
    clog!(assets_to_user);
    cvlr_assert!(assets_to_user == amount);
}
