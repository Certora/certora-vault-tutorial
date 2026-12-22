//! The rules for the `protocol` component: claims about the whole program, one
//! specification each, instantiated for every handler they are about.

use cvlr::prelude::*;
use solana_program::pubkey::Pubkey;

use super::invariants::state::*;
use crate::processor::*;

/// A successful call used a vault account this program owns.
macro_rules! requires_program_owned_vault {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            $handler(accounts, amount).unwrap();
            let owned = *accounts[VAULT].owner == crate::ID;
            clog!(owned);
            cvlr_assert!(owned);
        }
    };
}
requires_program_owned_vault!(
    deposit_requires_program_owned_vault,
    process_deposit,
    DEPOSIT
);
requires_program_owned_vault!(
    deposit_exact_requires_program_owned_vault,
    process_deposit_exact,
    DEPOSIT
);
requires_program_owned_vault!(
    fee_deposit_requires_program_owned_vault,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
requires_program_owned_vault!(
    fee_deposit_exact_requires_program_owned_vault,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
requires_program_owned_vault!(
    redeem_requires_program_owned_vault,
    process_redeem_shares,
    REDEEM
);
requires_program_owned_vault!(slash_requires_program_owned_vault, process_slash, SLASH);
requires_program_owned_vault!(
    update_reward_requires_program_owned_vault,
    update_reward,
    UPDATE_REWARD
);

/// The vault's recorded counts move by exactly the tokens and shares that move.
/// Signed differences, so a count that moves the wrong way is caught too.
macro_rules! books_what_it_moves {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            assume_separate_fee_account!(accounts, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            let held = tokens(&accounts[$at.vault_assets]);
            let issued = supply(&accounts[$at.shares_mint]);
            $handler(accounts, amount).unwrap();
            let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
            let held_after = tokens(&accounts[$at.vault_assets]);
            let issued_after = supply(&accounts[$at.shares_mint]);
            clog!(amount, shares, shares_after, issued, issued_after);
            clog!(assets, assets_after, held, held_after);
            cvlr_assert!(exact(assets_after) + exact(held) == exact(assets) + exact(held_after));
            cvlr_assert!(
                exact(shares_after) + exact(issued) == exact(shares) + exact(issued_after)
            );
        }
    };
}
books_what_it_moves!(deposit_books_what_it_moves, process_deposit, DEPOSIT);
books_what_it_moves!(
    deposit_exact_books_what_it_moves,
    process_deposit_exact,
    DEPOSIT
);
books_what_it_moves!(
    fee_deposit_books_what_it_moves,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
books_what_it_moves!(
    fee_deposit_exact_books_what_it_moves,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
books_what_it_moves!(redeem_books_what_it_moves, process_redeem_shares, REDEEM);
books_what_it_moves!(slash_books_what_it_moves, process_slash, SLASH);

/// The shares in existence stay equal to the shares recorded. A reward update
/// and a slash take no shares mint; there the mint is one they never see.
macro_rules! keeps_supply_equal_to_shares {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let (shares, _) = shares_and_assets(&accounts[VAULT]);
            cvlr_assume!(supply(&accounts[$at.shares_mint]) == shares);
            $handler(accounts, amount).unwrap();
            let (shares_after, _) = shares_and_assets(&accounts[VAULT]);
            let issued_after = supply(&accounts[$at.shares_mint]);
            clog!(amount, shares, shares_after, issued_after);
            cvlr_assert!(issued_after == shares_after);
        }
    };
}
keeps_supply_equal_to_shares!(
    deposit_keeps_supply_equal_to_shares,
    process_deposit,
    DEPOSIT
);
keeps_supply_equal_to_shares!(
    deposit_exact_keeps_supply_equal_to_shares,
    process_deposit_exact,
    DEPOSIT
);
keeps_supply_equal_to_shares!(
    fee_deposit_keeps_supply_equal_to_shares,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
keeps_supply_equal_to_shares!(
    fee_deposit_exact_keeps_supply_equal_to_shares,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
keeps_supply_equal_to_shares!(
    redeem_keeps_supply_equal_to_shares,
    process_redeem_shares,
    REDEEM
);
keeps_supply_equal_to_shares!(slash_keeps_supply_equal_to_shares, process_slash, SLASH);
keeps_supply_equal_to_shares!(
    update_reward_keeps_supply_equal_to_shares,
    update_reward,
    UPDATE_REWARD
);

/// The vault's token account keeps holding at least the assets recorded.
macro_rules! stays_backed {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            let (_, assets) = shares_and_assets(&accounts[VAULT]);
            let held = tokens(&accounts[$at.vault_assets]);
            cvlr_assume!(held >= assets);
            $handler(accounts, amount).unwrap();
            let (_, assets_after) = shares_and_assets(&accounts[VAULT]);
            let held_after = tokens(&accounts[$at.vault_assets]);
            clog!(amount, assets, assets_after, held, held_after);
            cvlr_assert!(held_after >= assets_after);
        }
    };
}
stays_backed!(deposit_stays_backed, process_deposit, DEPOSIT);
stays_backed!(deposit_exact_stays_backed, process_deposit_exact, DEPOSIT);
stays_backed!(
    fee_deposit_stays_backed,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
stays_backed!(
    fee_deposit_exact_stays_backed,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
stays_backed!(redeem_stays_backed, process_redeem_shares, REDEEM);
stays_backed!(slash_stays_backed, process_slash, SLASH);
stays_backed!(update_reward_stays_backed, update_reward, UPDATE_REWARD);

/// Recorded assets per recorded share never fall. Slashing is the exception, so
/// it has no instance.
macro_rules! never_lowers_share_price {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            $handler(accounts, amount).unwrap();
            let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
            clog!(amount, shares, assets, shares_after, assets_after);
            cvlr_assert!(
                exact(assets_after) * exact(shares) >= exact(assets) * exact(shares_after)
            );
        }
    };
}
never_lowers_share_price!(deposit_never_lowers_share_price, process_deposit, DEPOSIT);
never_lowers_share_price!(
    deposit_exact_never_lowers_share_price,
    process_deposit_exact,
    DEPOSIT
);
never_lowers_share_price!(
    fee_deposit_never_lowers_share_price,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
never_lowers_share_price!(
    fee_deposit_exact_never_lowers_share_price,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
never_lowers_share_price!(
    redeem_never_lowers_share_price,
    process_redeem_shares,
    REDEEM
);
never_lowers_share_price!(
    update_reward_never_lowers_share_price,
    update_reward,
    UPDATE_REWARD
);

/// The share price as holders experience it: counted in the shares minted and
/// the tokens received, so a deposit that records nothing is caught too.
macro_rules! never_dilutes_holders {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            assume_separate_fee_account!(accounts, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            let held = tokens(&accounts[$at.vault_assets]);
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let minted = tokens(&accounts[$at.user_shares]) - owned;
            let received = tokens(&accounts[$at.vault_assets]) - held;
            clog!(amount, shares, assets, minted, received);
            cvlr_assert!(exact(received) * exact(shares) >= exact(assets) * exact(minted));
        }
    };
}
never_dilutes_holders!(deposit_never_dilutes_holders, process_deposit, DEPOSIT);
never_dilutes_holders!(
    deposit_exact_never_dilutes_holders,
    process_deposit_exact,
    DEPOSIT
);
never_dilutes_holders!(
    fee_deposit_never_dilutes_holders,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
never_dilutes_holders!(
    fee_deposit_exact_never_dilutes_holders,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// The vault's configuration does not change.
macro_rules! keeps_configuration {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let keys = |vault: &crate::state::Vault| -> [Pubkey; 6] {
                [
                    vault.admin,
                    vault.slash_admin,
                    vault.assets_mint,
                    vault.shares_mint,
                    vault.vault_assets_account,
                    vault.fee_token_account,
                ]
            };
            let rest = |vault: &crate::state::Vault| -> (u64, u64, u8, u8) {
                (
                    vault.fee_bps.into(),
                    vault.fee_amount(),
                    vault.vault_shares_mint_bump,
                    vault.vault_assets_account_bump,
                )
            };
            let before = with_vault(&accounts[VAULT], keys);
            let (rate, fee, mint_bump, assets_bump) = with_vault(&accounts[VAULT], rest);
            $handler(accounts, amount).unwrap();
            let after = with_vault(&accounts[VAULT], keys);
            let (rate_after, fee_after, mint_bump_after, assets_bump_after) =
                with_vault(&accounts[VAULT], rest);
            let same = [
                before[0] == after[0],
                before[1] == after[1],
                before[2] == after[2],
                before[3] == after[3],
                before[4] == after[4],
                before[5] == after[5],
            ];
            clog!(same[0], same[1], same[2], same[3], same[4], same[5]);
            clog!(rate, rate_after, fee, fee_after);
            clog!(mint_bump, mint_bump_after, assets_bump, assets_bump_after);
            cvlr_assert!(same[0]);
            cvlr_assert!(same[1]);
            cvlr_assert!(same[2]);
            cvlr_assert!(same[3]);
            cvlr_assert!(same[4]);
            cvlr_assert!(same[5]);
            cvlr_assert!(rate_after == rate);
            cvlr_assert!(fee_after == fee);
            cvlr_assert!(mint_bump_after == mint_bump);
            cvlr_assert!(assets_bump_after == assets_bump);
        }
    };
}
keeps_configuration!(deposit_keeps_configuration, process_deposit, DEPOSIT);
keeps_configuration!(
    deposit_exact_keeps_configuration,
    process_deposit_exact,
    DEPOSIT
);
keeps_configuration!(
    fee_deposit_keeps_configuration,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
keeps_configuration!(
    fee_deposit_exact_keeps_configuration,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
keeps_configuration!(redeem_keeps_configuration, process_redeem_shares, REDEEM);
keeps_configuration!(slash_keeps_configuration, process_slash, SLASH);
keeps_configuration!(
    update_reward_keeps_configuration,
    update_reward,
    UPDATE_REWARD
);

/// No lamports move and no account is resized: the vault, its token account, its
/// fee account and its shares mint.
macro_rules! keeps_lamports_and_size {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let watched = [VAULT, $at.vault_assets, $at.fee_account, $at.shares_mint];
            let lamports = watched.map(|i| accounts[i].lamports());
            let sizes = watched.map(|i| accounts[i].data_len());
            $handler(accounts, amount).unwrap();
            let lamports_after = watched.map(|i| accounts[i].lamports());
            let sizes_after = watched.map(|i| accounts[i].data_len());
            clog!(lamports[0], lamports[1], lamports[2], lamports[3]);
            clog!(
                lamports_after[0],
                lamports_after[1],
                lamports_after[2],
                lamports_after[3]
            );
            clog!(
                sizes_after[0],
                sizes_after[1],
                sizes_after[2],
                sizes_after[3]
            );
            cvlr_assert!(lamports_after[0] == lamports[0]);
            cvlr_assert!(lamports_after[1] == lamports[1]);
            cvlr_assert!(lamports_after[2] == lamports[2]);
            cvlr_assert!(lamports_after[3] == lamports[3]);
            cvlr_assert!(sizes_after[0] == sizes[0]);
            cvlr_assert!(sizes_after[1] == sizes[1]);
            cvlr_assert!(sizes_after[2] == sizes[2]);
            cvlr_assert!(sizes_after[3] == sizes[3]);
        }
    };
}
keeps_lamports_and_size!(deposit_keeps_lamports_and_size, process_deposit, DEPOSIT);
keeps_lamports_and_size!(
    deposit_exact_keeps_lamports_and_size,
    process_deposit_exact,
    DEPOSIT
);
keeps_lamports_and_size!(
    fee_deposit_keeps_lamports_and_size,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
keeps_lamports_and_size!(
    fee_deposit_exact_keeps_lamports_and_size,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
keeps_lamports_and_size!(
    redeem_keeps_lamports_and_size,
    process_redeem_shares,
    REDEEM
);
keeps_lamports_and_size!(slash_keeps_lamports_and_size, process_slash, SLASH);
keeps_lamports_and_size!(
    update_reward_keeps_lamports_and_size,
    update_reward,
    UPDATE_REWARD
);

/// A successful call used the token account the vault records as its own.
macro_rules! uses_recorded_vault_account {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            $handler(accounts, amount).unwrap();
            let recorded = with_vault(&accounts[VAULT], |vault| {
                vault.vault_assets_account == *accounts[$at.vault_assets].key
            });
            clog!(recorded);
            cvlr_assert!(recorded);
        }
    };
}
uses_recorded_vault_account!(
    deposit_uses_recorded_vault_account,
    process_deposit,
    DEPOSIT
);
uses_recorded_vault_account!(
    deposit_exact_uses_recorded_vault_account,
    process_deposit_exact,
    DEPOSIT
);
uses_recorded_vault_account!(
    fee_deposit_uses_recorded_vault_account,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
uses_recorded_vault_account!(
    fee_deposit_exact_uses_recorded_vault_account,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
uses_recorded_vault_account!(
    redeem_uses_recorded_vault_account,
    process_redeem_shares,
    REDEEM
);
uses_recorded_vault_account!(slash_uses_recorded_vault_account, process_slash, SLASH);
uses_recorded_vault_account!(
    update_reward_uses_recorded_vault_account,
    update_reward,
    UPDATE_REWARD
);

/// A successful call used the mints the vault records, SPL Token itself, and an
/// authority that signed.
macro_rules! uses_recorded_mints_and_signer {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            $handler(accounts, amount).unwrap();
            let (assets_mint, shares_mint) = with_vault(&accounts[VAULT], |vault| {
                (
                    vault.assets_mint == *accounts[$at.assets_mint].key,
                    vault.shares_mint == *accounts[$at.shares_mint].key,
                )
            });
            let token_program = *accounts[$at.token_program].key == spl_token::ID;
            let signed = accounts[$at.authority].is_signer;
            clog!(assets_mint, shares_mint, token_program, signed);
            cvlr_assert!(assets_mint);
            cvlr_assert!(shares_mint);
            cvlr_assert!(token_program);
            cvlr_assert!(signed);
        }
    };
}
uses_recorded_mints_and_signer!(
    deposit_uses_recorded_mints_and_signer,
    process_deposit,
    DEPOSIT
);
uses_recorded_mints_and_signer!(
    deposit_exact_uses_recorded_mints_and_signer,
    process_deposit_exact,
    DEPOSIT
);
uses_recorded_mints_and_signer!(
    fee_deposit_uses_recorded_mints_and_signer,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
uses_recorded_mints_and_signer!(
    fee_deposit_exact_uses_recorded_mints_and_signer,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
uses_recorded_mints_and_signer!(
    redeem_uses_recorded_mints_and_signer,
    process_redeem_shares,
    REDEEM
);

/// A successful fee deposit paid the fee account the vault records.
macro_rules! uses_recorded_fee_account {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            $handler(accounts, amount).unwrap();
            let recorded = with_vault(&accounts[VAULT], |vault| {
                vault.fee_token_account == *accounts[$at.fee_account].key
            });
            clog!(recorded);
            cvlr_assert!(recorded);
        }
    };
}
uses_recorded_fee_account!(
    fee_deposit_uses_recorded_fee_account,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
uses_recorded_fee_account!(
    fee_deposit_exact_uses_recorded_fee_account,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// A successful call did not name the vault's token account as the user's.
macro_rules! refuses_vault_as_user {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            $handler(accounts, amount).unwrap();
            let distinct = accounts[$at.user_assets].key != accounts[$at.vault_assets].key;
            clog!(distinct);
            cvlr_assert!(distinct);
        }
    };
}
refuses_vault_as_user!(deposit_refuses_vault_as_user, process_deposit, DEPOSIT);
refuses_vault_as_user!(
    deposit_exact_refuses_vault_as_user,
    process_deposit_exact,
    DEPOSIT
);
refuses_vault_as_user!(
    fee_deposit_refuses_vault_as_user,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
refuses_vault_as_user!(
    fee_deposit_exact_refuses_vault_as_user,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);
refuses_vault_as_user!(redeem_refuses_vault_as_user, process_redeem_shares, REDEEM);

/// A successful fee deposit was not paid from the fee account itself.
macro_rules! refuses_fee_account_as_user {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            $handler(accounts, amount).unwrap();
            let distinct = accounts[$at.user_assets].key != accounts[$at.fee_account].key;
            clog!(distinct);
            cvlr_assert!(distinct);
        }
    };
}
refuses_fee_account_as_user!(
    fee_deposit_refuses_fee_account_as_user,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
refuses_fee_account_as_user!(
    fee_deposit_exact_refuses_fee_account_as_user,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// A successful slash called SPL Token itself, and its authority signed. The mint it
/// is given is not checked: see `slash_checks_assets_mint` in `reward_slash`.
#[rule]
pub fn slash_uses_token_program_and_signer() {
    arbitrary_call!(accounts, amount, SLASH);
    process_slash(accounts, amount).unwrap();
    let token_program = *accounts[SLASH.token_program].key == spl_token::ID;
    let signed = accounts[SLASH.authority].is_signer;
    clog!(token_program, signed);
    cvlr_assert!(token_program);
    cvlr_assert!(signed);
}
