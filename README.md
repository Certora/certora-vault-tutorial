# Certora Vault Example Tutorial

This tutorial builds a simple Tokenized Vault, inspired by the [ERC-4626
TOKENIZED VAULT STANDARD](https://eips.ethereum.org/EIPS/eip-4626) on Ethereum.


```mermaid
flowchart TD
    subgraph TokenAccounts["Token Accounts"]
        AliceAssets["Alice assets<br/><br/>amount: 100"]
        AliceShares["Alice shares<br/><br/>amount: 75"]
        BobAssets["Bob assets<br/><br/>amount: 50"]
        BobShares["Bob shares<br/><br/>amount: 25"]
        VaultTokenAccount["Vault<br/><br/>amount: 250"]
    end

    subgraph MintAccounts["Mint Accounts"]
        VaultAssetsMint["Vault assets mint<br/><br/>supply: 10_000"]
        VaultSharesMint["Vault shares mint<br/><br/>supply: 100"]
    end
    subgraph Vault["Vault"]
    VaultX["assets: 200<br/>shares: 100"]
    end

TokenAccounts --- Vault
MintAccounts --- Vault
```

The basic operations of the vault are 
  * `deposit` -- deposit assets and obtain shares
  * `redeem` -- burn shares and obtain assets
  * `reward` -- process reward that is accumulated in the vault asset account
  * `slash` -- deduct some assets from the vault

The basic functionality is extended to include:
  * __fees__ -- fees are deducted in assets during deposit
  * __fee collection__ -- fee is optionally stored in the vault and can be claimed by a designated operator
  * __exact deposit__ -- only takes as many assets as needed to cover the shares obtained by the user. This protects against an inflation attack.

Throughout the tutorial, you are invited to add the missing functionality, and formally verify correctness of your implementation. Partial implementation of the features described above is provided as a reference.

## Content

- [Installation](#installation)
- [Code structure](#code-structure)

## Installation
1. Sign up for a free Certora account (no credit card required) at [app.certora.com](https://app.certora.com).
2. Once signed in, go to the **API Access** page and create an API key with **Use Certora Prover** enabled.
3. During the workshop, we recommend following along by using GitHub Codespaces, which you can launch from this repository.
4. Once your codespace has launched, you should have a web-based editor that looks like VS Code.
5. From the terminal of this editor, set the API key from Step 2 as an environment variable: `export CERTORAKEY=<your_api_key>`.

## Code structure

The main logic of the vault is organized as follows. 

- The `Vault` is defined in `programs/vault/src/state.rs`

- Core vault operations are located in `programs/vault/src/operations`
 
  These operations implement the vault's asset and shares logic
  (independent of Solana runtime):

1. `vault_deposit_assets(vault, tokens_amount)`
2. `vault_redeem_shares(vault, shares_amount)`
3. `vault_update_reward(vault, new_amount)`
4. `vault_process_slash(vault, slash_amount)`

Additional functions that support fees and exact deposits:

- `vault_deposit_assets_with_fee(vault, tokens_amount)`
- `vault_deposit_assets_exact(vault, tokens_amount)`
- `vault_deposit_assets_with_fee_exact(vault, tokens_amount)`
- `vault_collect_fee(vault)`


Vault functions that operate on Solana `AccountInfo` are
implemented in `programs/vault/src/processor`:

1. `process_deposit(accounts, tokens_amount)`
2. `process_redeem_shares(accounts, shares_amount)`
3. `process_update_reward(accounts)`
4. `process_slash(accounts, slash_amount)`

Additional processor functions for fees and exact deposits are also provided
(`process_deposit_with_fee`, `process_deposit_exact`,
`process_deposit_with_fee_exact`, and `process_collect_fee`).

## DISCLAIMER
The code and examples provided in this repository are for educational purposes only. They are not production-ready and may contain bugs or security vulnerabilities. Use at your own risk.
