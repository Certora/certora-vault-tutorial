//! Shared trait impls for the program's own types.

use crate::operations::VaultEffect;
use crate::state::Vault;
use crate::VaultError;
use cvlr::log::cvlr_log_with;
use cvlr::nondet::nondet;
use cvlr_solana::cvlr_nondet_pubkey;

/// An arbitrary vault. No field is constrained: a rule states what it assumes.
impl cvlr::nondet::Nondet for Vault {
    fn nondet() -> Self {
        Self {
            admin: cvlr_nondet_pubkey(),
            slash_admin: cvlr_nondet_pubkey(),
            shares_mint: cvlr_nondet_pubkey(),
            vault_shares_mint_bump: nondet(),
            assets_mint: cvlr_nondet_pubkey(),
            shares: nondet::<u64>().into(),
            assets: nondet::<u64>().into(),
            fee_bps: nondet::<u64>().into(),
            fee_amount: nondet::<u64>().into(),
            fee_token_account: cvlr_nondet_pubkey(),
            vault_assets_account: cvlr_nondet_pubkey(),
            vault_assets_account_bump: nondet(),
        }
    }
}

impl cvlr::log::CvlrLog for Vault {
    #[inline(always)]
    fn log(&self, tag: &str, logger: &mut cvlr::log::CvlrLogger) {
        logger.log_scope_start(tag);
        cvlr_log_with("num_shares", &self.num_shares(), logger);
        cvlr_log_with("num_assets", &self.num_assets(), logger);
        cvlr_log_with("fee_bps", &u64::from(self.fee_bps), logger);
        cvlr_log_with("fee_amount", &self.fee_amount(), logger);
        logger.log_scope_end(tag);
    }
}

impl cvlr::log::CvlrLog for VaultEffect {
    #[inline(always)]
    fn log(&self, tag: &str, logger: &mut cvlr::log::CvlrLogger) {
        logger.log_scope_start(tag);
        cvlr_log_with("assets_to_fee", &self.assets_to_fee, logger);
        cvlr_log_with("assets_to_user", &self.assets_to_user, logger);
        cvlr_log_with("assets_to_vault", &self.assets_to_vault, logger);
        cvlr_log_with("shares_to_burn", &self.shares_to_burn, logger);
        cvlr_log_with("shares_to_user", &self.shares_to_user, logger);
        logger.log_scope_end(tag);
    }
}

impl cvlr::log::CvlrLog for VaultError {
    #[inline(always)]
    fn log(&self, _tag: &str, logger: &mut cvlr::log::CvlrLogger) {
        match self {
            VaultError::Unspecified => logger.log("Unspecified"),
            VaultError::MathOverflow => logger.log("MathOverflow"),
            VaultError::GuardFail => logger.log("GuardFail"),
            VaultError::SelfTransfer => logger.log("SelfTransfer"),
        }
    }
}

/// The `Vault` an account holds, viewed in place exactly as the program's own
/// `VaultInfo::get` views it (`bytemuck` over the first `size_of::<Vault>()` bytes of the
/// account data), without `VaultInfo`'s validation. Nothing is copied or decoded, so what a
/// rule reads is the bytes the handler writes. Panics (the path is pruned) when the account
/// data is shorter than a `Vault`, as `VaultInfo::get` does. The borrow must be dropped before
/// a handler runs, because the handler borrows the same data mutably.
#[inline(always)]
pub fn vault_of<'a>(
    vault_account: &'a solana_program::account_info::AccountInfo,
) -> core::cell::Ref<'a, Vault> {
    let data = vault_account.try_borrow_data().unwrap();
    core::cell::Ref::map(data, |data| {
        bytemuck::from_bytes::<Vault>(&data[0..core::mem::size_of::<Vault>()])
    })
}

/// Exactly the accounts `crate::processor::<handler>` takes, on the heap: one
/// `cvlr_solana::cvlr_new_account_info()` per account (the same constructor
/// `cvlr_deserialize_nondet_accounts` uses for each of its 16). Measured in the protocol
/// component's round 1: a handler-level rule on this array took a fraction of the solver time
/// of the same rule on the 16-account array.
///
/// `certora_handler_accounts!(process_deposit)` evaluates to a `Box<[AccountInfo; N]>`; pass
/// `&array[..]` to the handler and `core::mem::forget(array)` as the rule's last line.
/// Positions: see the `load` functions in `crate::loaders`.
#[macro_export]
macro_rules! certora_handler_accounts {
    (process_deposit) => { $crate::certora_handler_accounts!(@8) };
    (process_deposit_exact) => { $crate::certora_handler_accounts!(@8) };
    (process_deposit_with_fee) => { $crate::certora_handler_accounts!(@9) };
    (process_deposit_with_fee_exact) => { $crate::certora_handler_accounts!(@9) };
    (process_redeem_shares) => { $crate::certora_handler_accounts!(@8) };
    (process_update_reward) => {
        ::std::boxed::Box::new([
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
        ])
    };
    (process_slash) => {
        ::std::boxed::Box::new([
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
        ])
    };
    (@8) => {
        ::std::boxed::Box::new([
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
        ])
    };
    (@9) => {
        ::std::boxed::Box::new([
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
            ::cvlr_solana::cvlr_new_account_info(),
        ])
    };
}
