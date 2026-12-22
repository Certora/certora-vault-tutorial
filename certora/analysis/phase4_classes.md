# Property classes considered (Phase 4)

Profile: `overflow-checks = true` in `[profile.release]`, so an overflow fails the transaction in every component.

## deposit
- Value conservation: assets credited must equal tokens received; shares recorded must equal shares minted.
- Who absorbs a change over time: single-step flow. A depositor cannot bound the rate; see "going first".
- Going first: donate then `process_update_reward` before a victim's deposit. The victim's loss is bounded by one share's price; a deposit worth less than one share is refused.
- Rounding: shares round down (vault gains). The exact variant also rounds the charge down (depositor gains): existing holders' share price must not fall.
- Empty state: a first deposit is 1:1. Assets recorded while no shares exist: can a deposit still succeed?
- Who the attacker is: any signer; chooses every account.
- Fees: none here.
- Lifecycle: no instruction creates or closes a vault; no pause. No property.
- Must not be blocked: a deposit into a vault holding assets and no shares (reachability probe).
- Staleness: the asset count lags the token balance until a reward update; covered under going first.
- Callee: SPL Token only, program id pinned.
- Two roles, one account: vault token account as deposit source. `process_deposit_exact` refuses it; the check is commented out in `process_deposit`.
- Who signed / which account: authority signs; mint, shares mint and vault token account are tied to the vault's stored keys.
- Who owns the account: the vault account's owner is never checked.
- PDA: `check_vault` derives both addresses. The Prover leaves derived addresses unconstrained (recipe K13): not checkable.
- CPI program: token program id checked by the loader.
- Closing, remaining accounts: not exposed.
- Arithmetic: see profile.

## fee
- Value conservation: net credited equals tokens received; net plus fee equals the amount offered; shares minted are recorded. The exact variant is checked for the same.
- Fees, splits: fee at the configured rate, sent to the configured account, never above the rate.
- Rounding: the fee rounds down (depositor gains less than one unit).
- Empty state, going first, blocking: as in deposit.
- Two roles, one account: the vault token account as source is refused.
- Which account: fee account tied to the vault's stored key.
- Lifecycle: `fee_amount` is read by `vault_collect_fee`, but no instruction ever raises it, and `process_collect_fee` is not compiled.
- Other Solana classes: as in deposit.

## redeem
- Value conservation: assets removed from the count equal tokens paid; shares removed equal shares burned.
- Rounding: the payout rounds down; a deposit followed by a full redeem never returns more than was paid.
- Must not be blocked: a holder can redeem everything (reachability probe with the full supply).
- Who signed / which account: authority signs; mint, shares mint, vault token account tied to the vault.
- Two roles, one account: vault token account as destination is refused.
- Going first, staleness: a redeemer before a slash escapes it; the slash admin is trusted and there is no queue. No property.
- PDA: neither PDA is re-derived here; SPL signer seeds make a wrong vault token account fail, outside the model.

## reward_slash
- Value conservation: after a reward update the count equals the token balance; a slash lowers count and balance alike.
- Who the attacker is: slash needs the stored slash admin's signature; the reward update is permissionless by design.
- Who absorbs a change: rewards and slashes change every share's value pro rata; share count untouched.
- Empty state: a reward update with no shares outstanding strands assets that belong to nobody (see deposit, blocking).
- Which account: reward update tied to the stored vault token account. Slash checks only the derived address, not the stored key.
- Rounding, fees: none.

## invariant_rules
- Shared invariant kept: shares never exceed assets.
- Considered and not shared: "recorded assets never exceed the token balance" (checked as a property of each handler, since it is what the exact deposit may break); "no shares means no assets" (false: a reward update with no shares breaks it).

## Classes that produced no property
- Lifecycle, closing and resizing accounts, undeclared accounts: the program has no such instruction or access.
- Where a PDA comes from: not checkable (derived addresses are unconstrained in the Prover).

## The local round after the hosted generator
The generator's 66 properties cover every class above. Two were dropped as panic-freedom claims (`certora/propgen/assignment.json`). My own drafts all restated a generated property, so the generated one was kept: `shares_never_exceed_assets` gave way to `vault_solvency_all_instructions`. One property was added: `no_fee_is_stored`, a shared invariant that `update_reward_excludes_fee_tokens` needs. A further round added nothing.
