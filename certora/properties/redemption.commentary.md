# redemption

Assumption: `solvent` (proved). `rule_every_holding_redeemable` assumes amount <= Vault.shares, which every holding satisfies as long as shares equal the mint supply; deposit_with_fee_exact breaks that (F1, in deposits). `rule_round_trip_redeem_then_deposit` excludes a full exit: 4 shares worth 6 atoms, redeemed and deposited again, come back as 6 shares, because an empty vault prices 1:1. There is no gain in assets, which `rule_full_exit_then_deposit_no_asset_gain` shows.

Stand-ins on the path: the token model and arbitrary PDA derivation in `specs/invariants/model.rs`, and 256-bit arithmetic in `utils/math.rs`. Token delegates are not modelled. Under the `certora` feature the program's `require!` macros end the path instead of returning Err, so rejections are stated as facts that hold after success. The functions reported as external are destructors (`Rc::drop_slow`, `drop_in_place`).

