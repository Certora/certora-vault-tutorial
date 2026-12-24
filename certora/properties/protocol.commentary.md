# protocol

The backing rules assume the induction hypothesis, that the vault token account holds the vault's asset token, and that its owner is not the signing authority. Creation has to establish the last two; no instruction in the crate does, and nothing changes them. They also assume that two accounts with one key have equal contents, as on chain. The rule_backed_* rules for the five share-moving handlers also assume shares = supply, which deposit_with_fee_exact breaks (F1), so shares = supply is not a program-wide invariant. The rule_assets_backed_* rules prove the asset side without it. The share-price rules assume `solvent` (proved) and shares > 0; slash is left out because lowering the price is its purpose.

Stand-ins on the path: the token model and arbitrary PDA derivation in `specs/invariants/model.rs`, and 256-bit arithmetic in `utils/math.rs`. Token delegates are not modelled. Under the `certora` feature the program's `require!` macros end the path instead of returning Err, so rejections are stated as facts that hold after success. The functions reported as external are destructors (`Rc::drop_slow`, `drop_in_place`).

## F1 Shares bought with deposit_with_fee_exact are never recorded, and the deposit goes to other holders

- Why: vault_deposit_assets_with_fee_exact computes the shares and assets but never calls mint_shares or add_token. The user pays and receives share tokens, while Vault.shares and Vault.assets stay unchanged. The next update_reward, which needs no signer, books the deposit as reward for the recorded shares. The recorded holders can then redeem it, after which the depositor's redemption fails. A first depositor cannot redeem at all.
- Actors: Depositor and earlier holder, both ordinary users; update_reward has no signer.
- `rule_backed_deposit_with_fee_exact`: shares 0, supply 0: the deposit mints 833 shares, the supply becomes 833 and Vault.shares stays 0.

## F7 deposit_exact rounds the price down, against existing holders

- Why: The assets charged for the shares are rounded down, so each deposit can underpay by up to one atom. The holders pay for it, and it adds up over repeated deposits. It matters mainly for low-decimal tokens or very small vaults; elsewhere transaction fees exceed the gain.
- Actors: Any depositor.
- `rule_share_price_deposit_exact`: shares 10, assets 12: the deposit gets 4 shares for 4 atoms, leaving 14 and 16; the price falls from 1.2 to 1.14.

## F10 No handler checks that the vault account belongs to the program

- Why: VaultInfo's comment says the owner is checked, but the code does not. A caller can pass a look-alike vault with counters, mints and admins of their choosing. No loss is demonstrated: the runtime rejects a write to an account the program does not own, which stops most handlers, but deposit_with_fee_exact never writes the vault. The severity depends on the signer seeds of the token CPIs, which are not written yet; without a check there it could be critical.
- Actors: Any caller chooses the accounts.
- `rule_vault_owner_checked_deposit`: The handler succeeds with a vault account whose owner is not the program.
- `rule_vault_owner_checked_deposit_exact`: The handler succeeds with a vault account whose owner is not the program.
- `rule_vault_owner_checked_deposit_with_fee`: The handler succeeds with a vault account whose owner is not the program.
- `rule_vault_owner_checked_deposit_with_fee_exact`: The handler succeeds with a vault account whose owner is not the program.
- `rule_vault_owner_checked_redeem_shares`: The handler succeeds with a vault account whose owner is not the program.
- `rule_vault_owner_checked_update_reward`: The handler succeeds with a vault account whose owner is not the program.
- `rule_vault_owner_checked_slash`: The handler succeeds with a vault account whose owner is not the program.

## F14 Slash does not check that the mint passed is the vault's asset mint

- Why: Every other handler that takes the mint compares it with the one stored in the vault. A checked token transfer would refuse a mint that does not match the accounts, so no loss is shown.
- Actors: Slash admin.
- `rule_slash_uses_vault_asset_mint`: Prover: process_slash succeeds with another mint.

