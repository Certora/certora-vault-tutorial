//! Where each handler reads each account in the slice it is given.
//!
//! The positions are the order of the `next_account_info` calls in the
//! handler's `load` function (`loaders/vault_loaders.rs`,
//! `loaders/vault_with_fee_loaders.rs`). A rule builds one slice of nondet
//! accounts, passes it to the handler, and reads the same positions.

/// `DepositContext::load`: `process_deposit`, `process_deposit_exact`.
pub mod deposit {
    pub const VAULT: usize = 0;
    pub const VAULT_ASSETS: usize = 1;
    pub const ASSETS_MINT: usize = 2;
    pub const SHARES_MINT: usize = 3;
    pub const USER_ASSETS: usize = 4;
    pub const AUTHORITY: usize = 5;
    pub const USER_SHARES: usize = 6;
    pub const TOKEN_PROGRAM: usize = 7;
}

/// `DepositWithFeeContext::load`: `process_deposit_with_fee`,
/// `process_deposit_with_fee_exact`.
pub mod deposit_with_fee {
    pub const VAULT: usize = 0;
    pub const VAULT_ASSETS: usize = 1;
    pub const FEE_ACCOUNT: usize = 2;
    pub const ASSETS_MINT: usize = 3;
    pub const SHARES_MINT: usize = 4;
    pub const USER_ASSETS: usize = 5;
    pub const AUTHORITY: usize = 6;
    pub const USER_SHARES: usize = 7;
    pub const TOKEN_PROGRAM: usize = 8;
}

/// `RedeemSharesContext::load`: `process_redeem_shares`.
pub mod redeem {
    pub const VAULT: usize = 0;
    pub const VAULT_ASSETS: usize = 1;
    pub const ASSETS_MINT: usize = 2;
    pub const SHARES_MINT: usize = 3;
    pub const USER_SHARES: usize = 4;
    pub const AUTHORITY: usize = 5;
    pub const USER_ASSETS: usize = 6;
    pub const TOKEN_PROGRAM: usize = 7;
}

/// `UpdateRewardContext::load`: `process_update_reward`.
pub mod update_reward {
    pub const VAULT: usize = 0;
    pub const VAULT_ASSETS: usize = 1;
}

/// `SlashContext::load`: `process_slash`.
pub mod slash {
    pub const VAULT: usize = 0;
    pub const VAULT_ASSETS: usize = 1;
    pub const DESTINATION: usize = 2;
    pub const ASSETS_MINT: usize = 3;
    pub const AUTHORITY: usize = 4;
    pub const TOKEN_PROGRAM: usize = 5;
}
