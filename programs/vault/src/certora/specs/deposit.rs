//! The rules for the `deposit` component. Claims about "every deposit variant"
//! have an instance for the fee deposits here too.

use cvlr::{nondet::havoc::alloc_mut_ref_havoced, prelude::*};

use super::invariants::{shares_within_assets, state::*, tokens::transfer_from_user};
use crate::{operations::*, processor::*, state::Vault};

/// The state every operation-level rule starts from.
macro_rules! arbitrary_vault {
    ($vault:ident) => {
        let $vault: &mut Vault = alloc_mut_ref_havoced();
        cvlr_assume!(shares_within_assets($vault));
    };
}

/// Recorded assets grow by exactly the tokens the vault's account receives.
macro_rules! credits_tokens_received {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            let held = tokens(&accounts[$at.vault_assets]);
            $handler(accounts, amount).unwrap();
            let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
            let held_after = tokens(&accounts[$at.vault_assets]);
            clog!(
                amount,
                shares,
                assets,
                held,
                shares_after,
                assets_after,
                held_after
            );
            cvlr_assert!(held_after - held == assets_after - assets);
        }
    };
}
credits_tokens_received!(
    deposit_exact_credits_tokens_received,
    process_deposit_exact,
    DEPOSIT
);

/// Neither the tokens an exact deposit takes nor the assets it credits exceed
/// the amount offered.
#[rule]
pub fn deposit_exact_takes_at_most_offered() {
    arbitrary_call!(accounts, amount, DEPOSIT);
    let (_, assets) = shares_and_assets(&accounts[VAULT]);
    let funds = tokens(&accounts[DEPOSIT.user_assets]);
    process_deposit_exact(accounts, amount).unwrap();
    let (_, assets_after) = shares_and_assets(&accounts[VAULT]);
    let funds_after = tokens(&accounts[DEPOSIT.user_assets]);
    clog!(amount, assets, assets_after, funds, funds_after);
    cvlr_assert!(funds_after <= funds);
    cvlr_assert!(funds - funds_after <= amount);
    cvlr_assert!(assets_after - assets <= amount);
}

/// A plain deposit records the whole amount, and shares at the current rate
/// rounded down.
#[rule]
pub fn deposit_records_amount_and_shares() {
    arbitrary_call!(accounts, amount, DEPOSIT);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    process_deposit(accounts, amount).unwrap();
    let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
    let minted = shares_after - shares;
    clog!(amount, shares, assets, shares_after, assets_after, minted);
    cvlr_assert!(exact(assets_after) == exact(assets) + exact(amount));
    if shares == assets {
        cvlr_assert!(minted == amount);
    } else {
        cvlr_assert!(exact(minted) == exact(amount) * exact(shares) / exact(assets));
    }
}

/// A plain deposit moves the amount from the user to the vault, and mints the
/// recorded shares to the user.
#[rule]
pub fn deposit_moves_amount_and_shares() {
    arbitrary_call!(accounts, amount, DEPOSIT);
    assume_user_is_not_vault!(accounts, DEPOSIT);
    let (shares, _) = shares_and_assets(&accounts[VAULT]);
    let held = tokens(&accounts[DEPOSIT.vault_assets]);
    let funds = tokens(&accounts[DEPOSIT.user_assets]);
    let owned = tokens(&accounts[DEPOSIT.user_shares]);
    let issued = supply(&accounts[DEPOSIT.shares_mint]);
    process_deposit(accounts, amount).unwrap();
    let (shares_after, _) = shares_and_assets(&accounts[VAULT]);
    let held_after = tokens(&accounts[DEPOSIT.vault_assets]);
    let funds_after = tokens(&accounts[DEPOSIT.user_assets]);
    let owned_after = tokens(&accounts[DEPOSIT.user_shares]);
    let issued_after = supply(&accounts[DEPOSIT.shares_mint]);
    clog!(amount, held, held_after, funds, funds_after);
    clog!(
        shares,
        shares_after,
        owned,
        owned_after,
        issued,
        issued_after
    );
    cvlr_assert!(held_after - held == amount);
    cvlr_assert!(funds - funds_after == amount);
    cvlr_assert!(owned_after - owned == shares_after - shares);
    cvlr_assert!(issued_after - issued == shares_after - shares);
}

/// Probe: a deposit is possible into a vault that records assets but has no
/// shares, the state a reward update leaves when no shares exist.
macro_rules! possible_without_shares {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            cvlr_assume!(shares == 0);
            cvlr_assume!(assets > 0);
            let result = $handler(accounts, amount);
            clog!(amount, shares, assets, result.is_ok());
            cvlr_satisfy!(result.is_ok());
        }
    };
}
possible_without_shares!(deposit_possible_without_shares, process_deposit, DEPOSIT);
possible_without_shares!(
    deposit_exact_possible_without_shares,
    process_deposit_exact,
    DEPOSIT
);
possible_without_shares!(
    fee_deposit_possible_without_shares,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
possible_without_shares!(
    fee_deposit_exact_possible_without_shares,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// Control for the probe: the same deposit into an empty vault.
macro_rules! possible_into_empty_vault {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            cvlr_assume!(shares == 0);
            cvlr_assume!(assets == 0);
            let result = $handler(accounts, amount);
            clog!(amount, shares, assets, result.is_ok());
            cvlr_satisfy!(result.is_ok());
        }
    };
}
possible_into_empty_vault!(deposit_possible_into_empty_vault, process_deposit, DEPOSIT);
possible_into_empty_vault!(
    deposit_exact_possible_into_empty_vault,
    process_deposit_exact,
    DEPOSIT
);
possible_into_empty_vault!(
    fee_deposit_possible_into_empty_vault,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
possible_into_empty_vault!(
    fee_deposit_exact_possible_into_empty_vault,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// Reaching the state of the probe: a donation, then a reward update by anyone,
/// takes a new vault to assets without shares.
#[rule]
pub fn donation_strands_assets_in_empty_vault() {
    arbitrary_call!(accounts, amount, UPDATE_REWARD);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    cvlr_assume!(shares == 0);
    cvlr_assume!(assets == 0);
    process_update_reward(accounts).unwrap();
    let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
    clog!(amount, shares, assets, shares_after, assets_after);
    cvlr_satisfy!(shares_after == 0 && assets_after > 0);
}

/// A deposit that lands after someone else's donation and reward update mints at
/// least the shares the user was quoted before it. Nothing lets the user state
/// that quote, so nothing else can protect it.
macro_rules! honours_earlier_quote {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            cvlr_assume!(shares > 0);
            let quote = with_vault(&accounts[VAULT], |vault| {
                vault.convert_assets_to_shares(amount)
            })
            .unwrap();
            let donation: u64 = nondet();
            cvlr_assume!(accounts[10].key != accounts[$at.vault_assets].key);
            assume_token_account(&accounts[10]);
            transfer_from_user(
                donation,
                &accounts[$at.vault_assets],
                &accounts[10],
                &accounts[$at.assets_mint],
                &accounts[11],
                &accounts[$at.token_program],
            )
            .unwrap();
            process_update_reward(accounts).unwrap();
            let (_, assets_between) = shares_and_assets(&accounts[VAULT]);
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let minted = tokens(&accounts[$at.user_shares]) - owned;
            clog!(
                amount,
                donation,
                shares,
                assets,
                assets_between,
                quote,
                minted
            );
            cvlr_assert!(minted >= quote);
        }
    };
}
honours_earlier_quote!(deposit_honours_earlier_quote, process_deposit, DEPOSIT);
honours_earlier_quote!(
    deposit_exact_honours_earlier_quote,
    process_deposit_exact,
    DEPOSIT
);

/// A redemption that lands after a slash pays at least what the user was quoted
/// before it.
#[rule]
pub fn redeem_honours_earlier_quote() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    cvlr_assume!(shares > 0);
    let quote = with_vault(&accounts[VAULT], |vault| {
        vault.convert_shares_to_assets(amount)
    })
    .unwrap();
    let slashed: u64 = nondet();
    let slash_accounts = [
        accounts[VAULT].clone(),
        accounts[REDEEM.vault_assets].clone(),
        accounts[10].clone(),
        accounts[REDEEM.assets_mint].clone(),
        accounts[11].clone(),
        accounts[REDEEM.token_program].clone(),
    ];
    assume_token_account(&accounts[10]);
    process_slash(&slash_accounts, slashed).unwrap();
    let (_, assets_between) = shares_and_assets(&accounts[VAULT]);
    process_redeem_shares(accounts, amount).unwrap();
    let (_, assets_after) = shares_and_assets(&accounts[VAULT]);
    let paid = assets_between - assets_after;
    clog!(amount, slashed, shares, assets, assets_between, quote, paid);
    cvlr_assert!(paid >= quote);
}

/// A plain deposit costs the user less than one share's price in rounding, at
/// the rate after the deposit.
#[rule]
pub fn deposit_loses_less_than_one_share() {
    arbitrary_call!(accounts, amount, DEPOSIT);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    process_deposit(accounts, amount).unwrap();
    let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
    let minted = shares_after - shares;
    clog!(amount, shares, assets, shares_after, assets_after, minted);
    cvlr_assert!(
        (exact(minted) + exact(1)) * exact(assets_after) > exact(amount) * exact(shares_after)
    );
}

/// A deposit that charges no fee is refused when the vault has one configured.
macro_rules! refused_when_fee_configured {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let rate = fee_rate(&accounts[VAULT]);
            cvlr_assume!(rate <= 10_000);
            $handler(accounts, amount).unwrap();
            clog!(amount, rate);
            cvlr_assert!(rate == 0);
        }
    };
}
refused_when_fee_configured!(
    deposit_refused_when_fee_configured,
    process_deposit,
    DEPOSIT
);
refused_when_fee_configured!(
    deposit_exact_refused_when_fee_configured,
    process_deposit_exact,
    DEPOSIT
);

/// In a vault at a price of one that holds what it records, after someone's donation and reward update, a
/// victim's shares are still worth what the vault took for them, less one unit.
macro_rules! keeps_value_after_donation {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            assume_separate_fee_account!(accounts, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            cvlr_assume!(shares > 0);
            cvlr_assume!(shares == assets);
            cvlr_assume!(tokens(&accounts[$at.vault_assets]) == assets);
            cvlr_assume!(supply(&accounts[$at.shares_mint]) == shares);
            let donation: u64 = nondet();
            cvlr_assume!(accounts[10].key != accounts[$at.vault_assets].key);
            assume_token_account(&accounts[10]);
            transfer_from_user(
                donation,
                &accounts[$at.vault_assets],
                &accounts[10],
                &accounts[$at.assets_mint],
                &accounts[11],
                &accounts[$at.token_program],
            )
            .unwrap();
            process_update_reward(accounts).unwrap();
            let (_, assets_between) = shares_and_assets(&accounts[VAULT]);
            let held = tokens(&accounts[$at.vault_assets]);
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let minted = tokens(&accounts[$at.user_shares]) - owned;
            let taken = tokens(&accounts[$at.vault_assets]) - held;
            let value = with_vault(&accounts[VAULT], |vault| {
                vault.convert_shares_to_assets(minted)
            })
            .unwrap();
            clog!(
                amount,
                donation,
                shares,
                assets,
                assets_between,
                minted,
                taken,
                value
            );
            cvlr_assert!(exact(value) + exact(1) >= exact(taken));
        }
    };
}
keeps_value_after_donation!(deposit_keeps_value_after_donation, process_deposit, DEPOSIT);
keeps_value_after_donation!(
    deposit_exact_keeps_value_after_donation,
    process_deposit_exact,
    DEPOSIT
);
keeps_value_after_donation!(
    fee_deposit_keeps_value_after_donation,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
keeps_value_after_donation!(
    fee_deposit_exact_keeps_value_after_donation,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// The same for material loss: of a payment of a million units or more, a victim
/// loses under one percent.
macro_rules! loses_under_one_percent_to_donation {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            assume_separate_fee_account!(accounts, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            cvlr_assume!(shares > 0);
            cvlr_assume!(shares == assets);
            cvlr_assume!(tokens(&accounts[$at.vault_assets]) == assets);
            cvlr_assume!(supply(&accounts[$at.shares_mint]) == shares);
            let donation: u64 = nondet();
            cvlr_assume!(accounts[10].key != accounts[$at.vault_assets].key);
            assume_token_account(&accounts[10]);
            transfer_from_user(
                donation,
                &accounts[$at.vault_assets],
                &accounts[10],
                &accounts[$at.assets_mint],
                &accounts[11],
                &accounts[$at.token_program],
            )
            .unwrap();
            process_update_reward(accounts).unwrap();
            let (_, assets_between) = shares_and_assets(&accounts[VAULT]);
            let held = tokens(&accounts[$at.vault_assets]);
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let minted = tokens(&accounts[$at.user_shares]) - owned;
            let taken = tokens(&accounts[$at.vault_assets]) - held;
            let value = with_vault(&accounts[VAULT], |vault| {
                vault.convert_shares_to_assets(minted)
            })
            .unwrap();
            clog!(
                amount,
                donation,
                shares,
                assets,
                assets_between,
                minted,
                taken,
                value
            );
            cvlr_assume!(taken >= 1_000_000);
            cvlr_assert!(exact(value) * exact(100) >= exact(taken) * exact(99));
        }
    };
}
loses_under_one_percent_to_donation!(
    deposit_loses_under_one_percent_to_donation,
    process_deposit,
    DEPOSIT
);
loses_under_one_percent_to_donation!(
    deposit_exact_loses_under_one_percent_to_donation,
    process_deposit_exact,
    DEPOSIT
);
loses_under_one_percent_to_donation!(
    fee_deposit_loses_under_one_percent_to_donation,
    process_deposit_with_fee,
    FEE_DEPOSIT
);

/// A deposit just before a reward update, redeemed just after it, earns nothing
/// from tokens that were in the vault's account before the deposit.
macro_rules! never_captures_earlier_rewards {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            let held = tokens(&accounts[$at.vault_assets]);
            cvlr_assume!(shares > 0);
            cvlr_assume!(held > assets);
            assume_separate_fee_account!(accounts, $at);
            let funds = tokens(&accounts[$at.user_assets]);
            // More tokens than a mint can issue cannot exist.
            cvlr_assume!((exact(held) + exact(funds)).is_u64());
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let minted = tokens(&accounts[$at.user_shares]) - owned;
            process_update_reward(accounts).unwrap();
            process_redeem_shares(&redeem_accounts!(accounts, $at), minted).unwrap();
            let funds_after = tokens(&accounts[$at.user_assets]);
            clog!(amount, shares, assets, held, minted, funds, funds_after);
            cvlr_assert!(funds_after <= funds);
        }
    };
}
never_captures_earlier_rewards!(
    deposit_never_captures_earlier_rewards,
    process_deposit,
    DEPOSIT
);
never_captures_earlier_rewards!(
    deposit_exact_never_captures_earlier_rewards,
    process_deposit_exact,
    DEPOSIT
);
never_captures_earlier_rewards!(
    fee_deposit_never_captures_earlier_rewards,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
never_captures_earlier_rewards!(
    fee_deposit_exact_never_captures_earlier_rewards,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// The same sequence in a vault that holds exactly what it records: with no
/// reward waiting, the reward update pays the depositor nothing.
macro_rules! gains_nothing_from_empty_update {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            let held = tokens(&accounts[$at.vault_assets]);
            cvlr_assume!(shares > 0);
            cvlr_assume!(held == assets);
            assume_separate_fee_account!(accounts, $at);
            let funds = tokens(&accounts[$at.user_assets]);
            // More tokens than a mint can issue cannot exist.
            cvlr_assume!((exact(held) + exact(funds)).is_u64());
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let minted = tokens(&accounts[$at.user_shares]) - owned;
            process_update_reward(accounts).unwrap();
            process_redeem_shares(&redeem_accounts!(accounts, $at), minted).unwrap();
            let funds_after = tokens(&accounts[$at.user_assets]);
            clog!(amount, shares, assets, held, minted, funds, funds_after);
            cvlr_assert!(funds_after <= funds);
        }
    };
}
gains_nothing_from_empty_update!(
    deposit_gains_nothing_from_empty_update,
    process_deposit,
    DEPOSIT
);
gains_nothing_from_empty_update!(
    deposit_exact_gains_nothing_from_empty_update,
    process_deposit_exact,
    DEPOSIT
);
gains_nothing_from_empty_update!(
    fee_deposit_gains_nothing_from_empty_update,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
gains_nothing_from_empty_update!(
    fee_deposit_exact_gains_nothing_from_empty_update,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// A deposit followed at once by redeeming its shares returns no more than was
/// paid.
macro_rules! then_redeem_never_profits {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            let (shares, assets) = shares_and_assets(&accounts[VAULT]);
            let funds = tokens(&accounts[$at.user_assets]);
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let minted = tokens(&accounts[$at.user_shares]) - owned;
            let funds_between = tokens(&accounts[$at.user_assets]);
            process_redeem_shares(&redeem_accounts!(accounts, $at), minted).unwrap();
            let funds_after = tokens(&accounts[$at.user_assets]);
            clog!(
                amount,
                shares,
                assets,
                minted,
                funds,
                funds_between,
                funds_after
            );
            cvlr_assert!(funds_after <= funds);
        }
    };
}
then_redeem_never_profits!(deposit_then_redeem_never_profits, process_deposit, DEPOSIT);
then_redeem_never_profits!(
    deposit_exact_then_redeem_never_profits,
    process_deposit_exact,
    DEPOSIT
);
then_redeem_never_profits!(
    fee_deposit_then_redeem_never_profits,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
then_redeem_never_profits!(
    fee_deposit_exact_then_redeem_never_profits,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// The assets booked for the shares of an exact deposit are at least the shares'
/// value: rounding goes against the depositor.
macro_rules! charges_full_share_value {
    ($rule:ident, $operation:ident) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault!(vault);
            let (shares, assets) = (vault.num_shares(), vault.num_assets());
            let amount: u64 = nondet();
            let effect = $operation(vault, amount).unwrap();
            let shares_to_user = effect.shares_to_user;
            let assets_to_vault = effect.assets_to_vault;
            clog!(amount, shares, assets, shares_to_user, assets_to_vault);
            cvlr_assert!(
                exact(assets_to_vault) * exact(shares) >= exact(shares_to_user) * exact(assets)
            );
        }
    };
}
charges_full_share_value!(
    deposit_exact_charges_full_share_value,
    vault_deposit_assets_exact
);
charges_full_share_value!(
    fee_deposit_exact_charges_full_share_value,
    vault_deposit_assets_with_fee_exact
);

/// A successful deposit was for a positive amount and minted at least one share.
macro_rules! rejects_zero {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let minted = tokens(&accounts[$at.user_shares]) - owned;
            clog!(amount, minted);
            cvlr_assert!(amount > 0);
            cvlr_assert!(minted > 0);
        }
    };
}
rejects_zero!(deposit_rejects_zero, process_deposit, DEPOSIT);
rejects_zero!(deposit_exact_rejects_zero, process_deposit_exact, DEPOSIT);
rejects_zero!(
    fee_deposit_rejects_zero,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
rejects_zero!(
    fee_deposit_exact_rejects_zero,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// No deposit takes tokens from the user without minting a share.
macro_rules! takes_nothing_for_no_shares {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let funds = tokens(&accounts[$at.user_assets]);
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let minted = tokens(&accounts[$at.user_shares]) - owned;
            let paid = funds - tokens(&accounts[$at.user_assets]);
            clog!(amount, minted, paid);
            cvlr_assert!(minted > 0 || paid == 0);
        }
    };
}
takes_nothing_for_no_shares!(
    deposit_takes_nothing_for_no_shares,
    process_deposit,
    DEPOSIT
);
takes_nothing_for_no_shares!(
    deposit_exact_takes_nothing_for_no_shares,
    process_deposit_exact,
    DEPOSIT
);
takes_nothing_for_no_shares!(
    fee_deposit_takes_nothing_for_no_shares,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
takes_nothing_for_no_shares!(
    fee_deposit_exact_takes_nothing_for_no_shares,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// Assets convert to shares at the current rate, rounded down.
#[rule]
pub fn assets_to_shares_matches_formula() {
    arbitrary_vault!(vault);
    let (shares, assets) = (vault.num_shares(), vault.num_assets());
    let amount: u64 = nondet();
    let converted = vault.convert_assets_to_shares(amount).unwrap();
    clog!(amount, shares, assets, converted);
    if assets == 0 {
        cvlr_assert!(converted == amount);
    } else {
        cvlr_assert!(exact(converted) == exact(amount) * exact(shares) / exact(assets));
    }
}

/// Shares convert to assets at the current rate, rounded down.
#[rule]
pub fn shares_to_assets_matches_formula() {
    arbitrary_vault!(vault);
    let (shares, assets) = (vault.num_shares(), vault.num_assets());
    cvlr_assume!(shares > 0);
    let amount: u64 = nondet();
    let converted = vault.convert_shares_to_assets(amount).unwrap();
    clog!(amount, shares, assets, converted);
    cvlr_assert!(exact(converted) == exact(amount) * exact(assets) / exact(shares));
}

/// Shares the vault has recorded always convert, to at most every asset, and to
/// every asset exactly when they are all the shares.
#[rule]
pub fn recorded_shares_convert_within_assets() {
    arbitrary_vault!(vault);
    let (shares, assets) = (vault.num_shares(), vault.num_assets());
    let amount: u64 = nondet();
    cvlr_assume!(shares > 0);
    cvlr_assume!(amount <= shares);
    let result = vault.convert_shares_to_assets(amount);
    clog!(amount, shares, assets, result.is_ok());
    cvlr_assert!(result.is_ok());
    let converted = result.unwrap();
    clog!(converted);
    cvlr_assert!(converted <= assets);
    cvlr_assert!((converted == assets) == (amount == shares));
}

/// Converting to shares and back never gains.
#[rule]
pub fn conversion_round_trip_never_gains() {
    arbitrary_vault!(vault);
    let amount: u64 = nondet();
    let converted = vault.convert_assets_to_shares(amount).unwrap();
    let back = vault.convert_shares_to_assets(converted).unwrap();
    clog!(
        vault.num_shares(),
        vault.num_assets(),
        amount,
        converted,
        back
    );
    cvlr_assert!(back <= amount);
}

/// The conversion never pays less for more.
macro_rules! is_monotone {
    ($rule:ident, $convert:ident) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault!(vault);
            let (less, more): (u64, u64) = (nondet(), nondet());
            cvlr_assume!(less <= more);
            let from_less = vault.$convert(less).unwrap();
            let from_more = vault.$convert(more).unwrap();
            clog!(
                vault.num_shares(),
                vault.num_assets(),
                less,
                more,
                from_less,
                from_more
            );
            cvlr_assert!(from_less <= from_more);
        }
    };
}
is_monotone!(assets_to_shares_is_monotone, convert_assets_to_shares);
is_monotone!(shares_to_assets_is_monotone, convert_shares_to_assets);

/// Two vaults with the same counts and fee rate.
macro_rules! twin_vaults {
    ($one:ident, $other:ident) => {
        arbitrary_vault!($one);
        arbitrary_vault!($other);
        cvlr_assume!($one.num_shares() == $other.num_shares());
        cvlr_assume!($one.num_assets() == $other.num_assets());
        cvlr_assume!(u64::from($one.fee_bps) == u64::from($other.fee_bps));
    };
}

/// The exact deposit mints the same shares as the plain one, for no more
/// assets, and at a price of one the two agree entirely.
#[rule]
pub fn exact_deposit_agrees_with_plain() {
    twin_vaults!(plain, exact_vault);
    let (shares, assets) = (plain.num_shares(), plain.num_assets());
    let amount: u64 = nondet();
    let p = vault_deposit_assets(plain, amount).unwrap();
    let e = vault_deposit_assets_exact(exact_vault, amount).unwrap();
    clog!(amount, shares, assets);
    clog!(
        p.shares_to_user,
        e.shares_to_user,
        p.assets_to_vault,
        e.assets_to_vault
    );
    cvlr_assert!(e.shares_to_user == p.shares_to_user);
    cvlr_assert!(e.assets_to_vault <= p.assets_to_vault);
    if shares == assets {
        cvlr_assert!(e.assets_to_vault == p.assets_to_vault);
        cvlr_assert!(exact_vault.num_shares() == plain.num_shares());
        cvlr_assert!(exact_vault.num_assets() == plain.num_assets());
    }
}

/// With no fee configured, a fee deposit does what its feeless counterpart does.
macro_rules! agrees_without_fee {
    ($rule:ident, $feeless:ident, $charged:ident) => {
        #[rule]
        pub fn $rule() {
            twin_vaults!(feeless, charged);
            cvlr_assume!(u64::from(charged.fee_bps) == 0);
            let (shares, assets) = (feeless.num_shares(), feeless.num_assets());
            let amount: u64 = nondet();
            let f = $feeless(feeless, amount).unwrap();
            let c = $charged(charged, amount).unwrap();
            clog!(amount, shares, assets);
            clog!(
                f.shares_to_user,
                c.shares_to_user,
                f.assets_to_vault,
                c.assets_to_vault
            );
            clog!(c.assets_to_fee, feeless.num_shares(), charged.num_shares());
            clog!(feeless.num_assets(), charged.num_assets());
            cvlr_assert!(c.assets_to_fee == 0);
            cvlr_assert!(c.shares_to_user == f.shares_to_user);
            cvlr_assert!(c.assets_to_vault == f.assets_to_vault);
            cvlr_assert!(charged.num_shares() == feeless.num_shares());
            cvlr_assert!(charged.num_assets() == feeless.num_assets());
        }
    };
}
agrees_without_fee!(
    fee_deposit_agrees_without_fee,
    vault_deposit_assets,
    vault_deposit_assets_with_fee
);
agrees_without_fee!(
    fee_deposit_exact_agrees_without_fee,
    vault_deposit_assets_exact,
    vault_deposit_assets_with_fee_exact
);

/// In a vault that has shares, or is empty, a deposit worth at least one share
/// that fits the counters never returns an error.
macro_rules! never_errs_when_solvent {
    ($rule:ident, $operation:ident) => {
        #[rule]
        pub fn $rule() {
            arbitrary_vault!(vault);
            let (shares, assets) = (vault.num_shares(), vault.num_assets());
            cvlr_assume!(shares > 0 || assets == 0);
            let amount: u64 = nondet();
            cvlr_assume!(amount > 0);
            cvlr_assume!(exact(amount) * exact(shares) >= exact(assets));
            cvlr_assume!((exact(assets) + exact(amount)).is_u64());
            let result = $operation(vault, amount);
            clog!(amount, shares, assets, result.is_ok());
            cvlr_assert!(result.is_ok());
        }
    };
}
never_errs_when_solvent!(deposit_never_errs_when_solvent, vault_deposit_assets);
never_errs_when_solvent!(
    deposit_exact_never_errs_when_solvent,
    vault_deposit_assets_exact
);

/// Control for the rules above: the operation does return an error for a
/// deposit worth less than one share.
#[rule]
pub fn deposit_errs_below_one_share() {
    arbitrary_vault!(vault);
    let amount: u64 = nondet();
    cvlr_assume!(amount > 0);
    let (shares, assets) = (vault.num_shares(), vault.num_assets());
    let result = vault_deposit_assets(vault, amount);
    clog!(amount, shares, assets, result.is_err());
    cvlr_satisfy!(result.is_err());
}
