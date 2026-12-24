//! Regression tests for two fixed issues: unrecorded `deposit_with_fee_exact` deposits, and the
//! first-depositor inflation attack.
use certora_vault::{operations::*, state::Vault};

fn vault(shares: u64, assets: u64) -> Vault {
    let mut v = Vault::new();
    v.shares = shares.into();
    v.assets = assets.into();
    v
}

#[test]
fn fee_exact_deposit_is_recorded_and_redeemable() {
    let mut v = vault(1_000, 1_000);
    v.fee_bps = 1_000u64.into();
    let d = vault_deposit_assets_with_fee_exact(&mut v, 500).unwrap();
    assert_eq!(
        (d.shares_to_user, d.assets_to_vault, d.assets_to_fee),
        (450, 450, 45)
    );
    assert_eq!((v.num_shares(), v.num_assets()), (1_450, 1_450));

    // nothing to book as reward, so the earlier holders leave with their own assets only
    vault_update_reward(&mut v, 1_450).unwrap();
    assert_eq!(
        vault_redeem_shares(&mut v, 1_000).unwrap().assets_to_user,
        1_000
    );
    assert_eq!(
        vault_redeem_shares(&mut v, 450).unwrap().assets_to_user,
        450
    );
}

#[test]
fn first_fee_exact_depositor_can_leave() {
    let mut v = vault(0, 0);
    let d = vault_deposit_assets_with_fee_exact(&mut v, 500).unwrap();
    let r = vault_redeem_shares(&mut v, d.shares_to_user).unwrap();
    assert_eq!(r.assets_to_user, 500);
}

#[test]
fn fee_exact_deposit_that_buys_nothing_is_refused() {
    let mut v = vault(10, 1_000);
    assert!(vault_deposit_assets_with_fee_exact(&mut v, 1).is_err());
}

#[test]
fn inflation_attack_never_pays() {
    let sizes = [
        1,
        2,
        3,
        7,
        100,
        999,
        1_000_000,
        1_000_001,
        2_000_000,
        1 << 40,
    ];
    for seed in sizes {
        for donation in sizes {
            for victim in sizes {
                let mut v = vault(0, 0);
                let attacker = vault_deposit_assets(&mut v, seed).unwrap();
                vault_update_reward(&mut v, seed + donation).unwrap();
                if vault_deposit_assets(&mut v, victim).is_err() {
                    continue; // refused: the victim keeps their assets
                }
                let out = vault_redeem_shares(&mut v, attacker.shares_to_user).unwrap();
                assert!(
                    out.assets_to_user <= seed + donation,
                    "seed {seed}, donation {donation}, victim {victim}"
                );
            }
        }
    }
}

#[test]
fn donation_to_an_empty_vault_does_not_block_deposits() {
    let mut v = vault(0, 0);
    vault_update_reward(&mut v, 1).unwrap();
    assert!(vault_deposit_assets(&mut v, 1_000).is_ok());
}

#[test]
fn a_full_vault_can_still_be_redeemed() {
    let mut v = vault(1, u64::MAX);
    assert_eq!(
        vault_redeem_shares(&mut v, 1).unwrap().assets_to_user,
        1 << 63
    );
    let mut v = vault(u64::MAX, u64::MAX);
    let out = vault_redeem_shares(&mut v, u64::MAX).unwrap();
    assert_eq!(out.assets_to_user, u64::MAX);
}

#[test]
fn repeated_fee_exact_deposits_do_not_drain_holders() {
    let mut v = vault(200, 300);
    let (mut paid, mut shares) = (0, 0);
    for _ in 0..200 {
        let d = vault_deposit_assets_with_fee_exact(&mut v, 2).unwrap();
        paid += d.assets_to_vault;
        shares += d.shares_to_user;
    }
    let out = vault_redeem_shares(&mut v, shares).unwrap().assets_to_user;
    assert!(out <= paid, "paid {paid}, got {out}");
}
