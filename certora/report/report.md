# Formal verification report: certora_vault (package certora_vault_tutorial, programs/vault)

This report covers the Certora AutoProver run on the vault program of this repository (`programs/vault`, a tokenized vault in the style of ERC-4626 on native `solana-program` 1.18). The Certora Solana Prover checks each rule symbolically, against every input and every starting state the rule admits, not against test cases. 33 properties were stated from the README and the code's intent, formalized as 202 CVLR rules in six rule modules, and each module was reviewed by a separate judge before it was closed.

**Read this before the findings.** The repository is a tutorial and says so: its README invites the reader to add missing functionality, and two things in the shipped source are placeholders. The token CPIs in `programs/vault/src/processor/spl_token_utils.rs` are empty stubs (they return `Ok` and move nothing, and the balance read returns 0), and no instruction creates a vault. The verified build replaces the stubs with models of the SPL Token program, as the tutorial's own harness did. Every finding below is therefore about the vault's logic as it behaves once those CPIs do what their comments say. Several findings are things the tutorial itself discusses (the inflation attack) or leaves as exercises (the fee-exact deposit).

## Summary

- **Properties:** 33 in 8 audit sections: 5 verified, 17 violated, 11 partial.
- **Rules:** 202 across 6 rule modules: 156 GOOD, 46 BAD. Of the 46 BAD rules, 42 are marked as genuine issues and 4 as prover limitations.
- **Findings:** 12 root causes: 7 need no privilege, 3 need a trusted party to act, 2 harm only the caller.
- **Skipped properties:** 0.

- The shared invariant `vault_solvent` (recorded shares never exceed recorded assets) is VERIFIED at all seven handlers. It has no base case, because no instruction creates a vault: it says a vault created solvent stays solvent.
- Most properties are reported as *violated* or *partial* rather than *verified*. Violated means a rule failed because of the program. Partial usually means the rules that exist are all VERIFIED and the note says what they do not cover (for example: shown on the accounting function and not on the token accounts, or shown under the token model).
- No rule timed out or failed its vacuity check in any unit's job of record. No unit uses a points-to summary of its own or `optimistic_loop`.
- Every job of record ran on the final shared harness code; see *Jobs of record* at the end.

| status | meaning in this report |
|---|---|
| verified | every rule of the property is VERIFIED and nothing is left out |
| violated | at least one rule is VIOLATED for a reason in the program (a finding) |
| partial | the rules that exist are VERIFIED (or fail only for a prover-model reason), and part of the property is not established; the note says which part |

## Findings

Twelve root causes, counted once each although several are shown by rules in more than one module. Findings that need no privilege come first. Severity is graded under the trust assumption stated in the run details (the vault's creator, admin and slash admin are trusted; the SPL Token program behaves as specified), and for a tutorial codebase: read 'high' as 'would be high in a deployed vault'.

| id | title | severity | trust class |
|---|---|---|---|
| F01 | The fee-charging exact deposit never records what it mints and takes | high | unprivileged |
| F02 | A deposit made just before a reward is booked captures part of that reward | medium | unprivileged |
| F03 | Plain and fee deposits can lose most of a deposit to rounding (inflation attack) | medium | unprivileged |
| F04 | The exact deposits round the assets they take down, diluting existing holders | low | unprivileged |
| F05 | Anyone can book assets into a vault with no shares, after which no deposit succeeds (availability) | medium | unprivileged |
| F06 | The fee rounds to zero on small deposits | low | unprivileged |
| F07 | The two fee paths apply the rate to different bases | low | unprivileged |
| F09 | process_deposit accepts the vault's own assets account as the depositor's account | informational | trusted_party |
| F10 | process_slash accepts the vault's own assets account as the destination | informational | trusted_party |
| F11 | process_slash does not check the assets mint it is given | informational | trusted_party |
| F08 | No handler checks that the vault account is owned by the program | informational | self_harm |
| F12 | A fee deposit accepts the fee account as the depositor's own account | informational | self_harm |

### Findings that need no privilege

### F01. The fee-charging exact deposit never records what it mints and takes

- **Severity:** high (impact high, likelihood high). Any depositor triggers it by using this instruction as intended; it corrupts the accounting every other holder depends on. In the tutorial this function is visibly unfinished.
- **Trust class:** `unprivileged`
- **Where:** `programs/vault/src/operations/vault_exact_deposit_operations.rs:19-39` (`vault_deposit_assets_with_fee_exact`), called from `programs/vault/src/processor/deposit_with_fee_exact.rs:31-35`

`vault_deposit_assets_with_fee_exact` computes the shares to mint, the assets to take and the fee, and returns them, but it never calls `Vault::mint_shares` or `Vault::add_token`. Its sibling `vault_deposit_assets_exact` (same file, lines 9-10) does. The handler `process_deposit_with_fee_exact` then transfers the assets, transfers the fee and mints the shares. So share tokens exist that the vault's `shares` does not count, and asset tokens sit in the vault's token account that its `assets` does not count.

**Scenario.** Pre-state: A solvent vault recording 13 shares and 14 assets, shares mint supply 13, fee rate 127 bps.

1. Any depositor calls `process_deposit_with_fee_exact` with amount 6. Both transfers and the mint run.
2. Afterwards the mint supply is 18 and the vault still records 13 shares; the vault's token balance has grown and the recorded assets have not (second counterexample: recorded assets stay 1261 while the balance rises by the whole amount).

**Impact.** The vault's books and the token accounts diverge on every such deposit. The unrecorded assets are later booked by `process_update_reward` as a reward for all holders, and the unrecorded shares can still be redeemed: each redemption lowers the recorded `shares` that belong to other holders, so the last holders' redemptions fail in `burn_shares` (the recorded shares run out before the supply does) and their assets stay locked. The price every other operation uses is wrong from the first such deposit on.

**How the pre-state is reached.** Reached with ordinary calls: `process_deposit(13)` into an empty vault, one asset token sent to the vault's token account and booked by `process_update_reward`. The defect does not depend on the pre-state at all; the judge confirmed it on an empty vault with fee rate 0 as well.

**Why this is not an artefact of the model.** The missing writes are visible in the source: the function has no `mint_shares` / `add_token` call. The counterexamples have pairwise distinct token accounts, no zero divisor and no imprecision line. The token model only supplies the transfers and the mint that the handler asks for.

**Recommendation.** Call `vault.mint_shares(shares_to_user)?` and `vault.add_token(assets_to_vault)?` in `vault_deposit_assets_with_fee_exact`, as `vault_deposit_assets_exact` does, and decide whether the fee is added to `fee_amount`.

**Evidence.**

- `recorded_shares_equal_mint_supply` (protocol): The supply moves and the recorded shares do not. Rules: `rule_shares_equal_mint_supply_process_deposit_with_fee_exact`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)
- `recorded_assets_track_token_movement` (protocol): The token balance moves and the recorded assets do not. Rules: `rule_assets_track_tokens_process_deposit_with_fee_exact`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)
- `zero_fee_rate_matches_plain_deposit` (fee_deposits): With a zero fee rate the plain exact deposit records the deposit and this one records nothing. Rules: `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact`, `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact`. [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966)

### F02. A deposit made just before a reward is booked captures part of that reward

- **Severity:** medium (impact medium, likelihood medium). No privilege and no capital at risk for the attacker, and the booking call is permissionless; the amount taken is bounded by the unbooked reward and the attacker's share of the vault after depositing.
- **Trust class:** `unprivileged`
- **Where:** `programs/vault/src/processor/deposit.rs:29-32` prices against the recorded assets; `programs/vault/src/processor/update_reward.rs:7-26` books the balance, permissionless (its own comment, lines 10-11: "IRL it should be limited to once per epoch")

Rewards accumulate in the vault's token account and are not part of the recorded assets until `process_update_reward` books them. `process_deposit` prices shares against the recorded assets, so while a reward is unbooked, shares are sold below their real backing. Anyone can deposit, call `process_update_reward` themselves, and redeem: the redemption pays more than the deposit took, and the difference comes out of the reward the earlier holders had accrued.

**Scenario.** Pre-state: A vault recording 8 shares and 10 assets whose token account holds 80 (70 not yet booked).

1. An unprivileged user calls `process_deposit(4)`: 3 shares are minted (floor(4*8/10)); the vault records 11 / 14 and holds 84.
2. The same user calls `process_update_reward` (no signer needed): the vault records 11 / 84.
3. The same user calls `process_redeem_shares(3)`: it is paid floor(3*84/11) = 22 for the 4 it deposited.

**Impact.** Value moves from the holders who were in the vault while the reward accrued to an actor who was in it for one transaction. In the counterexample the earlier 8 shares end backed by 62 assets instead of 80.

**How the pre-state is reached.** `process_deposit(8)` into an empty vault, then tokens arriving in the vault's token account, which is how the README says rewards arrive. A VERIFIED rule shows that what is booked after a deposit is exactly the balance held before it plus the deposit, and a reached witness shows the first two steps succeed from this state. The account starts from an empty vault, which no instruction of the program creates, and the handler-level evidence is for `process_deposit` only; the other deposit handlers price against the same recorded assets.

**Why this is not an artefact of the model.** No rule runs the three handlers in one execution (that rule timed out at 60 minutes), so the chain is assembled from three results that meet at the recorded state 11 / 84: the reachability witness, the VERIFIED booking lemma, and the VIOLATED redemption rule, plus the VIOLATED rule on the three accounting functions over every solvent vault. That the redemption runs on the very accounts the first two steps leave is read from the code. The Token program does only what its specification says. In the shipped source the balance read is a stub returning 0, so the reward would never be booked at all; the finding is about the read the stub's comment describes.

**Recommendation.** Book the balance before pricing (call the reward update at the start of every deposit and redemption), or accrue rewards over time, or restrict who can book and when.

**Evidence.**

- `reward_not_capturable_by_just_in_time_deposit` (vault_maintenance): The redemption after booking pays 22 against a deposit of 4 (handler), and the same on the accounting functions for an arbitrary solvent vault (14 > 4). Rules: `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned`, `rule_jit_deposit_cannot_capture_reward_accounting`. [job](https://prover.certora.com/output/60724/b978442bd04946f0ae90e7d27ea2327a?anonymousKey=79e74456fb5ec387d5019ac8d93f40f248a1963e)

### F03. Plain and fee deposits can lose most of a deposit to rounding (inflation attack)

- **Severity:** medium (impact medium, likelihood medium). Documented by the tutorial itself and mitigated by using the exact handlers, but nothing forces a depositor to use them; the loss per deposit is bounded by one share's price, which the attacker chooses.
- **Trust class:** `unprivileged`
- **Where:** `programs/vault/src/operations/vault_operations.rs:14-28` (`vault_deposit_assets`), `programs/vault/src/operations/vault_fee_operations.rs:5-20` (`vault_deposit_assets_with_fee`); conversion in `programs/vault/src/state.rs:87-95`

`process_deposit` and `process_deposit_with_fee` take the whole amount and mint floor(amount * shares / assets) shares. When the share price is high relative to the deposit, the rounding loss is a large part of the deposit and goes to the existing holders. An actor who goes first can make the price high: deposit a dust amount, send assets to the vault's token account, and have `process_update_reward` book them. The README describes this attack and offers the exact deposits as the mitigation; the non-exact handlers remain callable and unprotected (no minimum-shares argument, no virtual shares).

**Scenario.** Pre-state: A solvent vault recording 8 shares and 13 assets.

1. A victim calls `process_deposit(3)`: floor(3*8/13) = 1 share is minted for 3 assets.
2. The vault records 9 / 16; the victim's share redeems for floor(16/9) = 1. It lost 2 of its 3 atoms, above the 1 atom the README allows. (Fee variant: 2 / 9, fee 1250 bps, amount 8: loss 2 atoms on the net amount.)

**Impact.** The victim's deposit is worth less than it paid by up to nearly the price of one share; the difference accrues to the earlier holder, who can redeem it.

**How the pre-state is reached.** `process_deposit(8)` into an empty vault, 5 asset tokens sent to the vault's token account, `process_update_reward`. All three need no authority.

**Why this is not an artefact of the model.** Pure arithmetic of the program's accounting functions on a solvent vault; no stand-in is on the path of the two rules. The same assertion on the two handlers was VIOLATED in a round-2 job; those two rules are not in the module of record, which is why the property is also marked partial.

**Recommendation.** Give the non-exact deposits a minimum-shares argument, or add virtual shares and assets, or remove the non-exact handlers in favour of the exact ones (after fixing F04 and F01).

**Evidence.**

- `deposit_rounding_loss_bounded` (protocol): The minted shares redeem for less than the assets paid minus one atom. Rules: `rule_deposit_rounding_loss_bounded_vault_deposit_assets`, `rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)

### F04. The exact deposits round the assets they take down, diluting existing holders

- **Severity:** low (impact low, likelihood high). Any exact deposit at a non-integer price triggers it, but a VERIFIED rule caps the gain below one atom per call.
- **Trust class:** `unprivileged`
- **Where:** `programs/vault/src/operations/vault_exact_deposit_operations.rs:6-7` and `:27-28` use `convert_shares_to_assets` (`programs/vault/src/state.rs:70-77`, floor); the rounding-up variant `convert_shares_to_assets_ceil` (`programs/vault/src/state.rs:78-85`) has no caller

The exact deposits first compute the shares for the requested amount (rounded down), then the assets to take for those shares, again rounded down. Rounding the price the depositor pays down favours the depositor: it receives shares worth up to one atom more than it pays, and the assets backing each existing share fall. This contradicts the README's no-dilution property for `process_deposit_exact`.

**Scenario.** Pre-state: A solvent vault recording 4 shares and 6 assets (price 1.5).

1. Any depositor calls `process_deposit_exact(14)` from its own account: 9 share tokens are minted for 13 asset tokens.
2. 9 * 6 = 54 > 13 * 4 = 52: the depositor got more than its proportional part. On the recorded totals: 2 / 3 with amount 2 becomes 3 / 4, and 3/2 > 4/3.

**Impact.** Each exact deposit can take a fraction of an asset atom from the existing holders. A VERIFIED rule bounds the excess below one atom per call, so the loss is dust unless the asset has few decimals and deposits are repeated at no cost.

**How the pre-state is reached.** `process_deposit(4)` into an empty vault, two asset tokens sent to the vault's token account and booked by `process_update_reward`.

**Why this is not an artefact of the model.** Shown on the accounting functions with no stand-in on the path, and on the token accounts through `process_deposit_exact` with distinct accounts. No zero divisor. The pre-state needs a price above 1, which needs the balance read the shipped stub does not do.

**Recommendation.** Compute the assets to take with `convert_shares_to_assets_ceil`, so the rounding favours the vault.

**Evidence.**

- `deposit_mints_at_most_proportional_shares` (deposits): More shares than the assets taken pay for, on the accounting function and on the token accounts. Rules: `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets_exact`, `rule_deposit_mints_at_most_proportional_shares_process_deposit_exact`. [job](https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2)
- `share_price_never_decreases` (protocol): The assets per share fall across the call. Rules: `rule_share_price_never_decreases_process_deposit_exact`, `rule_share_price_never_decreases_vault_deposit_assets_exact`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)
- `fee_deposit_mints_for_net_assets_only` (fee_deposits): The same rounding in the fee-charging exact path. Rules: `rule_fee_deposit_mints_proportionally_with_fee_exact`, `rule_fee_deposit_accounting_mints_proportionally_with_fee_exact`. [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966)

### F05. Anyone can book assets into a vault with no shares, after which no deposit succeeds (availability)

- **Severity:** medium (impact medium, likelihood medium). Cheap and permissionless, and it blocks every depositor; but it only applies while the vault has no shares, and the slash admin can undo it.
- **Trust class:** `unprivileged`
- **Where:** `programs/vault/src/operations/vault_operations.rs:42-52` (`vault_update_reward` books a surplus whatever the share count); `programs/vault/src/state.rs:87-95` and `:116-124` (a deposit converts to 0 shares and `mint_shares` refuses 0)

`process_update_reward` needs no signer and books whatever the vault's token account holds above the recorded assets, also when the vault has no shares. A vault with zero shares and positive recorded assets then converts every deposit amount to floor(amount * 0 / assets) = 0 shares, and `mint_shares` refuses to mint 0. All four deposit handlers are closed from then on, and the booked assets belong to no share.

**Scenario.** Pre-state: A vault recording 0 shares and 0 assets (as created, or after the last redemption).

1. Anyone transfers at least one asset token to the vault's token account (an ordinary token transfer).
2. Anyone calls `process_update_reward`: the vault records 0 shares and a positive asset total.
3. Every `process_deposit` / `process_deposit_exact` now fails, for every amount.

**Impact.** A new vault (or one every holder has left) can be closed to deposits by anyone for the price of one asset atom, before the first deposit lands. The assets sent are stranded. The only way out is the slash admin slashing the recorded assets back to zero, a trusted party's intervention each time.

**How the pre-state is reached.** The two steps above; neither needs an authority the vault records. That `process_deposit_with_fee` is blocked in the same state is read from the code (the same conversion and `mint_shares`), not shown by a probe.

**Why this is not an artefact of the model.** The deposit probes are unreachable both through the handlers and on the accounting functions, which have no stand-in on their path, while their controls and the probes for the other two cases (shares outstanding; empty vault) are reached. In this state the verified build's `muldiv` by zero returns 0 where the deployed code returns an error; both end in a refused deposit. The booking step needs the balance read the shipped stub does not do.

**Recommendation.** Refuse to book a reward while `shares == 0` (or sweep it to the admin), or let a deposit into a zero-share vault mint at par against the whole recorded balance.

**Evidence.**

- `no_assets_without_shares` (protocol): The reward update turns 0 / 0 into 0 / positive. Rules: `rule_no_assets_without_shares_process_update_reward`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)
- `deposit_can_succeed` (deposits): In that state no execution of a deposit returns Ok (the `cvlr_satisfy!` probes are unreachable; their controls are reached). Rules: `rule_probe_deposit_can_succeed_zero_shares_with_assets_process_deposit`, `rule_probe_deposit_can_succeed_zero_shares_with_assets_process_deposit_exact`, `rule_probe_accounting_can_succeed_zero_shares_with_assets_vault_deposit_assets`, `rule_probe_accounting_can_succeed_zero_shares_with_assets_vault_deposit_assets_exact`. [job](https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2)

### F06. The fee rounds to zero on small deposits

- **Severity:** low (impact low, likelihood high). Always available to any depositor; the loss falls on the fee recipient and is bounded by the fee itself.
- **Trust class:** `unprivileged`
- **Where:** `programs/vault/src/utils/math.rs:88-92` (`FeeBps::apply` uses `mul_div_floor`)

The fee is floor(amount * fee_bps / 10000). Whenever amount * fee_bps < 10000 the fee is 0 while shares are still minted. The README states the opposite as a property: a configured fee rate implies a positive fee on every successful deposit. A rounding-up variant, `FeeBps::apply_ceil`, exists and has no caller.

**Scenario.** Pre-state: A vault recording 6 shares and 6 assets, fee rate 7 bps; fee account, vault assets account and depositor account pairwise distinct.

1. Any depositor calls `process_deposit_with_fee(5)`: 5 * 7 = 35 < 10000, the fee is 0.
2. 5 shares are minted, the depositor pays 5, the fee account's balance is unchanged.

**Impact.** A depositor avoids the fee by splitting a deposit into amounts whose fee rounds to zero; the fee recipient loses that revenue. On Solana each extra instruction costs little.

**How the pre-state is reached.** `process_deposit(6)` into an empty vault. Any vault with a fee rate below 100% has such amounts.

**Why this is not an artefact of the model.** Arithmetic of `FeeBps::apply`, shown on the accounting functions (no stand-in) and on the token accounts through both handlers with distinct accounts.

**Recommendation.** Round the fee up (`apply_ceil`), or refuse a deposit whose fee would be zero while the rate is not.

**Evidence.**

- `fee_charged_whenever_rate_is_set` (fee_deposits): A successful deposit with a positive rate transfers no fee. The two `_aliased` rules show the same rounding in the half of the case split where the fee account is the depositor's own. Rules: `rule_fee_charged_when_rate_set_with_fee`, `rule_fee_charged_when_rate_set_with_fee_exact`, `rule_fee_accounting_charged_when_rate_set_with_fee`, `rule_fee_accounting_charged_when_rate_set_with_fee_exact`, `rule_fee_charged_when_rate_set_with_fee_aliased`, `rule_fee_charged_when_rate_set_with_fee_exact_aliased`. [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966)

### F07. The two fee paths apply the rate to different bases

- **Severity:** low (impact low, likelihood medium). A specification inconsistency that costs the fee recipient part of the fee; no depositor is harmed.
- **Trust class:** `unprivileged`
- **Where:** `programs/vault/src/operations/vault_exact_deposit_operations.rs:30-31` (fee on `assets_to_vault`) against `programs/vault/src/operations/vault_fee_operations.rs:7` (fee on the whole amount)

`process_deposit_with_fee` charges the rate on the depositor's total payment. `process_deposit_with_fee_exact` charges it on the assets that enter the vault, that is, on top of the net amount. For the same net deposit the exact path charges less: with 5000 bps and amount 15, the plain fee path charges 7 for 8 net assets and the exact path charges 4. A VERIFIED rule shows the exact path's fee is exactly the floor of the rate on the net amount. The README does not say which base is intended, so this is reported as an inconsistency between the two paths, measured against the property's definition (rate on the total payment).

**Scenario.** Pre-state: A vault with shares equal to assets and fee rate 6667 bps.

1. Any depositor calls `process_deposit_with_fee_exact(5)`: 2 assets enter the vault and the fee is 1.
2. The rate on the total payment of 3 would be 2: (1 + 1) * 10000 = 20000 is not above 3 * 6667 = 20001.

**Impact.** Depositors can choose the cheaper path, so the fee recipient collects less than the advertised rate of what depositors pay.

**How the pre-state is reached.** Any vault with a non-zero fee rate; the judge recomputed a small reachable instance and one at a 1% rate.

**Why this is not an artefact of the model.** Arithmetic of the accounting function; the handler-level counterexample has pairwise distinct accounts. Its token balances are arbitrary large numbers that could not coexist on one mint, which does not affect the fee arithmetic; the accounting-level rule shows the same at small values.

**Recommendation.** Decide the fee base and make both paths use it; in the exact path, compute the gross amount from the net one before applying the rate.

**Evidence.**

- `fee_not_below_configured_rate` (fee_deposits): The fee is below the rate applied to the total payment. Rules: `rule_fee_not_below_rate_with_fee_exact`, `rule_fee_accounting_not_below_rate_with_fee_exact`. [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966)

## Findings that need a trusted party

These need a party the deployment trusts (the vault's creator, or the slash admin) to act wrongly or to configure the vault wrongly. They are hardening notes, graded informational under that trust; each says what its severity would be without it.

### F09. process_deposit accepts the vault's own assets account as the depositor's account

- **Severity:** informational (impact none, likelihood low). Not exploitable while the vault's token account is owned by the program's PDA. Without that trust (a vault whose assets account an outside key can sign for) it would be critical.
- **Trust class:** `trusted_party`. Trusted precondition: vault creator (who sets up the vault's assets token account): the depositor's signing authority must be the SPL owner or delegate of the vault's assets token account, which an honest setup gives to the program's PDA only
- **Where:** `programs/vault/src/processor/deposit.rs:23-27` (the `require_ne!` self-transfer guard is commented out; the other three deposit handlers and the redeem handler have it)

With the vault's assets account passed as `user_assets_account`, the transfer is a self-transfer that moves nothing, while the vault's recorded assets and shares increase and share tokens are minted to the caller.

**Scenario.** Pre-state: A solvent vault recording 3 shares and 3 assets, whose token account holds 3.

1. A signer passes the vault's assets account also as `user_assets_account` and calls `process_deposit(1)`.
2. The vault records 4 assets, its token account still holds 3, and a share is minted.

**Impact.** Free shares, backed by nothing: the recorded assets exceed the token balance and every other holder is diluted. On chain the Token program authorises a self-transfer like any other, so the caller's signer must be the owner or delegate of the vault's assets token account. With that account owned by the program's PDA, no outside caller can do it.

**How the pre-state is reached.** Any vault; what is not reachable under honest setup is the signer's authority over the vault's token account.

**Why this is not an artefact of the model.** Two things are true at once. The program lacks a guard its sibling handlers have, which is the finding. And the free shares additionally need the Token program to accept the transfer on the caller's authority; the token model performs no authority check, so the rules fail for any signer. Three further rules in `deposits` fail only on this case and are listed as a prover-limitation gap (G1), not as findings.

**Recommendation.** Restore the commented-out `require_ne!` in `process_deposit`.

**Evidence.**

- `deposit_rejects_vault_assets_account_as_source` (deposits): The deposit succeeds with source equal to the vault's assets account. Rules: `rule_deposit_rejects_vault_assets_account_as_source_process_deposit`. [job](https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2)
- `recorded_assets_backed_by_vault_token_account` (protocol): Recorded assets exceed the token balance afterwards. Rules: `rule_assets_backed_process_deposit`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)
- `recorded_assets_track_token_movement` (protocol): Recorded assets move and the balance does not. Rules: `rule_assets_track_tokens_process_deposit`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)

### F10. process_slash accepts the vault's own assets account as the destination

- **Severity:** informational (impact none, likelihood low). Needs the trusted slash admin to slash to the vault itself, and the effect reverses at the next reward update. Without that trust it would be low.
- **Trust class:** `trusted_party`. Trusted precondition: slash admin: must name the vault's assets account as the destination of its own slash
- **Where:** `programs/vault/src/processor/slash.rs:7-31` and `programs/vault/src/loaders/vault_loaders.rs:275-290` (no comparison of `user_token_account` with the vault assets account)

A slash whose destination is the vault's assets account lowers the recorded assets while no token leaves the account.

**Scenario.** Pre-state: A vault recording 0 shares and 1 asset, token balance 1.

1. The recorded slash admin calls `process_slash(1)` with the vault's assets account as destination.
2. Recorded assets become 0; the balance stays 1.

**Impact.** The recorded assets fall below the balance; the next `process_update_reward` books the difference back as a reward. Nobody loses assets, the holders' recorded total is briefly understated.

**How the pre-state is reached.** Only the recorded slash admin can sign a slash (VERIFIED: `slash_only_by_slash_admin`).

**Why this is not an artefact of the model.** The handler makes no such comparison; the counterexample's source balance covers the amount and the trace reaches the transfer.

**Recommendation.** Refuse a slash whose destination is the vault's assets account, as the redeem handler does.

**Evidence.**

- `recorded_assets_track_token_movement` (protocol): Recorded assets fall by the amount and the balance is unchanged. Rules: `rule_assets_track_tokens_process_slash`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)

### F11. process_slash does not check the assets mint it is given

- **Severity:** informational (impact none, likelihood low). Needs the trusted slash admin, and the Token program is expected to refuse the mismatch. Without that trust it would still be informational.
- **Trust class:** `trusted_party`. Trusted precondition: slash admin: must pass a mint account other than the vault's recorded assets mint
- **Where:** `programs/vault/src/loaders/vault_loaders.rs:275-290` (`SlashContext::validate` compares the authority and the PDA only)

`SlashContext` takes an `assets_mint` account and never compares it with `vault.assets_mint`; the other contexts do. The mint is only handed to the transfer.

**Scenario.** Pre-state: A solvent vault (2 shares, 7016 assets).

1. The recorded slash admin calls `process_slash(1)` with an arbitrary account in the mint position.
2. The handler succeeds and reaches the transfer.

**Impact.** None found in the program's own bookkeeping. A real `transfer_checked` CPI would refuse a mint that does not match the token accounts.

**How the pre-state is reached.** Only the recorded slash admin can sign a slash.

**Why this is not an artefact of the model.** The comparison is absent from the source. The token model ignores the mint, as it ignores every Token-program check.

**Recommendation.** Compare `assets_mint` with `vault.assets_mint` in `SlashContext::validate`, as the other contexts do; also compare the vault assets account with the recorded key (see gap G2).

**Evidence.**

- `handlers_accept_only_the_vaults_own_accounts` (protocol): A slash succeeds with a mint that is not the recorded one. Rules: `rule_own_accounts_process_slash_assets_mint`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)

## Findings that harm only the caller

### F08. No handler checks that the vault account is owned by the program

- **Severity:** informational (impact none, likelihood high). Anyone can do it, and only to themselves. Without the runtime's write rule and with real CPIs it would be critical, since a forged vault names its own slash admin.
- **Trust class:** `self_harm`
- **Where:** `programs/vault/src/loaders/vault_loaders.rs:30-38` (`VaultInfo::try_from`; its comment names the two missing checks: "owned by vault program", "has discriminant")

`VaultInfo` reads the vault from whatever account is passed first. It checks only that the two mints differ. A caller can pass an account it crafted itself, with any admin keys, totals and account addresses, and all seven handlers run on it.

**Scenario.** Pre-state: An account not owned by the program, holding vault-shaped data (for example 7 shares, 21 assets).

1. Any caller passes it as the vault to `process_deposit_with_fee_exact(3)` together with token accounts the forged data names.
2. The handler succeeds: both transfers and the mint run.

**Impact.** No effect on a real vault was found: a forged vault names its own token accounts and mints, and the PDAs the program would sign with derive from the forged vault's own key. On chain the runtime refuses any instruction that changes the data of an account the program does not own, which stops every call that writes the forged vault. Calls that do not write it go through: `process_deposit_with_fee_exact` (which never writes the vault, F01), a redeem or slash of 0, a reward update with nothing to book. The only tokens that can move are the caller's own. The check is still a standard requirement, and its absence is one bug away from mattering.

**How the pre-state is reached.** No preparation through the program is needed; the caller creates the account under any program it controls.

**Why this is not an artefact of the model.** The missing owner comparison is in the source. What the model does not have is the runtime's rule against writing an account the program does not own, which is why all seven rules fail and why the impact above is narrower than the rules suggest.

**Recommendation.** In `VaultInfo::try_from`, require `info.owner == &crate::ID` and add a discriminator to `Vault`.

**Evidence.**

- `vault_account_owned_by_program` (protocol): Each handler succeeds on a vault account whose owner is not the program. Rules: `rule_vault_owned_by_program_process_deposit`, `rule_vault_owned_by_program_process_deposit_exact`, `rule_vault_owned_by_program_process_deposit_with_fee`, `rule_vault_owned_by_program_process_deposit_with_fee_exact`, `rule_vault_owned_by_program_process_redeem_shares`, `rule_vault_owned_by_program_process_update_reward`, `rule_vault_owned_by_program_process_slash`. [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9)

### F12. A fee deposit accepts the fee account as the depositor's own account

- **Severity:** informational (impact none, likelihood low). No victim. Reported so that the three failing rules are not mistaken for a way to avoid the fee.
- **Trust class:** `self_harm`
- **Where:** `programs/vault/src/processor/deposit_with_fee.rs:25-29` and `programs/vault/src/processor/deposit_with_fee_exact.rs:25-29` (the guard compares the depositor's account with the vault assets account only)

Neither fee handler refuses `vault_fee_account == user_assets_account`. The fee leg is then a self-transfer: the depositor's account falls by the net amount only and the fee account, being the same account, gains nothing.

**Scenario.** Pre-state: A vault recording 4 shares and 4 assets, fee rate 5000 bps; the fee account and the depositor's account are the same account, holding 12.

1. Its owner calls `process_deposit_with_fee(5)`: fee 2, net 3.
2. The account goes from 12 to 9: it falls by 3, not by 5.

**Impact.** Only the owner or delegate of the vault's recorded fee account can authorise transfers out of it, so the caller is the fee recipient paying its own fee to itself. No other party's balance differs from an ordinary deposit of the net amount.

**How the pre-state is reached.** The caller must be the SPL owner or delegate of the vault's recorded fee account.

**Why this is not an artefact of the model.** The chain behaves as the model does on a funded self-transfer by the account's own authority; the missing guard is in the source.

**Recommendation.** Optionally refuse `vault_fee_account == user_assets_account`, for uniformity with the other self-transfer guards.

**Evidence.**

- `fee_deposit_total_cost_bounded` (fee_deposits): With the two accounts equal, the depositor's account falls by the net amount instead of the full amount. Rules: `rule_fee_deposit_cost_exactly_amount_with_fee_aliased`. [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966)
- `fee_not_below_configured_rate` (fee_deposits): With the two accounts equal, the fee account gains nothing. Rules: `rule_fee_not_below_rate_with_fee_aliased`, `rule_fee_not_below_rate_with_fee_exact_aliased`. [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966)

## Prover-limitation gaps (not bugs)

The rules below are VIOLATED, but not because of the program: each fails on a behaviour the verification model admits and the chain does not, or on something the model cannot represent. Nobody should chase these as vulnerabilities. They are places where the proof says less than the property.

### G1. process_deposit with the vault's assets account as source, under the Token program's authority check

Three strict token-level rules about `process_deposit` are VIOLATED only in the case where the depositor's assets account is the vault's own assets account. The token model carries out that self-transfer for any signer; the Token program refuses it unless the signer is the account's owner or delegate. The companions of the three rules that assume a distinct source are VERIFIED, so each property holds for every depositor who passes its own account. The missing program guard itself is finding F09.

Rules: `rule_deposit_mints_at_most_proportional_shares_process_deposit`, `rule_deposit_empty_vault_one_share_per_asset_process_deposit`, `rule_deposit_takes_exactly_amount_process_deposit`. Properties: `deposit_mints_at_most_proportional_shares`, `deposit_takes_what_was_agreed_and_mints_something`.

### G2. process_slash takes the vault's recorded assets account

`SlashContext` ties the vault assets account to the vault only through the PDA derivation, and makes no comparison with the key the vault records. The derivation is a hash the prover does not interpret; in the verified build it returns an arbitrary address. So the rule fails, and that a successful slash takes the recorded account is not established either way. In the program, the property holds exactly when the recorded key is the PDA, which the trusted creator is assumed to ensure. A direct comparison with the recorded key, as the deposit context makes, would make the property provable.

Rules: `rule_own_accounts_process_slash_vault_assets`. Properties: `handlers_accept_only_the_vaults_own_accounts`.

## Results by audit section

GOOD = VERIFIED, BAD = VIOLATED. For a reachability probe (a `cvlr_satisfy!` rule) GOOD means a successful execution was found, BAD that none exists.

### 1. Solvency

The vault never records more shares than assets. This is the shared invariant every other module assumes; it is proved by one step rule per handler.

| property | sort | component | status | rules (GOOD / BAD) | findings | job |
|---|---|---|---|---|---|---|
| `vault_solvent` | invariant | invariant_rules | **verified** | 7 / 0 | - | [job](https://prover.certora.com/output/60724/5347e7b11e7f4b5a9689d2b68e13b614?anonymousKey=3a00539623345cb8cfcf5c1dbc9519b8bb5ae874) |

**`vault_solvent`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward, process_slash). Shared invariant. The vault's recorded shares never exceed its recorded assets (shares <= assets; Vault::is_solvent, README 'Solvency'). Writers of `shares`: Vault::mint_shares (process_deposit, process_deposit_exact, process_deposit_with_fee) and Vault::burn_shares (process_redeem_shares). Writers of `assets`: Vault::add_token (process_deposit, process_deposit_exact, process_deposit_with_fee, process_update_reward) and Vault::del_token (process_redeem_shares, process_slash). process_deposit_with_fee_exact takes the vault mutably and is stepped too. No instruction of the program creates a Vault account, so there is no base case: the initial state is written outside the program by the vault's creator.

- GOOD `rule_vault_solvent_process_deposit`
- GOOD `rule_vault_solvent_process_deposit_exact`
- GOOD `rule_vault_solvent_process_deposit_with_fee`
- GOOD `rule_vault_solvent_process_deposit_with_fee_exact`
- GOOD `rule_vault_solvent_process_redeem_shares`
- GOOD `rule_vault_solvent_process_update_reward`
- GOOD `rule_vault_solvent_process_slash`

*Note:* No instruction creates a vault, so there is no base case: the proof is that a vault created solvent stays solvent under every handler.

### 2. The books match the token accounts

What the vault records agrees with the shares mint's supply and the vault's token balance, and the reward update writes exactly the balance.

| property | sort | component | status | rules (GOOD / BAD) | findings | job |
|---|---|---|---|---|---|---|
| `recorded_shares_equal_mint_supply` | invariant | protocol | **violated** | 4 / 1 | F01 | [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9) |
| `recorded_assets_backed_by_vault_token_account` | invariant | protocol | **violated** | 7 / 1 | F09 | [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9) |
| `recorded_assets_track_token_movement` | safety_property | protocol | **violated** | 5 / 3 | F09, F01, F10 | [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9) |
| `no_assets_without_shares` | invariant | protocol | **violated** | 12 / 1 | F05 | [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9) |
| `update_reward_books_the_vault_balance` | safety_property | vault_maintenance | **verified** | 3 / 0 | - | [job](https://prover.certora.com/output/60724/b978442bd04946f0ae90e7d27ea2327a?anonymousKey=79e74456fb5ec387d5019ac8d93f40f248a1963e) |

**`recorded_shares_equal_mint_supply`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares). The vault's recorded shares equal the supply of its shares mint. Every handler that mints or burns shares preserves it: if it holds before a successful process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact or process_redeem_shares, it holds after. If this fails, shares exist that the vault does not count (their holders cannot all redeem, and the price every other holder gets is wrong) or the vault counts shares nobody holds.

- GOOD `rule_shares_equal_mint_supply_process_deposit`
- GOOD `rule_shares_equal_mint_supply_process_deposit_exact`
- GOOD `rule_shares_equal_mint_supply_process_deposit_with_fee`
- BAD `rule_shares_equal_mint_supply_process_deposit_with_fee_exact` (finding F01)
- GOOD `rule_shares_equal_mint_supply_process_redeem_shares`

**`recorded_assets_backed_by_vault_token_account`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward, process_slash). The vault's recorded assets never exceed the balance of the vault assets token account. Every handler preserves it: if it holds before a successful process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward or process_slash, it holds after. If this fails, the vault promises holders assets it does not hold, and the last redeemers cannot be paid.

- BAD `rule_assets_backed_process_deposit` (finding F09)
- GOOD `rule_assets_backed_process_deposit_exact`
- GOOD `rule_assets_backed_process_deposit_with_fee`
- GOOD `rule_assets_backed_process_deposit_with_fee_exact`
- GOOD `rule_assets_backed_process_redeem_shares`
- GOOD `rule_assets_backed_process_update_reward`
- GOOD `rule_assets_backed_process_slash`
- GOOD `rule_assets_backed_process_deposit_distinct_accounts`

*Not established:* The balance is read from the account in the vault-assets position. Two positions holding the same key share no data in the model, so a fee paid to a fee account that is the vault assets account itself (vault.fee_token_account == vault.vault_assets_account, a configuration DepositWithFeeContext does not reject) does not show in that balance. At process_slash the account in that position is tied to the vault only by the PDA check, whose derivation is the stand-in of invariants/pda.rs (an arbitrary address per call), not by a comparison with vault.vault_assets_account (see rule_own_accounts_process_slash_vault_assets); the rule holds for whichever account the check accepts. At process_deposit the strict rule is VIOLATED for a transfer within one key and the companion rule_assets_backed_process_deposit_distinct_accounts covers every other call. There is no base case: no instruction creates a Vault or its token account.

*Note:* The VERIFIED rule at `process_deposit_with_fee_exact` holds trivially: the balance rises and the recorded assets do not move (F01).

**`recorded_assets_track_token_movement`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_slash). In a successful process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares or process_slash, the vault's recorded assets change by exactly the amount by which the balance of the vault assets token account changes. If this fails, assets enter or leave the vault's token account without being credited to or debited from the holders' recorded total, so a depositor's payment is not credited to the vault's books or a payout is not debited from them.

- BAD `rule_assets_track_tokens_process_deposit` (finding F09)
- GOOD `rule_assets_track_tokens_process_deposit_exact`
- GOOD `rule_assets_track_tokens_process_deposit_with_fee`
- BAD `rule_assets_track_tokens_process_deposit_with_fee_exact` (finding F01)
- GOOD `rule_assets_track_tokens_process_redeem_shares`
- BAD `rule_assets_track_tokens_process_slash` (finding F10)
- GOOD `rule_assets_track_tokens_process_deposit_distinct_accounts`
- GOOD `rule_assets_track_tokens_process_slash_distinct_accounts`

*Not established:* The balance is read from the account in the vault-assets position. Two positions holding the same key share no data in the model, so a fee paid to a fee account that is the vault assets account itself (vault.fee_token_account == vault.vault_assets_account, a configuration DepositWithFeeContext does not reject) does not show in that balance; by the code the property is false there for the two fee deposits (the fee arrives in the vault's token account unrecorded and is later booked as reward by process_update_reward), which the VERIFIED rule_assets_track_tokens_process_deposit_with_fee cannot show. At process_slash the account in the vault-assets position is tied to the vault only by the PDA check, whose derivation is the stand-in of invariants/pda.rs (see rule_own_accounts_process_slash_vault_assets). At process_deposit and process_slash the strict rules are VIOLATED for a transfer within one key and the ..._distinct_accounts companions cover every other call.

**`no_assets_without_shares`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward, process_slash). A vault with zero recorded shares has zero recorded assets. Every handler preserves it: if it holds before a successful process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward or process_slash, it holds after. If this fails, assets are recorded that no share can claim, and since a deposit into a vault with zero shares and positive assets mints zero shares, the vault can no longer take deposits.

- GOOD `rule_no_assets_without_shares_process_deposit`
- GOOD `rule_no_assets_without_shares_process_deposit_exact`
- GOOD `rule_no_assets_without_shares_process_deposit_with_fee`
- GOOD `rule_no_assets_without_shares_process_deposit_with_fee_exact`
- GOOD `rule_no_assets_without_shares_process_redeem_shares`
- BAD `rule_no_assets_without_shares_process_update_reward` (finding F05)
- GOOD `rule_no_assets_without_shares_process_slash`
- GOOD `rule_no_assets_without_shares_vault_deposit_assets`
- GOOD `rule_no_assets_without_shares_vault_deposit_assets_exact`
- GOOD `rule_no_assets_without_shares_vault_deposit_assets_with_fee`
- GOOD `rule_no_assets_without_shares_vault_deposit_assets_with_fee_exact`
- GOOD `rule_no_assets_without_shares_vault_redeem_shares`
- GOOD `rule_no_assets_without_shares_vault_process_slash`

*Not established:* Preservation only: there is no base case, because no instruction creates a Vault. The step fails at process_update_reward (expected failure), so the predicate is not an invariant of the program.

**`update_reward_books_the_vault_balance`** (process_update_reward). After a successful process_update_reward the vault's recorded assets equal the balance of the vault assets account it was given, are never lower than before the call, and the recorded shares are unchanged. If this fails, a permissionless caller can write an arbitrary asset total into the vault and move the share price, or erase assets that back the shares.

- GOOD `rule_update_reward_assets_equal_vault_assets_account_balance`
- GOOD `rule_update_reward_assets_not_lower`
- GOOD `rule_update_reward_shares_unchanged`

*Note:* The balance is the one the token model reads from the account passed in the vault-assets position (the shipped `spl_token_account_amount` is a stub that returns 0). That the account passed is the vault's recorded one is VERIFIED separately (`rule_own_accounts_process_update_reward`, section 6). What a caller can do with this permissionless instruction is in findings F02 and F05.

### 3. Share pricing and rounding on deposit

A deposit mints the proportional number of shares, rounded in the vault's favour, takes what was agreed, and does not dilute the existing holders or lose the depositor more than a rounding atom.

| property | sort | component | status | rules (GOOD / BAD) | findings | job |
|---|---|---|---|---|---|---|
| `deposit_mints_at_most_proportional_shares` | safety_property | deposits | **violated** | 6 / 4 | F04 | [job](https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2) |
| `deposit_shares_not_short_beyond_rounding` | safety_property | deposits | **verified** | 4 / 0 | - | [job](https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2) |
| `deposit_takes_what_was_agreed_and_mints_something` | safety_property | deposits | **partial** | 9 / 1 | - | [job](https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2) |
| `fee_deposit_mints_for_net_assets_only` | safety_property | fee_deposits | **violated** | 7 / 2 | F04 | [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966) |
| `share_price_never_decreases` | safety_property | protocol | **violated** | 10 / 2 | F04 | [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9) |
| `deposit_rounding_loss_bounded` | attack_vector | protocol | **violated** | 2 / 2 | F03 | [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9) |

**`deposit_mints_at_most_proportional_shares`** (process_deposit, process_deposit_exact). After a successful process_deposit or process_deposit_exact into a solvent vault (shares <= assets), the shares minted to the depositor never exceed the deposit's proportional part of the outstanding shares at the price before the deposit: minted * assets_before <= assets_taken * shares_before, where assets_taken is what entered the vault. When the vault is empty (zero shares and zero assets) the depositor gets exactly one share per asset taken. If this fails, a depositor receives more shares than it paid for and takes value from the existing holders.

- BAD `rule_deposit_mints_at_most_proportional_shares_process_deposit` (prover limitation, G1)
- GOOD `rule_deposit_mints_at_most_proportional_shares_process_deposit_distinct_source`
- BAD `rule_deposit_mints_at_most_proportional_shares_process_deposit_exact` (finding F04)
- GOOD `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets`
- BAD `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets_exact` (finding F04)
- BAD `rule_deposit_empty_vault_one_share_per_asset_process_deposit` (prover limitation, G1)
- GOOD `rule_deposit_empty_vault_one_share_per_asset_process_deposit_distinct_source`
- GOOD `rule_deposit_empty_vault_one_share_per_asset_process_deposit_exact`
- GOOD `rule_deposit_empty_vault_one_share_per_asset_vault_deposit_assets`
- GOOD `rule_deposit_empty_vault_one_share_per_asset_vault_deposit_assets_exact`

*Not established:* process_deposit when user_assets_account is the vault's assets account: not established. The two strict token-level rules (the inequality, and the empty-vault clause) are VIOLATED there, on a transfer the token model carries out and the Token program refuses unless the caller is owner or delegate of the vault's assets account; the Token program's authority check is not modelled, so no rule says what holds in that case on chain. For every other source both statements are VERIFIED in one rule each, at token level (rule_deposit_mints_at_most_proportional_shares_process_deposit_distinct_source, rule_deposit_empty_vault_one_share_per_asset_process_deposit_distinct_source). process_deposit_exact: the inequality does not hold (VIOLATED at token level and on the accounting function: expected_failures); its empty-vault clause is VERIFIED at token level with nothing else assumed. 'Minted' and 'entered the vault' are what the token CPI stand-ins moved: the Token program's owner, authority and mint checks are in no verdict, and one account passed in two positions is modelled as two accounts with equal keys.

**`deposit_shares_not_short_beyond_rounding`** (process_deposit, process_deposit_exact). After a successful process_deposit or process_deposit_exact with argument `amount` into a solvent vault with outstanding shares, the shares minted are the proportional amount rounded down and never less: (minted + 1) * assets_before > amount * shares_before. If this fails, the depositor is given fewer shares than the price before the deposit entitles it to, beyond the one-share rounding.

- GOOD `rule_deposit_shares_not_short_beyond_rounding_process_deposit`
- GOOD `rule_deposit_shares_not_short_beyond_rounding_process_deposit_exact`
- GOOD `rule_deposit_shares_not_short_beyond_rounding_vault_deposit_assets`
- GOOD `rule_deposit_shares_not_short_beyond_rounding_vault_deposit_assets_exact`

**`deposit_takes_what_was_agreed_and_mints_something`** (process_deposit, process_deposit_exact). A successful process_deposit with argument `amount` decreases the depositor's assets account by exactly `amount`. A successful process_deposit_exact decreases it by at least one asset and by no more than `amount`. Both mint at least one share to the depositor's shares account; a deposit that would mint zero shares does not succeed. If this fails, a depositor pays more than it agreed to, or pays and receives nothing.

- BAD `rule_deposit_takes_exactly_amount_process_deposit` (prover limitation, G1)
- GOOD `rule_deposit_token_movements_assets_process_deposit_distinct_source`
- GOOD `rule_deposit_exact_takes_at_most_amount_process_deposit_exact`
- GOOD `rule_deposit_token_movements_assets_from_user_process_deposit_exact`
- GOOD `rule_deposit_token_movements_assets_to_vault_process_deposit_exact`
- GOOD `rule_deposit_token_movements_shares_process_deposit`
- GOOD `rule_deposit_token_movements_shares_process_deposit_exact`
- GOOD `rule_deposit_accounting_takes_amount_and_mints_vault_deposit_assets`
- GOOD `rule_deposit_accounting_takes_and_mints_at_least_one_vault_deposit_assets_exact`
- GOOD `rule_deposit_accounting_takes_at_most_amount_vault_deposit_assets_exact`

*Not established:* process_deposit, 'decreases the depositor's assets account by exactly amount', when user_assets_account is the vault's assets account: not established. The rule with nothing assumed is VIOLATED there, on a transfer the token model carries out and the Token program refuses unless the caller is owner or delegate of the vault's assets account (not modelled). For every other source it is VERIFIED in one rule at token level (rule_deposit_token_movements_assets_process_deposit_distinct_source). Every other clause is VERIFIED at token level with nothing assumed: process_deposit_exact takes at least one asset and no more than amount, and both handlers credit at least one share token.

**`fee_deposit_mints_for_net_assets_only`** (process_deposit_with_fee, process_deposit_with_fee_exact). After a successful process_deposit_with_fee or process_deposit_with_fee_exact into a solvent vault, the shares minted never exceed the proportional part of the outstanding shares bought by the assets that entered the vault (the fee buys no shares): minted * assets_before <= assets_to_vault * shares_before, and on an empty vault (zero shares, zero assets) minted equals assets_to_vault. If this fails, the depositor gets shares for the fee or for nothing, at the existing holders' cost.

- GOOD `rule_fee_deposit_mints_proportionally_with_fee`
- BAD `rule_fee_deposit_mints_proportionally_with_fee_exact` (finding F04)
- GOOD `rule_fee_deposit_mints_one_to_one_on_empty_vault_with_fee`
- GOOD `rule_fee_deposit_mints_one_to_one_on_empty_vault_with_fee_exact`
- GOOD `rule_fee_deposit_accounting_mints_proportionally_with_fee`
- BAD `rule_fee_deposit_accounting_mints_proportionally_with_fee_exact` (finding F04)
- GOOD `rule_fee_deposit_accounting_exact_path_mint_excess_below_one_atom`
- GOOD `rule_fee_deposit_accounting_mints_one_to_one_on_empty_vault_with_fee`
- GOOD `rule_fee_deposit_accounting_mints_one_to_one_on_empty_vault_with_fee_exact`

*Not established:* process_deposit_with_fee: both clauses are proved at the handler and at the accounting function. process_deposit_with_fee_exact: the empty-vault clause is proved at the handler and at the accounting function; the proportional bound is VIOLATED at both (expected failures), by less than one asset atom's worth of shares per call (rule_fee_deposit_accounting_exact_path_mint_excess_below_one_atom, VERIFIED, at the accounting function only: the one-atom bound is not stated on the token accounts). Every token balance and supply here is the cvlr-solana token model's (the program's CPI helpers are empty stubs; the model performs none of the Token program's checks). The account model keeps two balances for two positions that carry one key, where the chain has one, so the handler-level verdicts cover pairwise-distinct token accounts. Two configurations the chain admits are not represented: the vault's fee account being its own assets account (the vault creator's choice), and the fee account being the depositor's assets account (the `_aliased` rules, where the model's two balances were re-derived for the chain by hand: on chain the one account falls by the net amount and receives nothing). In the verified build the exact path returns an all-zero effect on a zero divisor (shares == 0 < assets) where the native program fails; the VERIFIED rules for it hold on that superset of successes.

**`share_price_never_decreases`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward). No dilution. For a solvent vault, no successful process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares or process_update_reward lowers the assets backing each share: assets_after * shares_before >= assets_before * shares_after (README, 'No dilution'; process_slash is the one intended exception). If this fails, an ordinary user action transfers value away from the existing holders.

- GOOD `rule_share_price_never_decreases_process_deposit`
- BAD `rule_share_price_never_decreases_process_deposit_exact` (finding F04)
- GOOD `rule_share_price_never_decreases_process_deposit_with_fee`
- GOOD `rule_share_price_never_decreases_process_deposit_with_fee_exact`
- GOOD `rule_share_price_never_decreases_process_redeem_shares`
- GOOD `rule_share_price_never_decreases_process_update_reward`
- GOOD `rule_share_price_never_decreases_vault_deposit_assets`
- BAD `rule_share_price_never_decreases_vault_deposit_assets_exact` (finding F04)
- GOOD `rule_share_price_never_decreases_vault_deposit_assets_with_fee`
- GOOD `rule_share_price_never_decreases_vault_deposit_assets_with_fee_exact`
- GOOD `rule_share_price_never_decreases_vault_redeem_shares`
- GOOD `rule_share_price_never_decreases_vault_update_reward`

*Not established:* At process_deposit_with_fee_exact the rules hold because vault_deposit_assets_with_fee_exact writes neither recorded total: the recorded price cannot move there. The tokens and the shares do move without being recorded (rule_shares_equal_mint_supply_process_deposit_with_fee_exact and rule_assets_track_tokens_process_deposit_with_fee_exact, both VIOLATED), so the rules say nothing about the real backing of a share at that handler.

*Note:* At `process_deposit_with_fee_exact` the rule is VERIFIED only because the handler writes nothing to the vault (F01).

**`deposit_rounding_loss_bounded`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact). Inflation attack. An actor who goes first can inflate the share price (deposit a dust amount, send assets to the vault's token account, have process_update_reward book them) so that a later depositor's shares round down and the depositor loses assets to the earlier holder. For a solvent vault, immediately after a successful process_deposit, process_deposit_exact, process_deposit_with_fee or process_deposit_with_fee_exact, the assets the minted shares can be redeemed for at the vault's new price are at least the assets that entered the vault for them minus one atom (README, 'Inflation attack': with the exact deposit the loss is limited to 1 atom).

- BAD `rule_deposit_rounding_loss_bounded_vault_deposit_assets` (finding F03)
- GOOD `rule_deposit_rounding_loss_bounded_vault_deposit_assets_exact`
- BAD `rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee` (finding F03)
- GOOD `rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee_exact`

*Not established:* Checked on the accounting functions crate::operations::vault_deposit_assets* only: the minted shares and the assets that entered the vault are the function's shares_to_user and assets_to_vault, the amounts the handler hands to the mint and transfer CPIs, not the token amounts moved; the handler's validation and CPIs are outside the rules. Handler-level rules over the token amounts are not in the module: those of process_deposit and process_deposit_with_fee were VIOLATED in the round-2 --rule job J1 (b7eecc117c8a41ccb9f4843e45e5e838) and were left out so that the full run fits one job (the slowest and the third-slowest rule of J1; the round-1 judge does not require them); those of process_deposit_exact and process_deposit_with_fee_exact TIMED OUT once in round 1 (job ad522aec0adb45acb5ac907334267abc) and were not tried again.

*Note:* The VERIFIED rule for the fee-charging exact deposit does not mean its depositor is protected: that handler's minted shares are not recorded at all (F01).

### 4. Redemption

A redemption burns exactly the shares asked, pays their proportional part of the assets rounded down, pays it to the redeemer, and a deposit followed by a redemption gives no profit.

| property | sort | component | status | rules (GOOD / BAD) | findings | job |
|---|---|---|---|---|---|---|
| `redeem_pays_at_most_proportional_assets` | safety_property | redemption | **partial** | 4 / 0 | - | [job](https://prover.certora.com/output/60724/05e5d164c46f46e884d5121bacb4e717?anonymousKey=5d0490cbfa1d4de4631a82dff931015dbbe3eeef) |
| `redeem_not_short_beyond_rounding` | safety_property | redemption | **partial** | 4 / 0 | - | [job](https://prover.certora.com/output/60724/05e5d164c46f46e884d5121bacb4e717?anonymousKey=5d0490cbfa1d4de4631a82dff931015dbbe3eeef) |
| `redeem_burns_exactly_and_pays_the_redeemer` | safety_property | redemption | **partial** | 4 / 0 | - | [job](https://prover.certora.com/output/60724/05e5d164c46f46e884d5121bacb4e717?anonymousKey=5d0490cbfa1d4de4631a82dff931015dbbe3eeef) |
| `deposit_then_redeem_gives_no_profit` | attack_vector | redemption | **partial** | 9 / 0 | - | [job](https://prover.certora.com/output/60724/05e5d164c46f46e884d5121bacb4e717?anonymousKey=5d0490cbfa1d4de4631a82dff931015dbbe3eeef) |

**`redeem_pays_at_most_proportional_assets`** (process_redeem_shares). After a successful process_redeem_shares of `amount` shares from a solvent vault, the assets paid to the redeemer never exceed the redeemed shares' proportional part of the recorded assets before the call: paid * shares_before <= amount * assets_before. If this fails, a redeemer takes assets that belong to the remaining holders.

- GOOD `rule_redeem_pays_at_most_proportional_assets`
- GOOD `rule_redeem_pays_the_redeemer_the_recorded_decrease`
- GOOD `rule_redeem_pays_at_most_proportional_assets_accounting`
- GOOD `rule_redeem_handler_applies_vault_redeem_shares`

*Not established:* The bound is proved at the handler on what the vault's recorded assets decrease by (rule_redeem_pays_at_most_proportional_assets). That this decrease is what is 'paid to the redeemer' is rule_redeem_pays_the_redeemer_the_recorded_decrease, a statement about a token balance. In the repository's source the token CPI functions (processor/spl_token_utils.rs) are empty stubs: the shipped program moves no token. The statement is about the amounts and the accounts the handler hands to its CPI functions, as the cvlr-solana token models move them, with distinct accounts in disjoint memory; the models perform none of the Token program's checks (owner, authority and signer, mint match).

**`redeem_not_short_beyond_rounding`** (process_redeem_shares). After a successful process_redeem_shares of `amount` shares from a vault with outstanding shares (shares_before > 0), the assets paid are the proportional amount rounded down and never less: (paid + 1) * shares_before > amount * assets_before. If this fails, the redeemer is paid less than its shares are worth, beyond the one-atom rounding.

- GOOD `rule_redeem_not_short_beyond_rounding`
- GOOD `rule_redeem_pays_the_redeemer_the_recorded_decrease`
- GOOD `rule_redeem_not_short_beyond_rounding_accounting_shares_outstanding`
- GOOD `rule_redeem_handler_applies_vault_redeem_shares`

*Not established:* The inequality is proved at the handler, under the property's own precondition shares_before > 0, on what the vault's recorded assets decrease by (rule_redeem_not_short_beyond_rounding). That this decrease is what the redeemer is paid is rule_redeem_pays_the_redeemer_the_recorded_decrease, a statement about a token balance. In the repository's source the token CPI functions (processor/spl_token_utils.rs) are empty stubs: the shipped program moves no token. The statement is about the amounts and the accounts the handler hands to its CPI functions, as the cvlr-solana token models move them, with distinct accounts in disjoint memory; the models perform none of the Token program's checks (owner, authority and signer, mint match).

**`redeem_burns_exactly_and_pays_the_redeemer`** (process_redeem_shares). A successful process_redeem_shares with argument `amount` decreases the user_shares_account balance by exactly `amount`, increases the user_assets_account balance by exactly what the vault's recorded assets decrease by, and never succeeds when user_assets_account is the vault assets account itself. If this fails, shares are burned without the redeemer being paid, or the redeemer is paid without giving up the shares.

- GOOD `rule_redeem_burns_exactly_amount`
- GOOD `rule_redeem_pays_the_redeemer_the_recorded_decrease`
- GOOD `rule_redeem_never_pays_into_the_passed_vault_assets_account`
- GOOD `rule_redeem_never_pays_into_the_recorded_vault_assets_account`

*Not established:* One on-chain account passed in two positions is covered only as two accounts with equal keys and separate data (the accounts of a rule never share data). In the repository's source the token CPI functions (processor/spl_token_utils.rs) are empty stubs: the shipped program moves no token. The statement is about the amounts and the accounts the handler hands to its CPI functions, as the cvlr-solana token models move them, with distinct accounts in disjoint memory; the models perform none of the Token program's checks (owner, authority and signer, mint match). No rule says WHOSE shares are burned: the handler requires a signer at position 5 and compares it with nothing, so the property must not be read as 'only the holder can redeem its shares' (on chain that is the Token program's burn check).

**`deposit_then_redeem_gives_no_profit`** (process_deposit, process_deposit_exact, process_redeem_shares). Spans a sequence. A depositor could try to extract value through rounding by depositing and immediately redeeming. Starting from a solvent vault, a successful process_deposit or process_deposit_exact followed immediately by a successful process_redeem_shares of exactly the shares just minted pays out no more assets than the deposit took from the depositor.

- GOOD `rule_deposit_then_redeem_gives_no_profit_accounting_deposit`
- GOOD `rule_deposit_then_redeem_gives_no_profit_accounting_deposit_exact`
- GOOD `rule_deposit_accounting_returns_what_it_records_vault_deposit_assets`
- GOOD `rule_deposit_accounting_returns_what_it_records_vault_deposit_assets_exact`
- GOOD `rule_redeem_accounting_returns_what_it_records`
- GOOD `rule_deposit_handler_applies_vault_deposit_assets`
- GOOD `rule_deposit_exact_handler_applies_vault_deposit_assets_exact`
- GOOD `rule_redeem_handler_applies_vault_redeem_shares`
- GOOD `rule_redeem_pays_the_redeemer_the_recorded_decrease`

*Not established:* No rule runs two handlers in sequence. The direct handler-level sequence rules in recorded terms (rule_deposit_then_redeem_gives_no_profit_process_deposit and rule_deposit_then_redeem_gives_no_profit_process_deposit_exact: the deposit handler, then process_redeem_shares on the same AccountInfos with the two user token accounts in swapped positions, of exactly the rise of the recorded shares, asserting that the recorded assets end no lower than they started) were submitted alone in job f9801e110c284f70b36c7106ae5f417e and both ended TIMEOUT at the 60-minute job limit (about 2^27 paths, 50 % proved; about 2^28 paths, 12 % proved); they were removed from the module and have no verdict. What this module proves instead, all VERIFIED, gives the property in RECORDED terms (the vault's recorded assets fall across the redeem by no more than they rose across the deposit) by a composition done by hand, not by one rule: (a) on the accounting functions, vault_deposit_assets or vault_deposit_assets_exact followed by vault_redeem_shares of exactly shares_to_user on one solvent Vault returns assets_to_user <= assets_to_vault (rule_deposit_then_redeem_gives_no_profit_accounting_deposit, rule_deposit_then_redeem_gives_no_profit_accounting_deposit_exact); (b) the returned amounts are the recorded changes (rule_deposit_accounting_returns_what_it_records_vault_deposit_assets, rule_deposit_accounting_returns_what_it_records_vault_deposit_assets_exact, rule_redeem_accounting_returns_what_it_records); (c) a successful call of each handler changes the recorded shares and assets exactly as its accounting function does on a Vault with the same recorded amounts, whatever accounts the call is given (rule_deposit_handler_applies_vault_deposit_assets, rule_deposit_exact_handler_applies_vault_deposit_assets_exact, rule_redeem_handler_applies_vault_redeem_shares). The composition uses that the three accounting functions read and write only the recorded shares and assets. In (c) for the two deposits, Vault::mint_shares and Vault::add_token refuse a zero amount with panic!() in the verified build, so the model call prunes such a path instead of returning Err, and the assertion that the model call is Ok cannot observe a handler success on which the separate call would have refused that way. Token side. Redeem leg, this module: the redeemer's assets account rises by exactly the recorded decrease (rule_redeem_pays_the_redeemer_the_recorded_decrease). Deposit legs, left to the deposits module (not repeated here; names and verdicts as in deposits.status.json at hand-over, all five VERIFIED in its last full job edc3ca5aa423472ea23125333430db49): the depositor's shares account rises by exactly the recorded shares minted, so 'the shares just minted' is the rise of the recorded shares (rule_deposit_token_movements_shares_process_deposit, rule_deposit_token_movements_shares_process_deposit_exact); for process_deposit_exact the depositor's assets account falls by exactly the recorded rise (rule_deposit_token_movements_assets_from_user_process_deposit_exact; vault side rule_deposit_token_movements_assets_to_vault_process_deposit_exact); for process_deposit the same only when the depositor's assets account is not the vault's assets account (rule_deposit_token_movements_assets_process_deposit_distinct_source). For process_deposit with the vault's assets account as the source the property is NOT established, and under the token model it is false: the deposit takes nothing, the redeem pays out (deposits module: rule_deposit_takes_exactly_amount_process_deposit and rule_deposit_rejects_vault_assets_account_as_source_process_deposit, both VIOLATED). That case needs BOTH of two things: the program lacks a guard of its own that process_deposit_exact, both fee deposits and process_redeem_shares have (the require_ne! is commented out in processor/deposit.rs); AND the Token program would have to accept a transfer from the vault's assets account to itself authorised by a key that is neither its owner nor its delegate, which SPL Token refuses (it validates the authority before its self-transfer return), while in the shipped source the CPI is an empty stub and nothing checks. Who acts: any signer; it chooses user_assets_account. The PDA stand-ins (invariants/pda.rs) are on the path of every deposit-handler rule: those verdicts hold for every outcome of the derivation and establish nothing about which address is accepted. In the repository's source the token CPI functions (processor/spl_token_utils.rs) are empty stubs: the shipped program moves no token. The statement is about the amounts and the accounts the handler hands to its CPI functions, as the cvlr-solana token models move them, with distinct accounts in disjoint memory; the models perform none of the Token program's checks (owner, authority and signer, mint match).

### 5. Fees

The fee is the configured rate of what the depositor pays, no more and no less, the three parties' balances add up, a zero rate behaves like the plain deposit, and a collected fee is paid once.

| property | sort | component | status | rules (GOOD / BAD) | findings | job |
|---|---|---|---|---|---|---|
| `fee_deposit_total_cost_bounded` | safety_property | fee_deposits | **violated** | 5 / 1 | F12 | [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966) |
| `fee_deposit_conserves_assets` | safety_property | fee_deposits | **partial** | 2 / 0 | - | [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966) |
| `fee_never_exceeds_configured_rate` | safety_property | fee_deposits | **partial** | 4 / 0 | - | [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966) |
| `fee_not_below_configured_rate` | safety_property | fee_deposits | **violated** | 3 / 4 | F12, F07 | [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966) |
| `fee_charged_whenever_rate_is_set` | safety_property | fee_deposits | **violated** | 0 / 6 | F06 | [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966) |
| `zero_fee_rate_matches_plain_deposit` | safety_property | fee_deposits | **violated** | 6 / 2 | F01 | [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966) |
| `collected_fee_paid_once` | safety_property | fee_deposits | **partial** | 2 / 0 | - | [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966) |

**`fee_deposit_total_cost_bounded`** (process_deposit_with_fee, process_deposit_with_fee_exact). A successful process_deposit_with_fee or process_deposit_with_fee_exact with argument `amount` decreases the depositor's assets account, for the assets sent to the vault and the fee together, by no more than `amount`; process_deposit_with_fee decreases it by exactly `amount`. If this fails, the depositor pays more than it authorised.

- GOOD `rule_fee_deposit_cost_exactly_amount_with_fee`
- BAD `rule_fee_deposit_cost_exactly_amount_with_fee_aliased` (finding F12)
- GOOD `rule_fee_deposit_cost_at_most_amount_with_fee`
- GOOD `rule_fee_deposit_cost_at_most_amount_with_fee_exact`
- GOOD `rule_fee_deposit_accounting_cost_exactly_amount_with_fee`
- GOOD `rule_fee_deposit_accounting_cost_at_most_amount_with_fee_exact`

*Not established:* 'Exactly amount' at process_deposit_with_fee is proved for a fee account whose key differs from the depositor's assets account's key (a case split, rule_fee_deposit_cost_exactly_amount_with_fee). The other half of the split, equal keys, is rule_fee_deposit_cost_exactly_amount_with_fee_aliased, VIOLATED (expected failure): the fee leg is then a transfer of the account to itself and the account falls by amount - fee. 'At most amount' is proved at both handlers with no assumption. Every token balance and supply here is the cvlr-solana token model's (the program's CPI helpers are empty stubs; the model performs none of the Token program's checks). The account model keeps two balances for two positions that carry one key, where the chain has one, so the handler-level verdicts cover pairwise-distinct token accounts. Two configurations the chain admits are not represented: the vault's fee account being its own assets account (the vault creator's choice), and the fee account being the depositor's assets account (the `_aliased` rules, where the model's two balances were re-derived for the chain by hand: on chain the one account falls by the net amount and receives nothing).

**`fee_deposit_conserves_assets`** (process_deposit_with_fee, process_deposit_with_fee_exact). In a successful process_deposit_with_fee or process_deposit_with_fee_exact (with the depositor's assets account, the vault assets account and the fee account pairwise distinct), what leaves the depositor's assets account equals what the vault assets account gains plus what the fee account gains. If this fails, part of the payment is created, lost, or credited twice among the three parties.

- GOOD `rule_fee_deposit_conserves_assets_with_fee`
- GOOD `rule_fee_deposit_conserves_assets_with_fee_exact`

*Not established:* Nothing of the property's text is left out: both handler rules assume exactly its hypothesis (the depositor's assets account, the vault assets account and the fee account pairwise distinct, as keys) and nothing else. What the rules establish is which accounts and amounts the program hands to the token model's two transfers: every token balance here is the cvlr-solana token model's (the program's CPI helpers are empty stubs, and the model performs none of the Token program's checks). The account model keeps two balances for two positions that carry one key, where the chain has one; the form without the distinctness hypothesis timed out in --rule job 1 and is not in the module.

**`fee_never_exceeds_configured_rate`** (process_deposit_with_fee, process_deposit_with_fee_exact). In a successful process_deposit_with_fee or process_deposit_with_fee_exact the fee received by the fee account never exceeds the configured rate applied to the depositor's total payment: fee * 10000 <= (assets_to_vault + fee) * fee_bps. If this fails, the depositor is charged more than the fee rate the vault advertises.

- GOOD `rule_fee_never_exceeds_rate_with_fee`
- GOOD `rule_fee_never_exceeds_rate_with_fee_exact`
- GOOD `rule_fee_accounting_never_exceeds_rate_with_fee`
- GOOD `rule_fee_accounting_never_exceeds_rate_with_fee_exact`

*Not established:* Proved at both handlers with no assumption, and at both accounting functions. Every token balance and supply here is the cvlr-solana token model's (the program's CPI helpers are empty stubs; the model performs none of the Token program's checks). The account model keeps two balances for two positions that carry one key, where the chain has one, so the handler-level verdicts cover pairwise-distinct token accounts. Two configurations the chain admits are not represented: the vault's fee account being its own assets account (the vault creator's choice), and the fee account being the depositor's assets account (the `_aliased` rules, where the model's two balances were re-derived for the chain by hand: on chain the one account falls by the net amount and receives nothing). In the first configuration the chain's single account gains assets_to_vault + fee, so 'the fee received by the fee account' has no separate reading there; in the second the model's fee position gains nothing and the bound holds trivially.

**`fee_not_below_configured_rate`** (process_deposit_with_fee, process_deposit_with_fee_exact). In a successful process_deposit_with_fee or process_deposit_with_fee_exact the fee received by the fee account is the configured rate applied to the depositor's total payment, rounded down and never less: (fee + 1) * 10000 > (assets_to_vault + fee) * fee_bps. If this fails, the fee recipient collects less than the configured rate and depositors can choose the cheaper path.

- GOOD `rule_fee_not_below_rate_with_fee`
- BAD `rule_fee_not_below_rate_with_fee_aliased` (finding F12)
- BAD `rule_fee_not_below_rate_with_fee_exact` (finding F07)
- BAD `rule_fee_not_below_rate_with_fee_exact_aliased` (finding F12)
- GOOD `rule_fee_accounting_not_below_rate_with_fee`
- BAD `rule_fee_accounting_not_below_rate_with_fee_exact` (finding F07)
- GOOD `rule_fee_accounting_exact_path_fee_is_floor_of_rate_on_net`

*Not established:* process_deposit_with_fee: proved for a fee account whose key differs from the depositor's assets account's key (a case split, rule_fee_not_below_rate_with_fee); the other half, equal keys, is rule_fee_not_below_rate_with_fee_aliased, VIOLATED (expected failure): the fee account receives nothing. process_deposit_with_fee_exact: the statement is VIOLATED in both halves and at the accounting function (expected failures): the exact path applies the rate to the net amount (rule_fee_accounting_exact_path_fee_is_floor_of_rate_on_net, VERIFIED, says exactly what it charges). Every token balance and supply here is the cvlr-solana token model's (the program's CPI helpers are empty stubs; the model performs none of the Token program's checks). The account model keeps two balances for two positions that carry one key, where the chain has one, so the handler-level verdicts cover pairwise-distinct token accounts. Two configurations the chain admits are not represented: the vault's fee account being its own assets account (the vault creator's choice), and the fee account being the depositor's assets account (the `_aliased` rules, where the model's two balances were re-derived for the chain by hand: on chain the one account falls by the net amount and receives nothing).

**`fee_charged_whenever_rate_is_set`** (process_deposit_with_fee, process_deposit_with_fee_exact). When the vault's fee_bps is greater than zero, every successful process_deposit_with_fee or process_deposit_with_fee_exact that mints shares transfers a fee greater than zero to the fee account (README: fee_bps > 0 implies fee > 0). If this fails, a depositor can avoid the fee, for example by depositing in amounts whose fee rounds to zero, and the fee recipient loses revenue.

- BAD `rule_fee_charged_when_rate_set_with_fee` (finding F06)
- BAD `rule_fee_charged_when_rate_set_with_fee_aliased` (finding F06)
- BAD `rule_fee_charged_when_rate_set_with_fee_exact` (finding F06)
- BAD `rule_fee_charged_when_rate_set_with_fee_exact_aliased` (finding F06)
- BAD `rule_fee_accounting_charged_when_rate_set_with_fee` (finding F06)
- BAD `rule_fee_accounting_charged_when_rate_set_with_fee_exact` (finding F06)

*Not established:* No part of the property is established: the statement is VIOLATED at both handlers, in both halves of the case split on the fee account's key, and at both accounting functions (expected failures). Every token balance and supply here is the cvlr-solana token model's (the program's CPI helpers are empty stubs; the model performs none of the Token program's checks). The account model keeps two balances for two positions that carry one key, where the chain has one, so the handler-level verdicts cover pairwise-distinct token accounts. Two configurations the chain admits are not represented: the vault's fee account being its own assets account (the vault creator's choice), and the fee account being the depositor's assets account (the `_aliased` rules, where the model's two balances were re-derived for the chain by hand: on chain the one account falls by the net amount and receives nothing).

**`zero_fee_rate_matches_plain_deposit`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact). When fee_bps is zero, process_deposit_with_fee transfers no fee and changes the vault's recorded shares and assets exactly as process_deposit does for the same vault and amount, and process_deposit_with_fee_exact transfers no fee and changes them exactly as process_deposit_exact does (README: with no fee configured the fee deposit and the plain deposit are equivalent). If this fails, the fee path prices or records a deposit differently from the plain path even when no fee applies.

- GOOD `rule_zero_fee_rate_transfers_no_fee_with_fee`
- GOOD `rule_zero_fee_rate_transfers_no_fee_with_fee_exact`
- GOOD `rule_zero_fee_rate_matches_plain_deposit_with_fee`
- BAD `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact` (finding F01)
- GOOD `rule_zero_fee_rate_accounting_charges_no_fee_with_fee`
- GOOD `rule_zero_fee_rate_accounting_charges_no_fee_with_fee_exact`
- GOOD `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee`
- BAD `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact` (finding F01)

*Not established:* process_deposit and process_deposit_exact are represented by their accounting functions (vault_deposit_assets, vault_deposit_assets_exact), not run as handlers: their account validation, PDA checks and CPIs are outside. The comparison is made where both sides succeed; that one side succeeds whenever the other does is not checked. For process_deposit_with_fee_exact the equality of the recorded shares and assets is VIOLATED (expected failures). 'Transfers no fee' is proved at both handlers as 'the fee account's token amount is unchanged'. Every token balance and supply here is the cvlr-solana token model's (the program's CPI helpers are empty stubs; the model performs none of the Token program's checks). The account model keeps two balances for two positions that carry one key, where the chain has one, so the handler-level verdicts cover pairwise-distinct token accounts. Two configurations the chain admits are not represented: the vault's fee account being its own assets account (the vault creator's choice), and the fee account being the depositor's assets account (the `_aliased` rules, where the model's two balances were re-derived for the chain by hand: on chain the one account falls by the net amount and receives nothing). In either configuration 'the fee account's amount is unchanged' is false on chain (the single account gains, or loses, the net amount) and the model proves it for its second balance: the 'transfers no fee' verdicts cover a fee account distinct from the vault assets account and from the depositor's assets account.

**`collected_fee_paid_once`** (vault_collect_fee). Fee collection pays out exactly the accrued fee_amount, clears it so that an immediately repeated collection pays zero, and leaves the vault's shares and assets unchanged. Checked at the accounting function vault_collect_fee, because the handler process_collect_fee is not part of the build. If this fails, the admin can collect the same fee twice out of the depositors' assets.

- GOOD `rule_collected_fee_paid_in_full_and_cleared`
- GOOD `rule_collected_fee_repeat_pays_zero`

*Not established:* Checked at the accounting function vault_collect_fee only, as the property says: the handler process_collect_fee is not in the build, so its admin check, its account validation and its transfer of the paid amount are not covered.

*Note:* The handler `process_collect_fee` is not part of the build (`processor/collect_fee.rs` is not declared in `processor/mod.rs`), so its admin check and its transfer are not verified. Note also that no deposit ever increases `fee_amount`: the fee is transferred straight to the fee account.

### 6. Who may act, and on which accounts

Fund movements need the user's signature, a slash needs the slash admin, and every handler accepts only the vault's own accounts and a vault the program owns.

| property | sort | component | status | rules (GOOD / BAD) | findings | job |
|---|---|---|---|---|---|---|
| `user_fund_movements_require_signer` | safety_property | protocol | **partial** | 3 / 0 | - | [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9) |
| `slash_only_by_slash_admin` | safety_property | vault_maintenance | **verified** | 2 / 0 | - | [job](https://prover.certora.com/output/60724/b978442bd04946f0ae90e7d27ea2327a?anonymousKey=79e74456fb5ec387d5019ac8d93f40f248a1963e) |
| `handlers_accept_only_the_vaults_own_accounts` | safety_property | protocol | **violated** | 5 / 2 | F11 | [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9) |
| `vault_account_owned_by_program` | safety_property | protocol | **violated** | 0 / 7 | F08 | [job](https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9) |
| `deposit_rejects_vault_assets_account_as_source` | attack_vector | deposits | **violated** | 1 / 1 | F09 | [job](https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2) |

**`user_fund_movements_require_signer`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares). process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact and process_redeem_shares succeed only when the authority account, which the token transfer or burn is made under, has signed the transaction. If this fails, anyone can move another user's assets into the vault or burn another user's shares.

- GOOD `rule_requires_signer_deposit_context_load`
- GOOD `rule_requires_signer_deposit_with_fee_context_load`
- GOOD `rule_requires_signer_redeem_shares_context_load`

*Not established:* The rules prove that the handler's validation (crate::loaders::<Context>::load, the first statement of each handler) accepts only a signer in the authority position. That the handler then makes the token transfer or burn under that same account is not observable: the program's CPI functions are empty stubs, and the stand-ins of invariants/cpi.rs ignore the authority.

*Note:* The program checks that a signer is present. It does not check that the signer controls the token account being debited or burned; that is the Token program's check, which the shipped stubs and the token model do not make.

**`slash_only_by_slash_admin`** (process_slash). process_slash succeeds only when its authority account has signed and its key is the slash_admin recorded in the vault. If this fails, anyone can move assets out of the vault.

- GOOD `rule_slash_authority_is_signer`
- GOOD `rule_slash_authority_is_slash_admin`

**`handlers_accept_only_the_vaults_own_accounts`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward, process_slash). Every account a handler takes in a role the vault records must be the recorded one. A successful process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward or process_slash implies: the vault assets account passed is vault.vault_assets_account; the assets mint passed (where the handler takes one) is vault.assets_mint; the shares mint passed (where it takes one) is vault.shares_mint; the fee account passed (fee deposits) is vault.fee_token_account; and the token program passed (where it takes one) is the SPL Token program. If this fails, a caller can substitute a look-alike account: have assets sent to or read from an account it controls, mint or burn a different mint, or route the fee elsewhere, while the vault's books change as if the real accounts had been used.

- GOOD `rule_own_accounts_deposit_context_load`
- GOOD `rule_own_accounts_deposit_with_fee_context_load`
- GOOD `rule_own_accounts_redeem_shares_context_load`
- GOOD `rule_own_accounts_process_update_reward`
- BAD `rule_own_accounts_process_slash_vault_assets` (prover limitation, G2)
- BAD `rule_own_accounts_process_slash_assets_mint` (finding F11)
- GOOD `rule_own_accounts_slash_context_load_token_program`

*Not established:* (a) For process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact and process_redeem_shares, and for the token program of process_slash, the conditions are shown on crate::loaders::<Context>::load, the handler's first statement, not on the whole handler. (b) That process_slash takes the vault's recorded assets account is NOT established: SlashContext::validate compares the account only with the PDA derivation, which the stand-in of invariants/pda.rs leaves arbitrary, and never with vault.vault_assets_account (rule_own_accounts_process_slash_vault_assets, VIOLATED, prover limitation). (c) That process_slash takes the recorded assets mint is refuted (rule_own_accounts_process_slash_assets_mint, VIOLATED, genuine issue).

**`vault_account_owned_by_program`** (process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward, process_slash). The vault account every handler deserializes and trusts must be owned by this program. A successful process_deposit, process_deposit_exact, process_deposit_with_fee, process_deposit_with_fee_exact, process_redeem_shares, process_update_reward or process_slash implies that the vault account's owner is the program id. If this fails, a caller can pass an account it crafted itself as the vault, with any admin keys, totals and account addresses it likes, and the program acts on it.

- BAD `rule_vault_owned_by_program_process_deposit` (finding F08)
- BAD `rule_vault_owned_by_program_process_deposit_exact` (finding F08)
- BAD `rule_vault_owned_by_program_process_deposit_with_fee` (finding F08)
- BAD `rule_vault_owned_by_program_process_deposit_with_fee_exact` (finding F08)
- BAD `rule_vault_owned_by_program_process_redeem_shares` (finding F08)
- BAD `rule_vault_owned_by_program_process_update_reward` (finding F08)
- BAD `rule_vault_owned_by_program_process_slash` (finding F08)

**`deposit_rejects_vault_assets_account_as_source`** (process_deposit, process_deposit_exact). Passing the vault's own assets account as the depositor's assets account to process_deposit or process_deposit_exact could mint shares and raise the vault's recorded assets while no asset enters the vault. Neither handler may succeed when user_assets_account is the same account as the vault assets account.

- BAD `rule_deposit_rejects_vault_assets_account_as_source_process_deposit` (finding F09)
- GOOD `rule_deposit_rejects_vault_assets_account_as_source_process_deposit_exact`

### 7. Rewards and slashing

A reward goes to the holders who earned it, and a slash removes exactly the amount.

| property | sort | component | status | rules (GOOD / BAD) | findings | job |
|---|---|---|---|---|---|---|
| `reward_not_capturable_by_just_in_time_deposit` | attack_vector | vault_maintenance | **violated** | 2 / 2 | F02 | [job](https://prover.certora.com/output/60724/b978442bd04946f0ae90e7d27ea2327a?anonymousKey=79e74456fb5ec387d5019ac8d93f40f248a1963e) |
| `slash_removes_exactly_the_amount` | safety_property | vault_maintenance | **verified** | 6 / 0 | - | [job](https://prover.certora.com/output/60724/b978442bd04946f0ae90e7d27ea2327a?anonymousKey=79e74456fb5ec387d5019ac8d93f40f248a1963e) |

**`reward_not_capturable_by_just_in_time_deposit`** (process_deposit, process_update_reward, process_redeem_shares). Spans a sequence. Rewards sit in the vault assets account until process_update_reward books them, and process_deposit prices shares against the recorded assets. An actor could deposit just before the reward is booked, call process_update_reward, and redeem, taking part of a reward that accrued to the earlier holders. Starting from a solvent vault with outstanding shares, a successful process_deposit, then process_update_reward, then process_redeem_shares of the shares just minted must pay out no more assets than the deposit took.

- BAD `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` (finding F02)
- GOOD `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit`
- GOOD `rule_jit_reward_booked_after_deposit_was_held_before_it`
- BAD `rule_jit_deposit_cannot_capture_reward_accounting` (finding F02)

*Not established:* No rule runs process_deposit, process_update_reward and process_redeem_shares in ONE execution: the rule that did (pinned to recorded shares 8, recorded assets 10, deposit 4; the 8-account exact-length array plus a boxed array of clones for the redemption) timed out at the 60-minute job limit (round-2 job 2, https://prover.certora.com/output/60724/f7ef3c7363a94209885127e7c607bd1c?anonymousKey=33fae8e73f4db7b39a3b62ea2fcf1a8209dd8e34 : solving, 41 splits attempted, 12 % proved, path count approx. 2^33), after two timeouts in round 1 on the 16-account array under a 25-minute limit; it was removed, its general form was never submitted, and it was not attempted again in round 3 (the round-2 judge asked for no further attempt). The sequence is established at handler level in two pieces that meet at one recorded state (shares 11, assets 84), for ONE instance (shares 8, assets 10, 80 tokens in the vault assets account, deposit 4): a reachability rule of deposit + booking (rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit, reached in the round-3 full job https://prover.certora.com/output/60724/b978442bd04946f0ae90e7d27ea2327a?anonymousKey=79e74456fb5ec387d5019ac8d93f40f248a1963e ), and a VIOLATED rule of the redemption (same job). The two pieces share the recorded state, not an execution: that the redemption succeeds on the very accounts and balances the first two steps leave (same accounts, already validated by the deposit; the vault assets account holds 84, the depositor's shares account holds the 3 minted) is read from the code, not proved by a rule. The reachability witness goes through DepositContext's two PDA checks under the stand-in of invariants/pda.rs (a success for some derived addresses, not shown for the canonical ones) and through the transfer and mint stand-ins of invariants/cpi.rs (no owner or authority check). Over every solvent vault with outstanding shares and every deposit, the property is stated only by the rule on the accounting functions (crate::operations::vault_deposit_assets, vault_update_reward, vault_redeem_shares), whose reward is a free argument: on its own that rule cannot tell a reward that was in the vault assets account before the deposit from one that arrives after it (ordinary yield); what ties its argument to the pre-deposit token balance is the handler-level rule rule_jit_reward_booked_after_deposit_was_held_before_it (VERIFIED in the round-3 full job). That rule asserts nothing when the depositor's assets account (account 4) has the key of the vault assets account (account 1): the deposit then moves no token in the model, so the booked balance is the pre-deposit balance without the deposit. That case is left out by the author's judgement, not by the property's text: process_deposit lacks the comparison of the two accounts (deposits component: rule_deposit_rejects_vault_assets_account_as_source_process_deposit, VIOLATED, genuine issue), and the harm of the case needs the Token program to accept a transfer out of the vault's own account on the depositor's authority. The instance of the finding has distinct accounts (the reachability rule requires it of its witness). The handlers' account validation and signer checks are exercised only inside the three handler-level rules, each for its own handlers.

**`slash_removes_exactly_the_amount`** (process_slash). A successful process_slash with argument `amount` decreases the vault's recorded assets by exactly `amount`, leaves the recorded shares unchanged, and (when the destination is not the vault assets account) increases the destination token account by exactly `amount`. If this fails, a slash removes more or less than the slash admin asked for, or changes the holders' share count.

- GOOD `rule_slash_assets_decrease_by_amount`
- GOOD `rule_slash_shares_unchanged`
- GOOD `rule_slash_destination_receives_amount`
- GOOD `rule_slash_can_book_and_pay_a_nonzero_amount`
- GOOD `rule_slash_accounting_assets_decrease_by_amount`
- GOOD `rule_slash_accounting_transfers_exactly_amount`

*Note:* In these rules 'the vault assets account' is the account passed in that position, which `process_slash` ties to the vault only by the PDA check; that it is the recorded account is gap G2. The strict rules verify on the final shared code. In rounds 1 and 2 they failed because of a false success in the prover's model of the PDA check, which the last change to the stand-in removed.

### 8. The vault stays usable

Deposits and redemptions that should succeed can succeed. Each of these is shown by reachability probes: a reached probe shows one successful execution, not that every such call succeeds.

| property | sort | component | status | rules (GOOD / BAD) | findings | job |
|---|---|---|---|---|---|---|
| `deposit_can_succeed` | safety_property | deposits | **violated** | 14 / 4 | F05 | [job](https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2) |
| `fee_deposit_can_succeed` | safety_property | fee_deposits | **partial** | 3 / 0 | - | [job](https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966) |
| `redeem_can_exit` | safety_property | redemption | **partial** | 6 / 0 | - | [job](https://prover.certora.com/output/60724/05e5d164c46f46e884d5121bacb4e717?anonymousKey=5d0490cbfa1d4de4631a82dff931015dbbe3eeef) |

**`deposit_can_succeed`** (process_deposit, process_deposit_exact). Something must be possible: a depositor holding enough assets can deposit into a solvent vault. process_deposit and process_deposit_exact can each succeed with a positive amount (a) on a vault with outstanding shares and recorded assets, (b) on an empty vault with zero shares and zero recorded assets, and (c) on a vault with zero shares and positive recorded assets. If no deposit can succeed in a state the vault can be in, the vault is closed to deposits for good and any assets recorded in it are stranded.

- GOOD `rule_probe_deposit_can_succeed_with_shares_process_deposit`
- GOOD `rule_probe_deposit_can_succeed_empty_vault_process_deposit`
- BAD `rule_probe_deposit_can_succeed_zero_shares_with_assets_process_deposit` (finding F05)
- GOOD `rule_probe_deposit_can_succeed_with_shares_process_deposit_exact`
- GOOD `rule_probe_deposit_can_succeed_empty_vault_process_deposit_exact`
- BAD `rule_probe_deposit_can_succeed_zero_shares_with_assets_process_deposit_exact` (finding F05)
- GOOD `rule_control_deposit_can_succeed_with_shares`
- GOOD `rule_control_deposit_can_succeed_empty_vault`
- GOOD `rule_control_deposit_can_succeed_zero_shares_with_assets`
- GOOD `rule_probe_accounting_can_succeed_with_shares_vault_deposit_assets`
- GOOD `rule_probe_accounting_can_succeed_empty_vault_vault_deposit_assets`
- BAD `rule_probe_accounting_can_succeed_zero_shares_with_assets_vault_deposit_assets` (finding F05)
- GOOD `rule_probe_accounting_can_succeed_with_shares_vault_deposit_assets_exact`
- GOOD `rule_probe_accounting_can_succeed_empty_vault_vault_deposit_assets_exact`
- BAD `rule_probe_accounting_can_succeed_zero_shares_with_assets_vault_deposit_assets_exact` (finding F05)
- GOOD `rule_control_accounting_can_succeed_with_shares`
- GOOD `rule_control_accounting_can_succeed_empty_vault`
- GOOD `rule_control_accounting_can_succeed_zero_shares_with_assets`

*Not established:* Success is shown for some inputs, not for all: case (a) is pinned to 2 shares, 3 recorded assets and amount 3; case (b) is some positive amount on the empty vault. The handler-level witnesses cross the PDA stand-ins of invariants/pda.rs (each derivation returns an arbitrary well-formed result, so a witness is a success for some derived address, not for the real one) and the token CPI stand-ins (no owner, authority or mint check), both of which admit successes the deployed program need not have; the accounting-level witnesses have neither on their path but leave out account validation and the token movement. Case (c) cannot succeed at either level: see expected_failures.

**`fee_deposit_can_succeed`** (process_deposit_with_fee, process_deposit_with_fee_exact). Something must be possible: process_deposit_with_fee and process_deposit_with_fee_exact can each succeed with a positive amount on a solvent vault with outstanding shares and a fee rate strictly between 0 and 10000 bps, minting at least one share. If not, the fee-charging deposit path is dead.

- GOOD `rule_fee_deposit_can_succeed_with_fee`
- GOOD `rule_fee_deposit_can_succeed_with_fee_exact`
- GOOD `rule_fee_deposit_can_succeed_control`

*Not established:* Existence only: each probe shows one success, for the pinned pre-state (1_000_000 shares, 2_000_000 assets, fee_bps 100, amount 10_000), of the program's own validation and arithmetic in the verified build. The witness path goes through the token CPI stand-ins, which perform none of the Token program's checks, so that the Token program would accept the three CPIs is outside it; nothing is shown for other inputs.

**`redeem_can_exit`** (process_redeem_shares). Something must be possible: in a solvent vault whose assets account holds at least the recorded assets and whose recorded shares equal the mint supply, a holder whose shares account holds `amount` shares can redeem them with process_redeem_shares, both for a partial amount and for all outstanding shares (the last holder's full exit). If not, holders' assets are locked in the vault.

- GOOD `rule_redeem_can_exit_partial`
- GOOD `rule_redeem_can_exit_partial_control`
- GOOD `rule_redeem_can_exit_full`
- GOOD `rule_redeem_can_exit_full_control`
- GOOD `rule_redeem_exit_accounting_never_errs`
- GOOD `rule_redeem_exit_accounting_can_err_above_shares`

*Not established:* The two probes show that ONE call succeeds in each case (a partial amount 0 < amount < shares_before, and amount == shares_before > 0), not that every such call succeeds. Each witness necessarily goes through the token CPI stand-ins (burn, transfer), which perform none of the Token program's checks (authority, owner, mint), so the Token program accepting the witness is not shown; in the shipped source those CPI functions are empty stubs. The assertion rule beside the probes (rule_redeem_exit_accounting_never_errs) is on crate::operations::vault_redeem_shares, not on the handler: no rule shows that the handler accepts every such call (its remaining refusals are the caller-side guards, which panic in the verified build and are pruned, and the token program id check). That rule's range is the probes' own, 0 < amount <= shares_before on a solvent vault; it rests on no other assumption about the state.

*Note:* This must not be read as 'every holder can always exit': two probes each show one successful redemption (a partial one and the last holder's full exit), through the token model, and a VERIFIED assertion that the accounting function never errs for a positive amount up to the outstanding shares.

## Skipped properties

None. Every one of the 33 properties has rules. Three handler-level rules were tried and removed after timing out, and their properties are marked partial with the reason: the two-handler sequence for `deposit_then_redeem_gives_no_profit` (60-minute limit, one attempt on the fast harness after two on the slow one), the three-handler sequence for `reward_not_capturable_by_just_in_time_deposit` (three attempts), and the handler-level rounding-loss rules for the two exact deposits (one timeout). `process_collect_fee` and vault creation could not be given properties at handler level because neither is in the build.

## Coverage and confidence

### What every verdict rests on

- **The verified build is not the shipped build in four places, all gated on the `certora` cargo feature.** (1) The five token CPIs are replaced by stand-ins built on the cvlr-solana 0.4.7 token models; in the shipped source they are empty stubs. (2) The two PDA derivations return an arbitrary address. (3) The program's own `require!` macros panic instead of returning `Err` (already so in the tutorial). (4) `mul_div_floor` / `mul_div_ceil` are computed with `NativeInt::muldiv` (already so in the tutorial); they agree with the native code except on a zero divisor, where the native code returns `Err` and the verified build returns 0. With a solvent vault that only arises at `shares == 0 < assets`, where the verified build admits a few extra no-change successes.
- **Token model.** It moves amounts between token accounts and changes the mint supply, and assumes the source balance covers the amount. It makes none of the Token program's other checks: owner, authority, delegate, mint match, frozen state. So every statement about a token balance is a statement about what the handler asks the Token program to do. A property that depends on the Token program refusing something is not established (gap G1).
- **Aliased account positions are not covered.** The rules' accounts occupy separate memory even when their keys are equal, and the transfer model treats equal keys as a no-op. Handler-level verdicts therefore cover pairwise distinct token accounts, plus the equal-key self-transfer cases shown explicitly (F09, F10, F12). Two configurations the chain admits were not modelled: the fee account being the vault's assets account (a choice of the vault's creator; by the code, `recorded_assets_track_token_movement` would be false there), and any case that needs a write through one position to be read through another.
- **PDA derivation.** No rule can establish that only the canonical PDA is accepted, and a reachability witness through `process_deposit`, `process_deposit_exact` or `process_slash` is a success for some derived address. A failed derivation, which in the program returns an error, is not an execution of the verified build.
- **`vault_solvent` has no base case.** No instruction creates a vault, so the invariant is conditional on the vault being created solvent. Rules that assume it name its seven step rules.
- **Pre-states with assets above shares** are reached through `process_update_reward` reading the token balance. The shipped `spl_token_account_amount` stub returns 0, so in the shipped source the recorded assets never rise that way.

### Assumptions in rules that are not the proved invariant

- `deposits`: the three distinct-source companion rules assume the depositor's account is not the vault's assets account; each stands beside its strict rule, which is in the module and VIOLATED (gap G1).
- `fee_deposits`: the rules that carry `fee_deposit_total_cost_bounded` ('exactly amount') and `fee_not_below_configured_rate` at the handler assume the fee account is not the depositor's account, a declared case split whose other half is an explicit rule (F12). The two conservation rules assume the three accounts pairwise distinct, as the property's text states. Nine failing handler rules additionally assume the fee account is not the vault's assets account; no VERIFIED rule carries that assumption.
- `protocol`: three `_distinct_accounts` companions assume the two transfer keys differ, each beside its strict VIOLATED rule (F09, F10). Fifteen failing handler rules assume `vault_solvent` so that their counterexamples start solvent; no VERIFIED strict rule needs it. Three failing self-transfer rules assume that two positions carrying one key show one balance.
- `redemption` and `vault_maintenance`: only preconditions the property's own text states (a solvent vault, outstanding shares, the exit pre-state).

### Prover configuration and model notes

- Sanity (vacuity) failures: none in any job of record. `rule_sanity` is `basic` in every job.
- Summaries: no unit wrote a points-to summary. The setup's default environment summaries for the Rust runtime and the Solana platform apply (`programs/vault/src/certora/envs/cvlr_summaries*.txt`); no function of the program is summarized.
- `optimistic_loop`: not used. `loop_iter` 2 everywhere.
- Functions the prover treated as external in every job: `alloc::rc::Rc::drop_slow` (two instances), `drop_in_place<Signer>`, `drop_in_place<AccountInfo>`. They are destructors of the handlers' `AccountInfo` clones and touch only reference counts; no rule reads them.
- Running time is unstable from run to run. Under the default 25-minute job limit an identical 7-rule job verified once and timed out on 4 rules the next time. The jobs of record ran with a 60-minute limit (90 for two re-runs), which changes how long a job may run and not what a verdict means; the longest took 50 minutes.
- History of one model defect, kept because earlier rounds' verdicts were produced with it: in rounds 1 and 2 a failed PDA derivation's error could read back as `Ok(())` in the prover's model, so `process_slash`, `process_deposit` and `process_deposit_exact` could appear to succeed from their account validation having done nothing. It made two strict slash rules fail and could have satisfied vacuity checks and reachability probes through those handlers. The stand-in was changed twice (see *Changes made to the crate*); after the second change the strict slash rules verify, and every unit was re-run in full on that final code with unchanged verdicts.
- An exhaustive small-value enumeration by the redemption judge of the three accounting functions found no counterexample to any VERIFIED arithmetic claim (an independent check, not a prover result).

### Not covered

- `process_collect_fee` (`programs/vault/src/processor/collect_fee.rs`): not declared in `processor/mod.rs`, has no imports, is not compiled. Only its accounting function `vault_collect_fee` is checked.
- Vault creation: the instruction enum names `CreateVault`, and nothing implements or dispatches it. There is no entrypoint; the handlers were driven directly.
- Sequences of two and three handlers in one execution (see *Skipped properties*).
- Property classes that produced no property for any component, with the reason recorded in `certora/analysis/phase4_classes.md`: lifecycle (the vault has no pause, close or mode); closing and resizing accounts (no handler does either); unchecked arithmetic (every operation is checked and `overflow-checks` is on); undeclared accounts (no handler reads `remaining_accounts`); where a PDA comes from (the derivation is a hash the prover does not interpret); what a callee can do with the accounts it is given (the only callee is the SPL Token program).

## Changes made to the crate

### Edits made by `certora-cvlr setup`

- `programs/vault/Cargo.toml`: six empty cargo features, `certora_unit_<module>`, one per rule module.
- `programs/vault/src/certora/mod.rs` and `programs/vault/src/certora/specs/mod.rs`: rewritten to declare `specs::invariants` and one feature-gated module per unit. **The tutorial's own spec modules are no longer declared and no longer compiled on this branch** (`base.rs`, `base_processor.rs`, `utils_math.rs`, `access_control/`, `fees/`, `inflation_attack/`, `integrity/`, `no_dilution/`, `solvency/`, `vault_consistency/`, and `certora/mocks`, `nondet.rs`, `log.rs`, `constants.rs`). The files are still on disk, unchanged. The tutorial's confs under `certora/confs` name rules of those modules and will not run as they are.
- `programs/vault/src/certora/envs/cvlr_inlining.txt` and `cvlr_summaries.txt` regenerated, plus one `cvlr_summaries_<module>.txt` per unit.
- New files: `programs/vault/src/certora/specs/{invariants.rs, invariant_rules.rs, deposits.rs, fee_deposits.rs, redemption.rs, vault_maintenance.rs, protocol.rs}` and `specs/invariants/{cpi.rs, pda.rs, support.rs}`.

### Dependency move (approved before it was made)

- Workspace `Cargo.toml`: `cvlr` 0.4.1 to 0.6.4 and `cvlr-solana` 0.4.4 to 0.4.7; `Cargo.lock` re-resolved for those crates only (`certora/logs/Cargo.lock.before-move` is the lock before). Both are optional dependencies linked only under the `certora` feature, so the deployed program is unchanged. Every verdict is about the build with these versions. `solana-program` stays at 1.18.26.

### Edits to the program's source (all compiled only under the `certora` feature)

- `programs/vault/src/lib.rs`: `pub mod certora;` is now behind `#[cfg(feature = "certora")]`. Reason: setup's `mod.rs` no longer gates each submodule itself.
- `programs/vault/src/processor/spl_token_utils.rs`: the five `cvlr::mock_fn` attributes point at `crate::certora::specs::invariants::cpi::*` instead of `crate::certora::mocks::processor::*`. The stand-ins are the tutorial's, moved, minus their pubkey log lines, plus a check that the source balance covers the amount.
- `programs/vault/src/state.rs`: `create_vault_assets_account_address` and `create_vault_shares_mint_address` carry a `cvlr::mock_fn` attribute pointing at `invariants/pda.rs`. Reason and cost are in `certora/analysis/source_edits.json`: the prover's model of the derivation's error path let a handler read as succeeding without doing anything.
- The normal build (`cargo check`, `cargo test`) is unaffected; it was re-checked after the edits.

## Prover budget

- Budget set in Phase 0: 500 prover jobs and 5000 prover minutes, job group `fc0cffd1-3db1-452e-ae62-0146ed5887f3`.
- Used: 62 jobs and 1147 prover minutes (22% of the minutes). Left: 438 jobs, 3853 minutes.
- Per unit (jobs / minutes): fee_deposits 13 / 305, protocol 11 / 220, vault_maintenance 12 / 199, redemption 10 / 161, deposits 10 / 132, invariant_rules 6 / 130.
- No unit overran its per-round allowance (8 jobs per round; 300 minutes in round 1, 480 in round 2, 240 in round 3). The log with the decisions taken at each point is `certora/logs/budget.md`.
- No hosted Certora service (PropGen, Timeout Resolver) was used; neither applies to a Solana target. There are no service charges or holds.

## How to re-run

With `uv`, the Rust and Solana tools of Phase 0 and `CERTORAKEY` set, from the repository root:

```bash
uvx --python 3.12 --from 'ai-composer[certora-cli] @ git+https://github.com/Certora/AutoProver@a198b6277a7d1175b645af60221d38f15c7b2242' certora-cvlr prove . --component invariant_rules
```

and the same with `--component deposits`, `fee_deposits`, `redemption`, `vault_maintenance` and `protocol`. No unit needs a flag beyond the defaults (`loop_iter` 2, no `optimistic_loop`, no `--precise-bitwise`, no `--heap-size`). Set `AUTOPROVER_GLOBAL_PROVER_TIMEOUT=3600` (seconds) in the environment: `invariant_rules`, `fee_deposits` and `protocol` do not reliably finish inside the default 25 minutes. `certora-cvlr wait <link> --for <seconds>` prints a job's verdicts and `certora-cvlr cex <link> --rule <rule>` a counterexample.

## Jobs of record

| unit | rules | review | last full job (on the final shared code) |
|---|---|---|---|
| invariant_rules | 7 | ACCEPT in round 1; re-run unchanged after each change to shared code | https://prover.certora.com/output/60724/5347e7b11e7f4b5a9689d2b68e13b614?anonymousKey=3a00539623345cb8cfcf5c1dbc9519b8bb5ae874 |
| deposits | 44 | REJECT round 1, ACCEPT round 2 | https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2 |
| fee_deposits | 47 | REJECT round 1, ACCEPT round 2 | https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966 |
| redemption | 22 | REJECT round 1, ACCEPT round 2 | https://prover.certora.com/output/60724/05e5d164c46f46e884d5121bacb4e717?anonymousKey=5d0490cbfa1d4de4631a82dff931015dbbe3eeef |
| vault_maintenance | 15 | REJECT rounds 1 and 2, ACCEPT round 3 | https://prover.certora.com/output/60724/b978442bd04946f0ae90e7d27ea2327a?anonymousKey=79e74456fb5ec387d5019ac8d93f40f248a1963e |
| protocol | 67 | REJECT round 1, ACCEPT round 2 | https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9 |
