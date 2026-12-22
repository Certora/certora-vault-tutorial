//! Program-wide rules, one per handler. Account 0 is the vault and 1 its assets account everywhere.

use super::invariants::*;
use cvlr::prelude::*;
use cvlr_solana::{cvlr_deserialize_nondet_accounts, token::spl_mint_get_supply};

/// The share price never falls (slash excepted).
macro_rules! no_dilution {
    ($rule:ident, $run:ident) => {
        #[rule]
        pub fn $rule() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            let pre = totals(&accs[0]);
            cvlr_assume!(solvent(&pre));
            $run(&accs[..]);
            let post = totals(&accs[0]);
            clog!(pre.shares, pre.assets, post.shares, post.assets);
            cvlr_assert!(n(pre.assets) * n(post.shares) <= n(post.assets) * n(pre.shares));
            core::mem::forget(accs);
        }
    };
}
no_dilution!(no_dilution_deposit, run_deposit);
no_dilution!(no_dilution_deposit_exact, run_deposit_exact);
no_dilution!(no_dilution_deposit_with_fee, run_deposit_with_fee);
no_dilution!(no_dilution_deposit_with_fee_exact, run_deposit_with_fee_exact);
no_dilution!(no_dilution_redeem_shares, run_redeem_shares);
no_dilution!(no_dilution_update_reward, run_update_reward);

/// Every successful deposit raises both recorded totals.
macro_rules! deposit_increases {
    ($rule:ident, $run:ident) => {
        #[rule]
        pub fn $rule() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            let pre = totals(&accs[0]);
            cvlr_assume!(solvent(&pre));
            $run(&accs[..]);
            let post = totals(&accs[0]);
            clog!(pre.shares, pre.assets, post.shares, post.assets);
            cvlr_assert!(post.shares > pre.shares && post.assets > pre.assets);
            core::mem::forget(accs);
        }
    };
}
deposit_increases!(increases_deposit, run_deposit);
deposit_increases!(increases_deposit_exact, run_deposit_exact);
deposit_increases!(increases_deposit_with_fee, run_deposit_with_fee);
deposit_increases!(increases_deposit_with_fee_exact, run_deposit_with_fee_exact);

/// Books match tokens: shares == supply and assets <= balance are both preserved.
/// `$mint` is the shares mint's index.
macro_rules! books_match {
    ($rule:ident, $run:ident, $mint:expr) => {
        #[rule]
        pub fn $rule() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            let pre = totals(&accs[0]);
            cvlr_assume!(solvent(&pre));
            cvlr_assume!(pre.shares == spl_mint_get_supply(&accs[$mint]));
            cvlr_assume!(pre.assets <= amount_of(&accs[1]));
            $run(&accs[..]);
            let post = totals(&accs[0]);
            let (supply, balance) = (spl_mint_get_supply(&accs[$mint]), amount_of(&accs[1]));
            clog!(post.shares, supply, post.assets, balance);
            cvlr_assert!(post.shares == supply);
            cvlr_assert!(post.assets <= balance);
            core::mem::forget(accs);
        }
    };
}
books_match!(books_match_deposit, run_deposit, 3);
books_match!(books_match_deposit_exact, run_deposit_exact, 3);
books_match!(books_match_deposit_with_fee, run_deposit_with_fee, 4);
books_match!(books_match_deposit_with_fee_exact, run_deposit_with_fee_exact, 4);
books_match!(books_match_redeem_shares, run_redeem_shares, 3);
// These two take no mint; index 9 is an account they never see, so its supply is a frame value.
books_match!(books_match_update_reward, run_update_reward, 9);
books_match!(books_match_slash, run_slash, 9);

/// Only `shares` and `assets` ever change. `owner` is read for the genuine-vault rules.
macro_rules! frame_and_owner {
    ($frame:ident, $owner:ident, $run:ident) => {
        #[rule]
        pub fn $frame() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            let pre = config(&accs[0]);
            let fees = fee_amount(&accs[0]);
            $run(&accs[..]);
            let post = config(&accs[0]);
            cvlr_assert!(pre.admin == post.admin);
            cvlr_assert!(pre.slash_admin == post.slash_admin);
            cvlr_assert!(pre.shares_mint == post.shares_mint);
            cvlr_assert!(pre.assets_mint == post.assets_mint);
            cvlr_assert!(pre.fee_token_account == post.fee_token_account);
            cvlr_assert!(pre.vault_assets_account == post.vault_assets_account);
            cvlr_assert!(pre.shares_mint_bump == post.shares_mint_bump);
            cvlr_assert!(pre.assets_account_bump == post.assets_account_bump);
            cvlr_assert!(pre.fee_bps == post.fee_bps);
            cvlr_assert!(fees == fee_amount(&accs[0]));
            core::mem::forget(accs);
        }
        /// A success implies the vault account belongs to this program.
        #[rule]
        pub fn $owner() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            $run(&accs[..]);
            cvlr_assert!(*accs[0].owner == crate::ID);
            core::mem::forget(accs);
        }
    };
}
frame_and_owner!(config_frame_deposit, genuine_vault_deposit, run_deposit);
frame_and_owner!(config_frame_deposit_exact, genuine_vault_deposit_exact, run_deposit_exact);
frame_and_owner!(config_frame_deposit_with_fee, genuine_vault_deposit_with_fee, run_deposit_with_fee);
frame_and_owner!(config_frame_deposit_with_fee_exact, genuine_vault_deposit_with_fee_exact, run_deposit_with_fee_exact);
frame_and_owner!(config_frame_redeem_shares, genuine_vault_redeem_shares, run_redeem_shares);
frame_and_owner!(config_frame_update_reward, genuine_vault_update_reward, run_update_reward);
frame_and_owner!(config_frame_slash, genuine_vault_slash, run_slash);
