//! The rules for the `fee` component: `process_deposit_with_fee`,
//! `process_deposit_with_fee_exact` and the operation `vault_collect_fee`.
//! `processor/collect_fee.rs` is not declared in `processor/mod.rs`, so there is
//! no compiled handler that collects the fee. Claims about "every deposit
//! variant" are in `deposit`.

use cvlr::{nondet::havoc::alloc_mut_ref_havoced, prelude::*};

use super::invariants::state::*;
use crate::{operations::*, processor::*, state::Vault};

const ONE_IN_BPS: u64 = 10_000;

/// Recorded assets grow by exactly the tokens the vault's account receives.
macro_rules! credits_tokens_received {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            assume_separate_fee_account!(accounts, $at);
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
    fee_deposit_credits_tokens_received,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
credits_tokens_received!(
    fee_deposit_exact_credits_tokens_received,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// Recorded shares grow by exactly the shares minted to the user.
macro_rules! records_shares_minted {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let (shares, _) = shares_and_assets(&accounts[VAULT]);
            let owned = tokens(&accounts[$at.user_shares]);
            $handler(accounts, amount).unwrap();
            let (shares_after, _) = shares_and_assets(&accounts[VAULT]);
            let owned_after = tokens(&accounts[$at.user_shares]);
            clog!(amount, shares, shares_after, owned, owned_after);
            cvlr_assert!(owned_after - owned == shares_after - shares);
        }
    };
}
records_shares_minted!(
    fee_deposit_records_shares_minted,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
records_shares_minted!(
    fee_deposit_exact_records_shares_minted,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// The fee goes to the fee account and is recorded nowhere else: what the user
/// pays is what the two accounts receive, and the stored fee does not change.
macro_rules! sends_fee_to_fee_account {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            assume_separate_fee_account!(accounts, $at);
            let stored = with_vault(&accounts[VAULT], |vault| vault.fee_amount());
            let funds = tokens(&accounts[$at.user_assets]);
            let held = tokens(&accounts[$at.vault_assets]);
            let fees = tokens(&accounts[$at.fee_account]);
            $handler(accounts, amount).unwrap();
            let stored_after = with_vault(&accounts[VAULT], |vault| vault.fee_amount());
            let paid = funds - tokens(&accounts[$at.user_assets]);
            let net = tokens(&accounts[$at.vault_assets]) - held;
            let fee = tokens(&accounts[$at.fee_account]) - fees;
            clog!(amount, paid, net, fee, stored, stored_after);
            cvlr_assert!(exact(paid) == exact(net) + exact(fee));
            cvlr_assert!(stored_after == stored);
        }
    };
}
sends_fee_to_fee_account!(
    fee_deposit_sends_fee_to_fee_account,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
sends_fee_to_fee_account!(
    fee_deposit_exact_sends_fee_to_fee_account,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// A fee deposit takes the whole amount, sends the configured rate of it,
/// rounded down, to the fee account, and mints shares for the rest.
#[rule]
pub fn fee_deposit_charges_rate_and_mints_for_rest() {
    arbitrary_call!(accounts, amount, FEE_DEPOSIT);
    assume_user_is_not_vault!(accounts, FEE_DEPOSIT);
    assume_separate_fee_account!(accounts, FEE_DEPOSIT);
    let (shares, assets) = shares_and_assets(&accounts[VAULT]);
    let rate = fee_rate(&accounts[VAULT]);
    let funds = tokens(&accounts[FEE_DEPOSIT.user_assets]);
    let held = tokens(&accounts[FEE_DEPOSIT.vault_assets]);
    let fees = tokens(&accounts[FEE_DEPOSIT.fee_account]);
    let owned = tokens(&accounts[FEE_DEPOSIT.user_shares]);
    process_deposit_with_fee(accounts, amount).unwrap();
    let paid = funds - tokens(&accounts[FEE_DEPOSIT.user_assets]);
    let net = tokens(&accounts[FEE_DEPOSIT.vault_assets]) - held;
    let fee = tokens(&accounts[FEE_DEPOSIT.fee_account]) - fees;
    let minted = tokens(&accounts[FEE_DEPOSIT.user_shares]) - owned;
    clog!(amount, rate, shares, assets);
    clog!(paid, net, fee, minted);
    cvlr_assert!(paid == amount);
    cvlr_assert!(exact(fee) == exact(amount) * exact(rate) / exact(ONE_IN_BPS));
    cvlr_assert!(exact(net) + exact(fee) == exact(amount));
    if shares == assets {
        cvlr_assert!(minted == net);
    } else {
        cvlr_assert!(exact(minted) == exact(net) * exact(shares) / exact(assets));
    }
}

/// Recorded assets grow by the payment without the fee.
macro_rules! keeps_fee_out_of_assets {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            assume_user_is_not_vault!(accounts, $at);
            assume_separate_fee_account!(accounts, $at);
            let (_, assets) = shares_and_assets(&accounts[VAULT]);
            let funds = tokens(&accounts[$at.user_assets]);
            let fees = tokens(&accounts[$at.fee_account]);
            $handler(accounts, amount).unwrap();
            let (_, assets_after) = shares_and_assets(&accounts[VAULT]);
            let paid = funds - tokens(&accounts[$at.user_assets]);
            let fee = tokens(&accounts[$at.fee_account]) - fees;
            let recorded = assets_after - assets;
            clog!(amount, paid, fee, recorded);
            cvlr_assert!(exact(recorded) + exact(fee) <= exact(paid));
        }
    };
}
keeps_fee_out_of_assets!(
    fee_deposit_keeps_fee_out_of_assets,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
keeps_fee_out_of_assets!(
    fee_deposit_exact_keeps_fee_out_of_assets,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// A successful fee deposit had a fee account that is not the vault's own asset
/// account.
macro_rules! requires_separate_fee_account {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            $handler(accounts, amount).unwrap();
            let distinct = accounts[$at.fee_account].key != accounts[$at.vault_assets].key;
            clog!(amount, distinct);
            cvlr_assert!(distinct);
        }
    };
}
requires_separate_fee_account!(
    fee_deposit_requires_separate_fee_account,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
requires_separate_fee_account!(
    fee_deposit_exact_requires_separate_fee_account,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// For the same net assets and the same shares, the two variants charge the same
/// fee.
#[rule]
pub fn fee_variants_charge_same_fee() {
    let plain: &mut Vault = alloc_mut_ref_havoced();
    let exact_vault: &mut Vault = alloc_mut_ref_havoced();
    cvlr_assume!(plain.num_shares() == exact_vault.num_shares());
    cvlr_assume!(plain.num_assets() == exact_vault.num_assets());
    cvlr_assume!(plain.num_shares() <= plain.num_assets());
    cvlr_assume!(u64::from(plain.fee_bps) == u64::from(exact_vault.fee_bps));
    let amount: u64 = nondet();
    let rate = u64::from(plain.fee_bps);
    let (shares, assets) = (plain.num_shares(), plain.num_assets());
    let p = vault_deposit_assets_with_fee(plain, amount).unwrap();
    let e = vault_deposit_assets_with_fee_exact(exact_vault, amount).unwrap();
    cvlr_assume!(p.assets_to_vault == e.assets_to_vault);
    cvlr_assume!(p.shares_to_user == e.shares_to_user);
    clog!(amount, rate, shares, assets);
    clog!(
        p.assets_to_vault,
        p.shares_to_user,
        p.assets_to_fee,
        e.assets_to_fee
    );
    cvlr_assert!(p.assets_to_fee == e.assets_to_fee);
}

/// Splitting a fee deposit in two never lowers the fee.
macro_rules! split_never_lowers_fee {
    ($rule:ident, $operation:ident) => {
        #[rule]
        pub fn $rule() {
            let whole: &mut Vault = alloc_mut_ref_havoced();
            let split: &mut Vault = alloc_mut_ref_havoced();
            cvlr_assume!(whole.num_shares() == split.num_shares());
            cvlr_assume!(whole.num_assets() == split.num_assets());
            cvlr_assume!(whole.num_shares() <= whole.num_assets());
            cvlr_assume!(u64::from(whole.fee_bps) == u64::from(split.fee_bps));
            let (first, second): (u64, u64) = (nondet(), nondet());
            cvlr_assume!((exact(first) + exact(second)).is_u64());
            let rate = u64::from(whole.fee_bps);
            let (shares, assets) = (whole.num_shares(), whole.num_assets());
            let one = $operation(whole, first + second).unwrap();
            let a = $operation(split, first).unwrap();
            let b = $operation(split, second).unwrap();
            clog!(first, second, rate, shares, assets);
            clog!(one.assets_to_fee, a.assets_to_fee, b.assets_to_fee);
            clog!(one.assets_to_vault, a.assets_to_vault, b.assets_to_vault);
            cvlr_assert!(
                exact(a.assets_to_fee) + exact(b.assets_to_fee) >= exact(one.assets_to_fee)
            );
        }
    };
}
split_never_lowers_fee!(
    fee_deposit_split_never_lowers_fee,
    vault_deposit_assets_with_fee
);
split_never_lowers_fee!(
    fee_deposit_exact_split_never_lowers_fee,
    vault_deposit_assets_with_fee_exact
);

/// The user pays no more than they offered, fee included, and the fee is no more
/// than the payment.
macro_rules! takes_at_most_offered {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let rate = fee_rate(&accounts[VAULT]);
            let funds = tokens(&accounts[$at.user_assets]);
            assume_user_is_not_vault!(accounts, $at);
            assume_separate_fee_account!(accounts, $at);
            let fees = tokens(&accounts[$at.fee_account]);
            $handler(accounts, amount).unwrap();
            let paid = funds - tokens(&accounts[$at.user_assets]);
            let fee = tokens(&accounts[$at.fee_account]) - fees;
            clog!(amount, rate, paid, fee);
            cvlr_assert!(paid <= amount);
            cvlr_assert!(fee <= paid);
        }
    };
}
takes_at_most_offered!(
    fee_deposit_takes_at_most_offered,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
takes_at_most_offered!(
    fee_deposit_exact_takes_at_most_offered,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// A fee deposit is refused when the configured rate is above 100%.
macro_rules! refuses_rate_above_one {
    ($rule:ident, $handler:ident, $at:expr) => {
        #[rule]
        pub fn $rule() {
            arbitrary_call!(accounts, amount, $at);
            let rate = fee_rate(&accounts[VAULT]);
            $handler(accounts, amount).unwrap();
            clog!(amount, rate);
            cvlr_assert!(rate <= ONE_IN_BPS);
        }
    };
}
refuses_rate_above_one!(
    fee_deposit_refuses_rate_above_one,
    process_deposit_with_fee,
    FEE_DEPOSIT
);
refuses_rate_above_one!(
    fee_deposit_exact_refuses_rate_above_one,
    process_deposit_with_fee_exact,
    FEE_DEPOSIT
);

/// Collecting the stored fee pays out exactly that fee, clears it, and touches
/// neither shares, assets nor the fee rate.
#[rule]
pub fn collect_fee_pays_stored_fee_once() {
    let vault: &mut Vault = alloc_mut_ref_havoced();
    let (shares, assets, stored) = (vault.num_shares(), vault.num_assets(), vault.fee_amount());
    let rate = u64::from(vault.fee_bps);
    let effect = vault_collect_fee(vault).unwrap();
    let (paid, left) = (effect.assets_to_user, vault.fee_amount());
    clog!(shares, assets, rate, stored, paid, left);
    cvlr_assert!(paid == stored);
    cvlr_assert!(left == 0);
    cvlr_assert!(vault.num_shares() == shares);
    cvlr_assert!(vault.num_assets() == assets);
    cvlr_assert!(u64::from(vault.fee_bps) == rate);
}
