//! The rules for the `fee_deposits` component: `process_deposit_with_fee` and
//! `process_deposit_with_fee_exact`.
//!
//! Token balances and the mint supply are read through the same stand-ins the
//! program's CPI wrappers call under the `certora` feature
//! (`invariants::token_mocks`), so every statement about a balance is about
//! that model of the SPL Token program.

use cvlr::mathint::NativeInt;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;

use crate::certora::specs::invariants::accounts::deposit_with_fee::*;
use crate::certora::specs::invariants::nondet::MAX_FEE_BPS;
use crate::certora::specs::invariants::{
    mint_supply, token_amount, vault_assets_in, vault_fee_bps_in, vault_shares_in,
};
use crate::operations::{
    vault_deposit_assets, vault_deposit_assets_exact, vault_deposit_assets_with_fee,
    vault_deposit_assets_with_fee_exact, VaultEffect,
};
use crate::processor::{process_deposit_with_fee, process_deposit_with_fee_exact};
use crate::state::Vault;
use crate::utils::math::FeeBps;
use crate::VaultResult;

/// One basis point is 1/10000.
const ONE_IN_BPS: u64 = 10_000;

// ---------------------------------------------------------------------------
// fee_deposit_takes_exactly_what_it_credits
// ---------------------------------------------------------------------------

/// After a successful fee deposit: what left the depositor's asset account is
/// what arrived in the vault's asset account plus what arrived in the fee
/// account; what arrived in the vault's asset account is what the vault
/// recorded; and what arrived in the depositor's share account is what the
/// mint's supply and the vault's recorded shares grew by.
macro_rules! fee_deposit_takes_exactly_what_it_credits {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let accs = cvlr_deserialize_nondet_accounts();
            let amount: u64 = nondet();

            let user_assets_pre = NativeInt::from(token_amount(&accs[USER_ASSETS]));
            let vault_tokens_pre = NativeInt::from(token_amount(&accs[VAULT_ASSETS]));
            let fee_tokens_pre = NativeInt::from(token_amount(&accs[FEE_ACCOUNT]));
            let user_shares_pre = NativeInt::from(token_amount(&accs[USER_SHARES]));
            let supply_pre = NativeInt::from(mint_supply(&accs[SHARES_MINT]));
            let recorded_assets_pre = NativeInt::from(vault_assets_in(&accs[VAULT]));
            let recorded_shares_pre = NativeInt::from(vault_shares_in(&accs[VAULT]));

            $handler(&accs, amount).unwrap();

            let user_assets_post = NativeInt::from(token_amount(&accs[USER_ASSETS]));
            let vault_tokens_post = NativeInt::from(token_amount(&accs[VAULT_ASSETS]));
            let fee_tokens_post = NativeInt::from(token_amount(&accs[FEE_ACCOUNT]));
            let user_shares_post = NativeInt::from(token_amount(&accs[USER_SHARES]));
            let supply_post = NativeInt::from(mint_supply(&accs[SHARES_MINT]));
            let recorded_assets_post = NativeInt::from(vault_assets_in(&accs[VAULT]));
            let recorded_shares_post = NativeInt::from(vault_shares_in(&accs[VAULT]));

            clog!(amount);
            clog!(user_assets_pre, user_assets_post);
            clog!(vault_tokens_pre, vault_tokens_post);
            clog!(fee_tokens_pre, fee_tokens_post);
            clog!(recorded_assets_pre, recorded_assets_post);
            clog!(user_shares_pre, user_shares_post);
            clog!(supply_pre, supply_post);
            clog!(recorded_shares_pre, recorded_shares_post);

            // -- what arrived in the vault's asset account is what the vault recorded
            cvlr_assert!(recorded_assets_post >= recorded_assets_pre);
            let credited = recorded_assets_post - recorded_assets_pre;
            cvlr_assert!(vault_tokens_post == vault_tokens_pre + credited);

            // -- the depositor paid exactly the vault's credit plus the fee account's credit
            cvlr_assert!(fee_tokens_post >= fee_tokens_pre);
            let fee = fee_tokens_post - fee_tokens_pre;
            cvlr_assert!(user_assets_post + credited + fee == user_assets_pre);

            // -- shares: depositor's credit == supply increase == recorded increase
            cvlr_assert!(recorded_shares_post >= recorded_shares_pre);
            let minted = recorded_shares_post - recorded_shares_pre;
            cvlr_assert!(supply_post == supply_pre + minted);
            cvlr_assert!(user_shares_post == user_shares_pre + minted);
        }
    };
}

fee_deposit_takes_exactly_what_it_credits!(
    fee_deposit_takes_exactly_what_it_credits_process_deposit_with_fee,
    process_deposit_with_fee
);
fee_deposit_takes_exactly_what_it_credits!(
    fee_deposit_takes_exactly_what_it_credits_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact
);

// ---------------------------------------------------------------------------
// The fee against the configured rate
// ---------------------------------------------------------------------------

/// Runs a fee deposit handler and hands `$check` the configured rate and the
/// token movements it caused: `fee`, what arrived in the fee account, and
/// `credited`, what arrived in the vault's asset account.
///
/// With `distinct_fee_account: true` the fee account is assumed to have a key
/// different from the depositor's asset account and from the vault's asset
/// account. A depositor's account that is the fee account is the fee recipient
/// paying themselves, and a fee account that is the vault's asset account is a
/// configuration only the vault's initializer can make; in both the token
/// stand-in moves nothing for one leg, so the amounts read here would not be
/// the fee and the credit. A rule built with `true` does not cover those two
/// configurations. The upper bound on the fee needs no such assumption and is
/// built with `false`.
macro_rules! fee_rule {
    ($rule:ident, $handler:ident, distinct_fee_account: $distinct:expr,
     |$bps:ident, $fee:ident, $credited:ident| $check:block) => {
        #[rule]
        pub fn $rule() {
            let accs = cvlr_deserialize_nondet_accounts();
            let amount: u64 = nondet();
            if $distinct {
                cvlr_assume!(accs[USER_ASSETS].key != accs[FEE_ACCOUNT].key);
                cvlr_assume!(accs[VAULT_ASSETS].key != accs[FEE_ACCOUNT].key);
            }

            let $bps = NativeInt::from(vault_fee_bps_in(&accs[VAULT]));
            let vault_tokens_pre = NativeInt::from(token_amount(&accs[VAULT_ASSETS]));
            let fee_tokens_pre = NativeInt::from(token_amount(&accs[FEE_ACCOUNT]));

            $handler(&accs, amount).unwrap();

            let vault_tokens_post = NativeInt::from(token_amount(&accs[VAULT_ASSETS]));
            let fee_tokens_post = NativeInt::from(token_amount(&accs[FEE_ACCOUNT]));
            cvlr_assert!(vault_tokens_post >= vault_tokens_pre);
            cvlr_assert!(fee_tokens_post >= fee_tokens_pre);
            let $credited = vault_tokens_post - vault_tokens_pre;
            let $fee = fee_tokens_post - fee_tokens_pre;
            clog!(amount, $bps, $fee, $credited);

            $check;
        }
    };
}

// -- fee_never_exceeds_configured_rate: fee * 10000 <= bps * (credited + fee)

fee_rule!(
    fee_never_exceeds_configured_rate_process_deposit_with_fee,
    process_deposit_with_fee,
    distinct_fee_account: false,
    |bps, fee, credited| {
        cvlr_assert!(fee * NativeInt::from(ONE_IN_BPS) <= bps * (credited + fee));
    }
);
fee_rule!(
    fee_never_exceeds_configured_rate_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact,
    distinct_fee_account: false,
    |bps, fee, credited| {
        cvlr_assert!(fee * NativeInt::from(ONE_IN_BPS) <= bps * (credited + fee));
    }
);

// -- fee_not_undercharged: fee == floor(bps * (credited + fee) / 10000), which given the rule
//    above is: (fee + 1) * 10000 > bps * (credited + fee)

fee_rule!(
    fee_not_undercharged_process_deposit_with_fee,
    process_deposit_with_fee,
    distinct_fee_account: true,
    |bps, fee, credited| {
        cvlr_assert!(
            (fee + NativeInt::from(1u64)) * NativeInt::from(ONE_IN_BPS) > bps * (credited + fee)
        );
    }
);
fee_rule!(
    fee_not_undercharged_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact,
    distinct_fee_account: true,
    |bps, fee, credited| {
        cvlr_assert!(
            (fee + NativeInt::from(1u64)) * NativeInt::from(ONE_IN_BPS) > bps * (credited + fee)
        );
    }
);

// -- nonzero_fee_rate_charges_nonzero_fee: bps > 0 implies fee > 0

fee_rule!(
    nonzero_fee_rate_charges_nonzero_fee_process_deposit_with_fee,
    process_deposit_with_fee,
    distinct_fee_account: true,
    |bps, fee, credited| {
        let _ = credited;
        if bps > NativeInt::from(0u64) {
            cvlr_assert!(fee > NativeInt::from(0u64));
        }
    }
);
fee_rule!(
    nonzero_fee_rate_charges_nonzero_fee_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact,
    distinct_fee_account: true,
    |bps, fee, credited| {
        let _ = credited;
        if bps > NativeInt::from(0u64) {
            cvlr_assert!(fee > NativeInt::from(0u64));
        }
    }
);

// ---------------------------------------------------------------------------
// zero_fee_rate_matches_feeless_deposit
// ---------------------------------------------------------------------------

/// Two results of a deposit on two copies of one vault are the same outcome:
/// both fail, or both succeed with the same effect and leave the same totals.
fn assert_same_outcome(
    with_fee: VaultResult<VaultEffect>,
    feeless: VaultResult<VaultEffect>,
    vault_with_fee: &Vault,
    vault_feeless: &Vault,
) {
    cvlr_assert!(with_fee.is_err() == feeless.is_err());
    if let (Ok(with_fee), Ok(feeless)) = (with_fee, feeless) {
        clog!(with_fee, feeless);
        clog!(vault_with_fee, vault_feeless);
        cvlr_assert!(with_fee.shares_to_user == feeless.shares_to_user);
        cvlr_assert!(with_fee.assets_to_vault == feeless.assets_to_vault);
        cvlr_assert!(with_fee.assets_to_fee == feeless.assets_to_fee);
        cvlr_assert!(with_fee.assets_to_user == feeless.assets_to_user);
        cvlr_assert!(with_fee.shares_to_burn == feeless.shares_to_burn);
        cvlr_assert!(vault_with_fee.num_shares() == vault_feeless.num_shares());
        cvlr_assert!(vault_with_fee.num_assets() == vault_feeless.num_assets());
    }
}

/// On the accounting functions the two handlers call on the vault record: with
/// a zero rate, the fee deposit and the fee-less deposit of the same amount on
/// the same vault have the same outcome.
#[rule]
pub fn zero_fee_rate_matches_feeless_deposit() {
    let mut vault_with_fee: Vault = nondet();
    cvlr_assume!(u64::from(vault_with_fee.fee_bps) == 0);
    let mut vault_feeless = vault_with_fee;
    let amount: u64 = nondet();
    clog!(amount, vault_with_fee);

    let with_fee = vault_deposit_assets_with_fee(&mut vault_with_fee, amount);
    let feeless = vault_deposit_assets(&mut vault_feeless, amount);
    assert_same_outcome(with_fee, feeless, &vault_with_fee, &vault_feeless);
}

/// The same for the exact variants.
#[rule]
pub fn zero_fee_rate_matches_feeless_deposit_exact() {
    let mut vault_with_fee: Vault = nondet();
    cvlr_assume!(u64::from(vault_with_fee.fee_bps) == 0);
    let mut vault_feeless = vault_with_fee;
    let amount: u64 = nondet();
    clog!(amount, vault_with_fee);

    let with_fee = vault_deposit_assets_with_fee_exact(&mut vault_with_fee, amount);
    let feeless = vault_deposit_assets_exact(&mut vault_feeless, amount);
    assert_same_outcome(with_fee, feeless, &vault_with_fee, &vault_feeless);
}

// ---------------------------------------------------------------------------
// fee_computation_never_blocks_valid_deposit
// ---------------------------------------------------------------------------

/// `FeeBps::apply` is the fee computation both handlers run (the exact variant
/// runs it twice). For every rate the program accepts and every amount it
/// returns a fee and a net amount, not an error.
///
/// `FeeBps::try_from` refuses a rate above 100% with a guard that panics in the
/// verification build, so the `unwrap` below ends those executions; the
/// assumption states the same bound so that it is visible.
#[rule]
pub fn fee_computation_never_blocks_valid_deposit() {
    let bps: u64 = nondet();
    let amount: u64 = nondet();
    cvlr_assume!(bps <= MAX_FEE_BPS);
    clog!(bps, amount);

    let rate: FeeBps = bps.try_into().unwrap();
    let gross = rate.apply(amount);
    cvlr_assert!(gross.is_ok());
}

/// Beside the rule above: each fee deposit handler can succeed at all, with a
/// non-zero rate and a positive amount.
macro_rules! fee_deposit_can_succeed {
    ($rule:ident, $handler:ident) => {
        #[rule]
        pub fn $rule() {
            let accs = cvlr_deserialize_nondet_accounts();
            let amount: u64 = nondet();
            cvlr_assume!(amount > 0);
            cvlr_assume!(vault_fee_bps_in(&accs[VAULT]) > 0);
            clog!(amount);

            let result = $handler(&accs, amount);
            cvlr_satisfy!(result.is_ok());
        }
    };
}

fee_deposit_can_succeed!(
    fee_deposit_can_succeed_process_deposit_with_fee,
    process_deposit_with_fee
);
fee_deposit_can_succeed!(
    fee_deposit_can_succeed_process_deposit_with_fee_exact,
    process_deposit_with_fee_exact
);
