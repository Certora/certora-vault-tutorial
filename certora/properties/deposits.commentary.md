# deposits

Economic rules drive the state transitions in operations/, the account and token rules drive the handlers. The findings were replayed on the native code in `programs/vault/tests/findings_replay.rs`.

Assumptions: `solvent` (proved in invariant_rules). The books_what_moved rules assume the vault token account is neither the user's account nor the fee account; both cases have their own rules (rule_*_rejects_vault_as_source, rule_fee_account_is_not_the_vault_account). The fee split assumes three different accounts; the fee account equal to the user's account has no rule. Empty-vault rules assume shares = 0, and the way in is `rule_probe_donation_reaches_no_shares_state`. The unreachable probe `rule_probe_deposit_succeeds_when_no_shares_exist` has the control `rule_probe_control_when_no_shares_exist`.

Stand-ins on the path: the token model and arbitrary PDA derivation in `specs/invariants/model.rs`, and 256-bit arithmetic in `utils/math.rs`. Token delegates are not modelled. Under the `certora` feature the program's `require!` macros end the path instead of returning Err, so rejections are stated as facts that hold after success. The functions reported as external are destructors (`Rc::drop_slow`, `drop_in_place`).

## F1 Shares bought with deposit_with_fee_exact are never recorded, and the deposit goes to other holders

- Why: vault_deposit_assets_with_fee_exact computes the shares and assets but never calls mint_shares or add_token. The user pays and receives share tokens, while Vault.shares and Vault.assets stay unchanged. The next update_reward, which needs no signer, books the deposit as reward for the recorded shares. The recorded holders can then redeem it, after which the depositor's redemption fails. A first depositor cannot redeem at all.
- Actors: Depositor and earlier holder, both ordinary users; update_reward has no signer.
- `rule_deposit_with_fee_exact_books_what_moved`: Last run: shares 1, assets 2, amount 0: the call succeeds and neither counter grows. An earlier run of the same rule: amount 5, the vault balance rises from 1 to 5 and the supply from 1 to 3, and both counters stay the same.
- `rule_shares_bought_with_fee_exact_redeemable`: shares 8, assets 13, amount 15: 9 shares are issued for 14 atoms, and redeeming 9 fails because only 8 are recorded.
- `rule_fee_exact_deposit_not_claimable_by_others`: shares 4, assets 6, amount 5: after update_reward the holder of the 4 recorded shares redeems 10 instead of 6.
- `rule_zero_fee_equivalent_exact`: fee_bps 0, amount 14: deposit_exact records the new share, deposit_with_fee_exact does not.

## F2 First-depositor inflation attack on plain deposits

- Why: An attacker deposits a little into an empty vault, donates tokens to the vault account and calls update_reward. The next plain deposit takes the victim's full amount but rounds their shares down, and the attacker redeems part of it. There is no minimum-shares argument with which the victim could refuse.
- Actors: Attacker and victim, both ordinary users.
- `rule_inflation_no_profit_deposit`: Prover: empty vault, seed 2, donation 10, victim deposits 8 and gets 1 share worth 6; the attacker spends 12 and redeems 13. Native replay: the attacker spends 1,000,001 and gets 1,500,000 from a victim deposit of 2,000,000.

## F3 A donation to a vault with no shares blocks all booked deposits

- Why: With shares = 0 and assets > 0 the share price is computed as 0 shares per asset, so every deposit computes 0 shares and is refused. Anyone reaches the state by sending 1 atom to an unused or fully exited vault and calling update_reward. Only the slash admin can undo it, by slashing the donated assets.
- Actors: Any token holder; update_reward has no signer.
- `rule_deposit_earns_shares_when_no_shares_exist`: shares 0 and assets > 0: a positive deposit converts to 0 shares.
- `rule_probe_deposit_succeeds_when_no_shares_exist`: shares 0 and assets > 0: no plain deposit succeeds. The control and the path into the state are reachable.

## F4 A just-in-time deposit takes rewards earned by others

- Why: Deposits are priced from Vault.assets, which excludes tokens that arrived since the last update_reward. A user can deposit, call update_reward and redeem at once, and collect a share of rewards that accrued before they joined.
- Actors: Any depositor; update_reward has no signer.
- `rule_no_profit_from_unsynced_rewards`: Prover: shares 9, assets 12, 13 unbooked; a deposit of 8 redeems 13. Native replay: with 1000 staked and 1000 of reward waiting, a 9000 deposit leaves with 9900.

## F6 Plain deposits skip the configured fee

- Why: deposit and deposit_exact are open on a vault with a deposit fee and charge nothing, so the fee is optional. The loss falls on the fee recipient.
- Actors: Any depositor.
- `rule_plain_deposit_refused_when_fee_configured`: Prover: fee_bps 1, process_deposit succeeds.

## F7 deposit_exact rounds the price down, against existing holders

- Why: The assets charged for the shares are rounded down, so each deposit can underpay by up to one atom. The holders pay for it, and it adds up over repeated deposits. It matters mainly for low-decimal tokens or very small vaults; elsewhere transaction fees exceed the gain.
- Actors: Any depositor.
- `rule_repeated_exact_deposits_no_profit`: two deposits, each charged up to one atom too little; the exit pays 1 atom more than was paid in.

## F8 A configured fee can round to zero, and deposit_with_fee_exact charges less than deposit_with_fee

- Why: The fee is rounded down, so a small deposit pays none and a large one can be split. The exact variant charges the rate on the net amount rather than the gross. The loss falls on the fee recipient.
- Actors: Any depositor.
- `rule_configured_fee_never_zero`: fee_bps 6, amount 4: the fee is 0.
- `rule_fee_exact_charges_the_same_fee`: fee_bps 4750, 3 net atoms: the exact variant charges 1, deposit_with_fee charges 2.

## F9 deposit_with_fee_exact accepts deposits that buy nothing

- Why: The other variants refuse a deposit that yields 0 shares. This one reports success with 0 shares, 0 assets and 0 fee, so nothing is lost but a caller may believe they deposited.
- Actors: The depositor.
- `rule_nonzero_deposit_with_fee_exact`: Prover: shares 1, assets 2, amount 1.

## F11 Slash and deposit accept the vault's own token account on the other side

- Why: A slash to the vault's own account lowers Vault.assets while the tokens stay, and update_reward then returns them. The deposit check against a self-transfer is commented out in process_deposit; the token program still requires the account's owner or delegate to sign, and a PDA owner cannot.
- Actors: Slash admin for slash; owner of the vault token account for deposit.
- `rule_deposit_rejects_vault_as_source`: process_deposit succeeds with the vault token account as source.

## F12 Vault settings are not validated: a 100% fee blocks fee deposits, and the fee account may be the vault account

- Why: FeeBps accepts 10000, which leaves nothing to deposit. If the fee account is the vault's token account, fees become rewards for holders.
- Actors: Vault creator.
- `rule_accepted_fee_leaves_net`: fee_bps 10000, amount 8: the net amount is 0.
- `rule_fee_account_is_not_the_vault_account`: deposit_with_fee succeeds with the fee account equal to the vault token account.

