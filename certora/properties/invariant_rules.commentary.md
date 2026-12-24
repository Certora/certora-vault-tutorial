# invariant_rules

Base case on Vault::new(), then one step per handler, each assuming only `solvent` on the pre-state. collect_fee is driven at its state transition because its handler is not compiled. The four rule_mints_at_most_assets_* rules are the second sentence of the property; they are claims, not steps, and no other rule relies on them. They are stated on the shares the operation returns, not on the mint supply. The base case covers Vault::new() only.

Stand-ins on the path: the token model and arbitrary PDA derivation in `specs/invariants/model.rs`, and 256-bit arithmetic in `utils/math.rs`. Token delegates are not modelled. Under the `certora` feature the program's `require!` macros end the path instead of returning Err, so rejections are stated as facts that hold after success. The functions reported as external are destructors (`Rc::drop_slow`, `drop_in_place`).

## F1 Shares bought with deposit_with_fee_exact are never recorded, and the deposit goes to other holders

- Why: vault_deposit_assets_with_fee_exact computes the shares and assets but never calls mint_shares or add_token. The user pays and receives share tokens, while Vault.shares and Vault.assets stay unchanged. The next update_reward, which needs no signer, books the deposit as reward for the recorded shares. The recorded holders can then redeem it, after which the depositor's redemption fails. A first depositor cannot redeem at all.
- Actors: Depositor and earlier holder, both ordinary users; update_reward has no signer.
- `rule_mints_at_most_assets_deposit_with_fee_exact`: shares 0, assets 0, amount 1797: 1797 shares are minted and Vault.assets stays 0.

