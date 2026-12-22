//! The base case and steps that prove `invariants::solvent`.

use super::invariants::*;
use crate::state::Vault;
use cvlr::prelude::*;
use cvlr_solana::cvlr_deserialize_nondet_accounts;

/// Base case. The program has no creation instruction, so the base is its only constructor.
#[rule]
pub fn solvent_base_new() {
    let t = Totals::of(&Vault::new());
    clog!(t.shares, t.assets);
    cvlr_assert!(solvent(&t));
}

macro_rules! preserves_solvent {
    ($rule:ident, $run:ident) => {
        #[rule]
        pub fn $rule() {
            let accs = Box::new(cvlr_deserialize_nondet_accounts());
            let pre = totals(&accs[0]);
            cvlr_assume!(solvent(&pre));
            $run(&accs[..]);
            let post = totals(&accs[0]);
            clog!(pre.shares, pre.assets, post.shares, post.assets);
            cvlr_assert!(solvent(&post));
            core::mem::forget(accs);
        }
    };
}
preserves_solvent!(solvent_deposit, run_deposit);
preserves_solvent!(solvent_deposit_exact, run_deposit_exact);
preserves_solvent!(solvent_deposit_with_fee, run_deposit_with_fee);
preserves_solvent!(solvent_deposit_with_fee_exact, run_deposit_with_fee_exact);
preserves_solvent!(solvent_redeem_shares, run_redeem_shares);
preserves_solvent!(solvent_update_reward, run_update_reward);
preserves_solvent!(solvent_slash, run_slash);
