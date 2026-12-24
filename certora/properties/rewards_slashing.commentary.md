# rewards_slashing

Assumptions: `solvent` (proved). `rule_slash_moves_exact_amount` and `rule_slash_survives_update_reward` exclude the self-destination, which has its own rule; the second also assumes a synced vault. In `rule_slash_not_escapable_by_redeeming_first`, slashed <= assets keeps the comparison non-negative. `rule_update_reward_excludes_pending_fees` is latent: no instruction raises fee_amount, so a non-zero value has to come from vault creation or a later program version. That rule also assumes fee_bps <= 10000; the rule fails anyway, so this only makes its counterexample realistic.

Stand-ins on the path: the token model and arbitrary PDA derivation in `specs/invariants/model.rs`, and 256-bit arithmetic in `utils/math.rs`. Token delegates are not modelled. Under the `certora` feature the program's `require!` macros end the path instead of returning Err, so rejections are stated as facts that hold after success. The functions reported as external are destructors (`Rc::drop_slow`, `drop_in_place`).

## F5 A holder can redeem ahead of a slash and leave the loss to the others

- Why: Redemption is immediate, so a holder who sees a slash coming can leave at the old price. The slash is then spread over fewer shares.
- Actors: Any holder; the slash admin behaves honestly.
- `rule_slash_not_escapable_by_redeeming_first`: Prover: shares 9, assets 12; one holder redeems 8 shares, then 1 atom is slashed: the last share is worth 1 instead of 11/9.

## F11 Slash and deposit accept the vault's own token account on the other side

- Why: A slash to the vault's own account lowers Vault.assets while the tokens stay, and update_reward then returns them. The deposit check against a self-transfer is commented out in process_deposit; the token program still requires the account's owner or delegate to sign, and a PDA owner cannot.
- Actors: Slash admin for slash; owner of the vault token account for deposit.
- `rule_slash_rejects_vault_as_destination`: The slash succeeds with the vault token account as destination.

## F13 Latent: update_reward would count pending fees as rewards

- Why: update_reward books the whole token balance and ignores fee_amount. No instruction raises fee_amount today, so this is latent.
- Actors: No signer on update_reward.
- `rule_update_reward_excludes_pending_fees`: Prover: shares 0, assets 0, fee_amount 1, balance 3: update_reward books 3. A non-zero fee_amount can only come from vault creation or a later program version.

