//! The rules for the `redeem` component: `process_redeem_shares`.

use cvlr::prelude::*;

use super::invariants::state::*;
use crate::{processor::process_redeem_shares, state::Vault};

/// Exactly the redeemed shares leave the recorded count, the supply and the
/// user's account.
#[rule]
pub fn redeem_burns_shares_redeemed() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, _) = shares_and_assets(&accounts[VAULT]);
    let issued = supply(&accounts[REDEEM.shares_mint]);
    let owned = tokens(&accounts[REDEEM.user_shares]);
    process_redeem_shares(accounts, amount).unwrap();
    let (shares_after, _) = shares_and_assets(&accounts[VAULT]);
    let issued_after = supply(&accounts[REDEEM.shares_mint]);
    let owned_after = tokens(&accounts[REDEEM.user_shares]);
    clog!(
        amount,
        shares,
        shares_after,
        issued,
        issued_after,
        owned,
        owned_after
    );
    cvlr_assert!(shares - shares_after == amount);
    cvlr_assert!(issued - issued_after == amount);
    cvlr_assert!(owned - owned_after == amount);
}

/// Recorded assets fall by exactly the tokens the vault's account pays out, and
/// the user receives all of them.
#[rule]
pub fn redeem_debits_tokens_paid() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let held = tokens(&accounts[REDEEM.vault_assets]);
    let funds = tokens(&accounts[REDEEM.user_assets]);
    process_redeem_shares(accounts, amount).unwrap();
    let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
    let held_after = tokens(&accounts[REDEEM.vault_assets]);
    let funds_after = tokens(&accounts[REDEEM.user_assets]);
    clog!(amount, shares, assets, shares_after, assets_after);
    clog!(held, held_after, funds, funds_after);
    cvlr_assert!(held - held_after == assets - assets_after);
    cvlr_assert!(funds_after - funds == assets - assets_after);
}

/// The payout is the shares' pro-rata value, rounded down.
#[rule]
pub fn redeem_pays_pro_rata_rounded_down() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let funds = tokens(&accounts[REDEEM.user_assets]);
    process_redeem_shares(accounts, amount).unwrap();
    let paid = tokens(&accounts[REDEEM.user_assets]) - funds;
    clog!(amount, shares, assets, paid);
    let value = exact(amount) * exact(assets);
    cvlr_assert!(exact(paid) * exact(shares) <= value);
    cvlr_assert!(shares == 0 || (exact(paid) + exact(1)) * exact(shares) > value);
}

/// Assets per share, for the shares that remain, never fall.
#[rule]
pub fn redeem_keeps_price_of_remaining_shares() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    process_redeem_shares(accounts, amount).unwrap();
    let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
    clog!(amount, shares, assets, shares_after, assets_after);
    cvlr_assert!(exact(assets_after) * exact(shares) >= exact(assets) * exact(shares_after));
}

/// A redemption pays at least one asset for every share.
#[rule]
pub fn redeem_pays_at_least_one_asset_per_share() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let funds = tokens(&accounts[REDEEM.user_assets]);
    process_redeem_shares(accounts, amount).unwrap();
    let paid = tokens(&accounts[REDEEM.user_assets]) - funds;
    clog!(amount, shares, assets, paid);
    cvlr_assert!(paid >= amount);
}

/// A successful redemption was for at most the recorded shares, and at most the
/// shares in the account it burned from.
#[rule]
pub fn redeem_refuses_more_than_recorded_or_owned() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let owned = tokens(&accounts[REDEEM.user_shares]);
    process_redeem_shares(accounts, amount).unwrap();
    clog!(amount, shares, assets, owned);
    cvlr_assert!(amount <= shares);
    cvlr_assert!(amount <= owned);
}

/// Redeeming the last shares pays out every recorded asset.
#[rule]
pub fn redeem_of_last_shares_empties_vault() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    cvlr_assume!(shares > 0);
    cvlr_assume!(amount == shares);
    let funds = tokens(&accounts[REDEEM.user_assets]);
    process_redeem_shares(accounts, amount).unwrap();
    let (shares_after, assets_after) = shares_and_assets(&accounts[VAULT]);
    let paid = tokens(&accounts[REDEEM.user_assets]) - funds;
    clog!(amount, shares, assets, shares_after, assets_after, paid);
    cvlr_assert!(shares_after == 0);
    cvlr_assert!(assets_after == 0);
    cvlr_assert!(paid == assets);
}

/// Probe: a holder can redeem the whole supply.
#[rule]
pub fn redeem_of_whole_supply_possible() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    cvlr_assume!(shares > 0);
    cvlr_assume!(amount == shares);
    cvlr_assume!(assets > shares);
    let result = process_redeem_shares(accounts, amount);
    clog!(amount, shares, assets, result.is_ok());
    cvlr_satisfy!(result.is_ok());
}

/// Two redemptions in a row pay no more than one of the same total was quoted.
#[rule]
pub fn redeem_split_never_gains() {
    arbitrary_call!(accounts, amount, REDEEM);
    let second: u64 = nondet();
    cvlr_assume!((exact(amount) + exact(second)).is_u64());
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    cvlr_assume!(shares > 0);
    let together = with_vault(&accounts[VAULT], |vault| {
        vault.convert_shares_to_assets(amount + second)
    })
    .unwrap();
    let funds = tokens(&accounts[REDEEM.user_assets]);
    process_redeem_shares(accounts, amount).unwrap();
    process_redeem_shares(accounts, second).unwrap();
    let paid = tokens(&accounts[REDEEM.user_assets]) - funds;
    clog!(amount, second, shares, assets, together, paid);
    cvlr_assert!(paid <= together);
}

/// With the right accounts, a redemption of some of the recorded shares never
/// returns an error.
#[rule]
pub fn redeem_within_shares_never_errs() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    cvlr_assume!(amount > 0);
    cvlr_assume!(amount <= shares);
    {
        let data = accounts[VAULT].data.borrow();
        let vault: &Vault = bytemuck::from_bytes(&data[..core::mem::size_of::<Vault>()]);
        cvlr_assume!(vault.assets_mint != vault.shares_mint);
        cvlr_assume!(vault.assets_mint == *accounts[REDEEM.assets_mint].key);
        cvlr_assume!(vault.shares_mint == *accounts[REDEEM.shares_mint].key);
        cvlr_assume!(vault.vault_assets_account == *accounts[REDEEM.vault_assets].key);
    }
    cvlr_assume!(accounts[REDEEM.authority].is_signer);
    cvlr_assume!(*accounts[REDEEM.token_program].key == spl_token::ID);
    cvlr_assume!(accounts[REDEEM.user_assets].key != accounts[REDEEM.vault_assets].key);
    let result = process_redeem_shares(accounts, amount);
    clog!(amount, shares, assets, result.is_ok());
    cvlr_assert!(result.is_ok());
}

/// Control for `redeem_within_shares_never_errs`: the handler does return an
/// error for more shares than the vault records.
#[rule]
pub fn redeem_beyond_shares_errs() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    cvlr_assume!(amount > shares);
    let result = process_redeem_shares(accounts, amount);
    clog!(amount, shares, assets, result.is_err());
    cvlr_satisfy!(result.is_err());
}

/// A vault that records assets but no shares pays nobody.
#[rule]
pub fn redeem_without_shares_never_succeeds() {
    arbitrary_call!(accounts, amount, REDEEM);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    cvlr_assume!(shares == 0);
    cvlr_assume!(assets > 0);
    let result = process_redeem_shares(accounts, amount);
    clog!(amount, shares, assets, result.is_ok());
    cvlr_assert!(result.is_err());
}

/// Redeeming no shares pays nothing.
#[rule]
pub fn redeem_of_zero_pays_nothing() {
    arbitrary_call!(accounts, amount, REDEEM);
    cvlr_assume!(amount == 0);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let held = tokens(&accounts[REDEEM.vault_assets]);
    process_redeem_shares(accounts, amount).unwrap();
    let held_after = tokens(&accounts[REDEEM.vault_assets]);
    clog!(shares, assets, held, held_after);
    cvlr_assert!(held_after == held);
}

/// A successful redemption had its authority's signature. SPL Token compares
/// that authority with the owner of the shares account.
#[rule]
pub fn redeem_requires_authority_signature() {
    arbitrary_call!(accounts, amount, REDEEM);
    process_redeem_shares(accounts, amount).unwrap();
    let signed = accounts[REDEEM.authority].is_signer;
    clog!(amount, signed);
    cvlr_assert!(signed);
}
