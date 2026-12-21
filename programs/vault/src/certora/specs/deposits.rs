//! The rules for the `deposits` component: `process_deposit` and
//! `process_deposit_exact`.
//!
//! Token balances and the mint supply are read through the same stand-ins the
//! program's CPI wrappers call under the `certora` feature
//! (`invariants::token_mocks`), so every statement about a balance is about
//! that model of the SPL Token program.

use cvlr::mathint::NativeInt;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;

use crate::certora::specs::invariants::accounts::deposit::*;
use crate::certora::specs::invariants::{mint_supply, token_amount, vault_assets_in, vault_shares_in};
use crate::operations::{
    vault_deposit_assets, vault_deposit_assets_exact, vault_redeem_shares, vault_update_reward,
};
use crate::processor::{process_deposit, process_deposit_exact};
use crate::state::Vault;

// ---------------------------------------------------------------------------
// deposit_takes_exactly_what_it_credits
// ---------------------------------------------------------------------------

/// After a successful deposit: what left the depositor's asset account is what
/// arrived in the vault's asset account and what the vault recorded; and what
/// arrived in the depositor's share account is what the mint's supply and the
/// vault's recorded shares grew by.
///
/// `$distinct` adds the assumption that the depositor's asset account and the
/// vault's asset account have different keys. The rule without it is the
/// property; the rule with it says what remains true once that one case is set
/// aside.
macro_rules! deposit_takes_exactly_what_it_credits {
    ($rule:ident, $handler:ident, distinct_accounts: $distinct:expr) => {
        #[rule]
        pub fn $rule() {
            let accs = cvlr_deserialize_nondet_accounts();
            let amount: u64 = nondet();
            if $distinct {
                cvlr_assume!(accs[USER_ASSETS].key != accs[VAULT_ASSETS].key);
            }

            let user_assets_pre = NativeInt::from(token_amount(&accs[USER_ASSETS]));
            let vault_tokens_pre = NativeInt::from(token_amount(&accs[VAULT_ASSETS]));
            let user_shares_pre = NativeInt::from(token_amount(&accs[USER_SHARES]));
            let supply_pre = NativeInt::from(mint_supply(&accs[SHARES_MINT]));
            let recorded_assets_pre = NativeInt::from(vault_assets_in(&accs[VAULT]));
            let recorded_shares_pre = NativeInt::from(vault_shares_in(&accs[VAULT]));

            $handler(&accs, amount).unwrap();

            let user_assets_post = NativeInt::from(token_amount(&accs[USER_ASSETS]));
            let vault_tokens_post = NativeInt::from(token_amount(&accs[VAULT_ASSETS]));
            let user_shares_post = NativeInt::from(token_amount(&accs[USER_SHARES]));
            let supply_post = NativeInt::from(mint_supply(&accs[SHARES_MINT]));
            let recorded_assets_post = NativeInt::from(vault_assets_in(&accs[VAULT]));
            let recorded_shares_post = NativeInt::from(vault_shares_in(&accs[VAULT]));

            clog!(amount);
            clog!(user_assets_pre, user_assets_post);
            clog!(vault_tokens_pre, vault_tokens_post);
            clog!(recorded_assets_pre, recorded_assets_post);
            clog!(user_shares_pre, user_shares_post);
            clog!(supply_pre, supply_post);
            clog!(recorded_shares_pre, recorded_shares_post);

            // -- assets: depositor's debit == vault account's credit == recorded increase
            cvlr_assert!(recorded_assets_post >= recorded_assets_pre);
            let credited = recorded_assets_post - recorded_assets_pre;
            cvlr_assert!(vault_tokens_post == vault_tokens_pre + credited);
            cvlr_assert!(user_assets_post + credited == user_assets_pre);

            // -- shares: depositor's credit == supply increase == recorded increase
            cvlr_assert!(recorded_shares_post >= recorded_shares_pre);
            let minted = recorded_shares_post - recorded_shares_pre;
            cvlr_assert!(supply_post == supply_pre + minted);
            cvlr_assert!(user_shares_post == user_shares_pre + minted);
        }
    };
}

deposit_takes_exactly_what_it_credits!(
    deposit_takes_exactly_what_it_credits_process_deposit,
    process_deposit,
    distinct_accounts: false
);
deposit_takes_exactly_what_it_credits!(
    deposit_takes_exactly_what_it_credits_process_deposit_exact,
    process_deposit_exact,
    distinct_accounts: false
);
deposit_takes_exactly_what_it_credits!(
    deposit_takes_exactly_what_it_credits_process_deposit_distinct_accounts,
    process_deposit,
    distinct_accounts: true
);

// ---------------------------------------------------------------------------
// first_depositor_inflation_not_profitable
// ---------------------------------------------------------------------------

/// The inflation sequence on the program's accounting functions, which are what
/// each handler in the sequence calls on the vault record:
///
/// 1. the attacker is the first depositor of an empty vault,
/// 2. the attacker sends `donation` to the vault's asset account and syncs it
///    (`vault_update_reward` with the new balance, as `process_update_reward`
///    passes it),
/// 3. the victim deposits,
/// 4. the attacker redeems every share they hold.
///
/// The attacker's assets are tracked as what they spent (deposit and donation)
/// against what the redemption paid: no profit means paid <= spent.
macro_rules! first_depositor_inflation_not_profitable {
    ($rule:ident, $deposit:ident) => {
        #[rule]
        pub fn $rule() {
            let mut vault: Vault = nondet();
            // -- the attacker is first: nothing deposited, nothing recorded
            cvlr_assume!(vault.num_shares() == 0);
            cvlr_assume!(vault.num_assets() == 0);

            // -- 1. attacker deposits
            let attacker_deposit: u64 = nondet();
            let first = $deposit(&mut vault, attacker_deposit).unwrap();
            let attacker_shares = first.shares_to_user;
            let attacker_paid_deposit = NativeInt::from(first.assets_to_vault);
            clog!(attacker_deposit, attacker_shares, vault);

            // -- 2. attacker donates to the vault's asset account, then syncs
            let donation: u64 = nondet();
            let balance = vault.num_assets().checked_add(donation).unwrap();
            vault_update_reward(&mut vault, balance).unwrap();
            clog!(donation, vault);

            // -- 3. victim deposits
            let victim_deposit: u64 = nondet();
            let second = $deposit(&mut vault, victim_deposit).unwrap();
            clog!(victim_deposit, second, vault);

            // -- 4. attacker redeems everything
            let redeemed = vault_redeem_shares(&mut vault, attacker_shares).unwrap();
            let attacker_received = NativeInt::from(redeemed.assets_to_user);
            let attacker_spent = attacker_paid_deposit + NativeInt::from(donation);
            clog!(attacker_spent, attacker_received, vault);

            cvlr_assert!(attacker_received <= attacker_spent);
        }
    };
}

first_depositor_inflation_not_profitable!(
    first_depositor_inflation_not_profitable_deposit,
    vault_deposit_assets
);
first_depositor_inflation_not_profitable!(
    first_depositor_inflation_not_profitable_deposit_exact,
    vault_deposit_assets_exact
);
