# Formal verification of `programs/vault`

The Certora Solana Prover checked 201 rules for 65 properties. **One critical bug still lets anyone take other holders' funds** (F1). A second one, F2, is fixed and the fix is proved. Redemption, the share-count invariant and the bookkeeping of all deposits but the fee-exact one are proved.

| | Count |
|---|---|
| Properties verified | 32 (4 in full, 28 with a stated gap) |
| Properties with a finding | 26 |
| Properties skipped | 7 |
| Rules verified | 150 |
| Rules violated: real issues | 46 |
| Rules violated: prover limitation | 5 |
| Timeouts, vacuous rules, errors | 0 |

## Fixed: F2 (critical), exact deposits transferred the wrong amount

`process_deposit_exact` transferred `effect.shares_to_user` tokens instead of `effect.assets_to_vault`. Above a price of one, a depositor paid one token per share, redeemed at the real price and could drain the vault. The handler now transfers `effect.assets_to_vault`.

Every module was proved again on the fixed code. These four rules went from VIOLATED to VERIFIED, and no other verdict changed:

- `deposit_exact_credits_tokens_received`: recorded assets grow by exactly the tokens received
- `deposit_exact_then_redeem_never_profits`: depositing and redeeming at once never returns more than was paid
- `deposit_exact_books_what_it_moves`: shares and assets recorded match the shares and tokens that move
- `deposit_exact_stays_backed`: the vault keeps holding at least what it records

The charge still rounds down by less than one base unit, which is F6. The judges' second-round reviews in `certora/properties/` describe the code before this fix.


A violated rule marks something the program does not guarantee. The rules were kept as they are.

## Findings anyone can trigger

### F1 (critical): Fee-exact deposits are never recorded, so other holders' funds can be taken

`vault_deposit_assets_with_fee_exact` returns the amounts to move but never calls `mint_shares` or `add_token`. The handler takes the tokens and mints the shares, and the vault's counts stay as they were. The permissionless `process_update_reward` then books the depositor's own tokens as a reward spread over too few shares, and redemption pays at that price.

**Example.** In a vault with no fee, 100 shares and 100 assets, all a victim's, an attacker deposits 50 with `process_deposit_with_fee_exact` (50 shares), calls `process_update_reward` (100 shares, 150 assets) and redeems 50 shares for 75. Profit 25; the vault keeps 75 tokens and records 50 shares, so the victim's 100 shares can no longer all be redeemed. This was run on the program's own operations in a host test, not kept in the repository; the prover's own counterexample takes 1 token from a holder of 1 share. Without any attack, a depositor into an empty vault gets shares that cannot be redeemed at all.

**Fix.** Call `vault.mint_shares(shares_to_user)?` and `vault.add_token(assets_to_vault)?`, as `vault_deposit_assets_exact` does.

Where: `programs/vault/src/operations/vault_exact_deposit_operations.rs (vault_deposit_assets_with_fee_exact)`  
Rules: `fee_deposit_exact_records_shares_minted`, `fee_deposit_exact_credits_tokens_received`, `fee_deposit_exact_agrees_without_fee`, `fee_deposit_exact_books_what_it_moves`, `fee_deposit_exact_keeps_supply_equal_to_shares`, `fee_deposit_exact_gains_nothing_from_empty_update`

### F3 (medium): A donation before a plain or fee deposit takes part of the victim's payment

Tokens sent to the vault's account count as a reward after the permissionless `process_update_reward`. In a vault with few shares this raises the price of one share so far that a deposit loses up to a whole share's price to rounding, and the holder of the existing shares gains it. The README says exact deposits exist to prevent this; the rules confirm that they do.

**Example.** An attacker holds all 11 shares of a vault with 11 assets, donates 124,402,979 and calls `process_update_reward`. `process_deposit(16,777,206)` mints one share worth 11,765,016: the victim loses 5,012,190 (30%), and the attacker gains it. (From the run before the F2 fix; this code has not changed. The final job's example loses 2.2%.)

**Fix.** Let the user state a minimum number of shares, seed vaults with dead or virtual shares, or offer only exact deposits, once F1 is fixed.

Where: `programs/vault/src/operations/vault_operations.rs, vault_fee_operations.rs`  
Rules: `deposit_keeps_value_after_donation`, `fee_deposit_keeps_value_after_donation`, `deposit_loses_under_one_percent_to_donation`, `fee_deposit_loses_under_one_percent_to_donation`

### F4 (medium): A deposit just before a reward update takes rewards that others earned

Deposits price shares on recorded assets and ignore tokens already waiting in the vault's account. Anyone can deposit, call `process_update_reward` and redeem at once, and leave with a share of a reward that arrived before they did.

**Example.** Vault with 6 shares, 9 assets and a reward waiting: with 32 tokens held, `process_deposit(12)` mints 8 of what are then 14 shares, and the depositor leaves with 25: a profit of 13. Holds for all four deposit variants.

**Fix.** Recognise the reward before pricing a deposit, or release rewards over time.

Where: `programs/vault/src/processor/update_reward.rs, deposit handlers`  
Rules: `deposit_never_captures_earlier_rewards`, `deposit_exact_never_captures_earlier_rewards`, `fee_deposit_never_captures_earlier_rewards`, `fee_deposit_exact_never_captures_earlier_rewards`

### F5 (medium): [Availability] A one-token donation to an empty vault blocks all deposits

With no shares and any recorded assets, every deposit converts to zero shares and fails. The prover finds no amount for which any of the four deposits succeeds; the same deposits into an empty vault do succeed.

**Example.** Before the first deposit, or after the last redemption, anyone sends one token to the vault's account and calls `process_update_reward`. Only a slash of the whole amount by the slash admin reopens the vault. No user funds are lost.

**Fix.** Refuse a reward update while there are no shares, or price the first deposit without looking at assets.

Where: `programs/vault/src/state.rs (convert_assets_to_shares)`  
Rules: `deposit_possible_without_shares`, `deposit_exact_possible_without_shares`, `fee_deposit_possible_without_shares`, `fee_deposit_exact_possible_without_shares`

### F6 (low): Exact deposits round the charge in the depositor's favour

Both exact operations charge `convert_shares_to_assets` (rounded down) for the shares they give. Each deposit can take just under one base unit from the other holders. The rounded-up version, `convert_shares_to_assets_ceil`, exists and is unused.

**Example.** Vault with 8 shares and 12 assets: an exact deposit of 5 books 4 assets for 3 shares worth 4.5.

**Fix.** Use `convert_shares_to_assets_ceil` for the charge.

Where: `programs/vault/src/operations/vault_exact_deposit_operations.rs`  
Rules: `deposit_exact_charges_full_share_value`, `fee_deposit_exact_charges_full_share_value`, `deposit_exact_never_lowers_share_price`, `deposit_exact_never_dilutes_holders`, `fee_deposit_exact_never_dilutes_holders`

### F7 (low): Fees round down and the two variants charge on different amounts

The fee rounds down, so splitting a deposit lowers or removes it, by less than one base unit per deposit for the same assets taken. The plain variant charges the rate on the whole payment and the exact one on the net amount, so for the same shares the exact variant is cheaper by about rate x rate of the payment.

**Example.** At 10.55%, both variants put 9 assets in for 8 shares; the fee is 1 against 0. At 77.5%, a deposit of 15 pays a fee of 11; 5 and then 10 pay 10.

**Fix.** Round the fee up, and compute it on the same base in both variants.

Where: `programs/vault/src/operations/vault_fee_operations.rs, vault_exact_deposit_operations.rs`  
Rules: `fee_variants_charge_same_fee`, `fee_deposit_split_never_lowers_fee`, `fee_deposit_exact_split_never_lowers_fee`

### F8 (low): Users cannot bound the price they get

No instruction takes a minimum number of shares or assets. A donation and reward update before a deposit, or a slash before a redemption, changes the outcome and the user's transaction still goes through.

**Example.** A deposit of 12 is quoted 11 shares at 14 shares and 15 assets; after a donation and an update it gets 6. The slash case needs the slash admin, acting as designed.

**Fix.** Add a minimum-out parameter to each deposit and to redemption.

Where: `all deposit handlers, programs/vault/src/processor/redeem_shares.rs`  
Rules: `deposit_honours_earlier_quote`, `deposit_exact_honours_earlier_quote`, `redeem_honours_earlier_quote`

### F9 (informational): Deposits without a fee work on a vault that charges one (design question)

The check that the fee is zero is commented out in `vault_deposit_assets`, and the exact variant has none. If the fee is meant to be mandatory, anyone can avoid it.

**Example.** On a vault with a fee rate, call `process_deposit` instead of `process_deposit_with_fee`.

**Fix.** Restore the check, or document that the fee is optional.

Where: `programs/vault/src/operations/vault_operations.rs:15`  
Rules: `deposit_refused_when_fee_configured`, `deposit_exact_refused_when_fee_configured`

### F10 (informational): Reward updates are not limited to once per epoch (design question)

The code's own comment says the update should be limited to once per epoch. It reads no clock, so any number of updates succeed.

**Example.** Update, transfer one token, update again: recorded assets go from 4925 to 4926.

**Fix.** Record the epoch of the last update, if the limit is wanted.

Where: `programs/vault/src/processor/update_reward.rs`  
Rules: `update_reward_credits_once_per_epoch`

## Findings that need a trusted party

No statement of trusted parties was given, so the flow's default applies: the slash admin, the admin, the fee account's owner and whoever creates a vault are trusted.

### F11 (informational): Slashing does not check its accounts or amount

A slash accepts the vault's own token account as destination (the record drops, nothing moves, and the next reward update undoes it), any assets mint, an amount of zero, and a vault asset account that is the PDA but not the recorded one. If the slash admin were not trusted, this would be low.

**Needs:** slash admin: passes a wrong account or a zero amount; for the recorded account, whoever creates the vault: records an account that is not its PDA.

**Example.** See the counterexamples of the four rules.

**Fix.** Make the checks the deposit and redemption loaders make, refuse the vault's account as destination, and refuse zero.

Where: `programs/vault/src/loaders/vault_loaders.rs (SlashContext), programs/vault/src/processor/slash.rs`  
Rules: `slash_refuses_vault_as_destination`, `slash_checks_assets_mint`, `slash_rejects_zero`, `slash_uses_recorded_vault_account`

### F12 (informational): A vault can be configured with unsafe token accounts

No instruction creates a vault, so nothing checks its configuration, and the handlers do not either. If the fee account is the vault's asset account, fees are later booked as rewards. A reward update reads the balance without checking that SPL Token owns the account. A deposit from the fee account pays its fee to itself. If the vault's creator were not trusted, this would be medium.

**Needs:** whoever creates the vault: records its own asset account as fee account, or an asset account SPL Token does not own; for the last rule pair, the owner of the fee account: deposits from it.

**Example.** See the counterexamples of the five rules.

**Fix.** Validate these accounts when a vault is created, and check the token account's owner program in a reward update.

Where: `programs/vault/src/loaders/vault_with_fee_loaders.rs, processor/update_reward.rs`  
Rules: `fee_deposit_requires_separate_fee_account`, `fee_deposit_exact_requires_separate_fee_account`, `update_reward_requires_spl_token_account`, `fee_deposit_refuses_fee_account_as_user`, `fee_deposit_exact_refuses_fee_account_as_user`

### F15 (informational): A vault that holds less than it records can never recognise a reward

The update subtracts recorded assets from the balance and fails when the balance is smaller. Before F2 was fixed, any depositor could cause this. Now every handler keeps a backed vault backed, so it takes a vault created that way, or one the old `process_deposit_exact` left short. Such a vault needs tokens sent to it to make up the difference.

**Needs:** whoever creates the vault: records more assets than it holds.

**Example.** See the counterexample: with the balance below the recorded assets, no call succeeds.

**Fix.** None needed for new vaults. Top up any vault that used the old exact deposit.

Where: `programs/vault/src/operations/vault_operations.rs (vault_update_reward)`  
Rules: `update_reward_possible_when_underfunded`

## Findings that only affect the caller

### F13 (informational): The vault account's owner is never checked

The loader has comments for the owner and discriminant checks but no code. The runtime refuses changes to accounts the program does not own, which covers every call that writes the vault. Three handlers can succeed without writing: `process_deposit_with_fee_exact`, a redemption of zero and a reward update with no reward. They accept a forged vault. The program signs only for addresses derived from the forged account, so no real vault is affected.

**Example.** A caller passes an account it controls, laid out as a vault. Once F1 is fixed the first handler writes too.

**Fix.** Check `info.owner == &crate::ID` in `VaultInfo::try_from`.

Where: `programs/vault/src/loaders/vault_loaders.rs (VaultInfo)`  
Rules: `fee_deposit_exact_requires_program_owned_vault`, `redeem_requires_program_owned_vault`, `update_reward_requires_program_owned_vault`

### F14 (informational): A fee-exact deposit of zero succeeds

The other deposits refuse an amount that gives no share. This one succeeds, takes nothing and mints nothing. The fix of F1 closes it.

**Example.** `process_deposit_with_fee_exact(0)`.

**Fix.** As F1.

Where: `programs/vault/src/operations/vault_exact_deposit_operations.rs`  
Rules: `fee_deposit_exact_rejects_zero`

## Seen while reading, not proved

- The crate has no entrypoint or dispatcher, so as it stands the program cannot be called on chain.
- No instruction creates a vault.
- `processor/collect_fee.rs` is not declared in `processor/mod.rs`. Fees go to the fee token account and no compiled instruction collects them; `Vault::fee_amount` is always zero.
- Both fee deposits transfer the fee even when it is zero, so a frozen or closed fee account blocks every fee deposit.
- `process_deposit` lacks the self-transfer check its siblings have (it is commented out). SPL Token's ownership check still blocks the call.
- `gross_assets` uses `unwrap()` on a checked addition, and is unused.

## Violated because of what the prover does not model

These are not bugs.

- `deposit_requires_program_owned_vault`: The loader never compares the vault account's owner with the program id. This handler always writes a changed count to the account, and the runtime fails a transaction that changes data of an account the program does not own. The prover does not model that check, so the counterexample cannot happen on chain. The missing check is worth adding all the same.
- `deposit_exact_requires_program_owned_vault`: The loader never compares the vault account's owner with the program id. This handler always writes a changed count to the account, and the runtime fails a transaction that changes data of an account the program does not own. The prover does not model that check, so the counterexample cannot happen on chain. The missing check is worth adding all the same.
- `fee_deposit_requires_program_owned_vault`: The loader never compares the vault account's owner with the program id. This handler always writes a changed count to the account, and the runtime fails a transaction that changes data of an account the program does not own. The prover does not model that check, so the counterexample cannot happen on chain. The missing check is worth adding all the same.
- `slash_requires_program_owned_vault`: The loader never compares the vault account's owner with the program id. A slash of a positive amount changes the data, which the runtime rejects for an account the program does not own. A slash of zero still issues a transfer from the PDA of the forged account's key, and no token account can exist there: only the program could sign its creation. SPL Token rejects it. The prover models neither. The missing check is worth adding all the same.
- `deposit_refuses_vault_as_user`: The self-transfer check is commented out in process_deposit. On chain SPL Token requires the vault account's owner or delegate to sign, and that owner is a PDA that signs only outgoing transfers, so the call fails. The stand-in models no token account ownership. The program relies on that alone, where the other four handlers check.

## Skipped properties

- `fee_account_state_cannot_block_fee_deposits`: Whether a closed, frozen or re-created fee account blocks the deposit is decided inside SPL Token, which the stand-ins do not model (no frozen state, no mint, no closed account). By reading: both handlers transfer the fee unconditionally, even when it is 0, so a fee account SPL Token refuses blocks every fee deposit. The fee account is configured by a trusted party.
- `accrued_fees_collectible`: No compiled instruction collects a fee: processor/collect_fee.rs is not declared in processor/mod.rs, so there is no handler to drive. Listed as an observation in the report. The operation is checked under collect_fee_pays_exact_fee_amount_and_resets.
- `redeem_vault_info_writable`: The program does not check that the vault is writable, and the runtime is what enforces it: a transaction that changes a read-only account fails as a whole. The prover does not model that check, so a rule would only show a violation the runtime excludes.
- `every_instruction_reachable_via_entrypoint`: The crate has no entrypoint and no dispatcher, so there is nothing to drive. Listed as an observation in the report.
- `prefunded_pda_cannot_block_vault_creation`: No instruction creates a vault.
- `vault_token_accounts_pinned`: Mint, owner, delegate and close authority of the vault's token accounts are set when a vault is created, which no instruction does, and changed only through SPL Token under the PDA's signature. The program signs only transfers and mints (by reading; the stand-ins replace the calls).
- `vault_initialised_once_atomically`: No instruction creates a vault. The constructor Vault::new is the base case of the shared invariants.

## Properties

"Not checked" names the part of a property that no rule establishes.

### Recorded counts match tokens and shares

Every handler must record exactly the tokens and shares it moves, and the vault must hold what it records.

| Property | Component | Result | Rules | Not checked |
|---|---|---|---|---|
| `fee_exact_updates_vault_counters` | fee | Finding F1 | 0 of 2 verified |  |
| `deposit_exact_credits_exactly_tokens_received` | deposit | Verified | 2 of 2 verified |  |
| `cpi_amounts_match_booked_effect` | protocol | Finding F1 | 5 of 6 verified | Balances and supply against the recorded counts, assuming the user's account, or a slash's destination, is not the vault's own and the fee account is a separate one. The fee transfer is checked in the fee component (sends_fee_to_fee_account), the amounts the user pays and gets in deposit, fee and redeem. |
| `shares_supply_equals_vault_shares` | protocol | Finding F1 | 6 of 7 verified | Slash and update_reward take no shares mint; their instances hold because the mint is not passed. The operation behind collect_fee leaves shares alone (fee component). |
| `vault_token_balance_backs_recorded_assets_and_fees` | protocol | Verified | 7 of 7 verified | Assuming that the user's token account, or a slash's destination, is not the vault's own. The stored fee is always zero (invariant_rules). collect_fee has no compiled handler. |
| `plain_deposit_exact_effects` | deposit | Verified | 2 of 2 verified | That no other vault field changes is checked by the protocol component (deposit_keeps_configuration, deposit_keeps_lamports_and_size) and by no_stored_fee_deposit in invariant_rules. |
| `redeem_shares_exact_effects` | redeem | Verified | 3 of 3 verified | That no other vault field changes is checked in the protocol component (redeem_keeps_configuration). That no other token account changes is not asserted. |
| `slash_exact_effects` | reward_slash | Verified | 2 of 2 verified | Assuming the destination is not the vault's own account for the token half. That the debited account is the recorded one is VIOLATED (protocol, slash_uses_recorded_vault_account); that it is the PDA, and the signer seeds, are not covered. Other vault fields: protocol, slash_keeps_configuration. |

### Share price and solvency

Only a slash may lower the price of a share, and shares never exceed assets.

| Property | Component | Result | Rules | Not checked |
|---|---|---|---|---|
| `vault_solvency_all_instructions` | invariant_rules | Verified | 9 of 9 verified | The base case is Vault::new: no instruction creates a vault, so a deployment that writes other initial values is outside the proof. collect_fee is checked on the operation vault_collect_fee; its handler is not compiled. That an instruction which would break the invariant fails is what the steps show for successful calls. |
| `share_price_only_slash_decreases` | protocol | Finding F6 | 7 of 10 verified | never_lowers_share_price reads the recorded counts and holds trivially for process_deposit_with_fee_exact, which records nothing; never_dilutes_holders, on tokens and shares that move, is the one that speaks for it, assuming that the user's account is not the vault's and that the fee account is separate from both. |
| `exact_deposits_charge_full_share_value` | deposit | Finding F6 | 0 of 2 verified | Checked on the operations, against the assets booked. That the handlers transfer what is booked is deposit_exact_credits_tokens_received (VERIFIED) and, in the fee component, fee_deposit_exact_credits_tokens_received (VIOLATED). |
| `conversion_formulas_match_spec` | deposit | Verified | 6 of 6 verified |  |
| `redeem_never_exceeds_pro_rata` | redeem | Verified | 2 of 2 verified |  |
| `split_redemption_no_gain` | redeem | Verified | 1 of 1 verified | Assumes the two amounts add up within 64 bits and shares > 0; compared with the quote for the sum, which redeem_pays_pro_rata_rounded_down shows the handler pays. |
| `redeem_payout_at_least_amount_when_solvent` | redeem | Verified | 1 of 1 verified |  |
| `full_redemption_leaves_no_residue` | redeem | Verified | 1 of 1 verified | One redemption of the whole recorded supply, not a sequence of partial ones. That the payout is within the vault's balance is assumed by the transfer stand-in, not shown, though no handler takes a backed vault to one that records more than it holds (protocol, *_stays_backed, VERIFIED). After process_deposit_with_fee_exact the shares in existence exceed the recorded ones, and the excess cannot be redeemed (protocol, fee_deposit_exact_keeps_supply_equal_to_shares, VIOLATED). |

### Economic attacks on depositors and holders

Nobody gains at others' expense by round trips, donations or timing.

| Property | Component | Result | Rules | Not checked |
|---|---|---|---|---|
| `deposit_redeem_round_trip_never_profits` | deposit | Verified | 4 of 4 verified | One deposit and one redemption, not a sequence of deposits. The remaining holders' price is checked in the protocol component (never_dilutes_holders, never_lowers_share_price). |
| `deposit_prices_against_unrecognised_rewards` | deposit | Finding F1, F4 | 3 of 8 verified |  |
| `donation_inflation_against_deposits` | deposit | Finding F3 | 3 of 7 verified | Value loss is checked for a vault at a price of one that holds exactly what it records, the state before any reward or slash. That a donation can make a deposit fail is seen in deposits_live_when_shares_zero_assets_positive for an empty vault only; a deposit worth less than one share is refused at any price (control deposit_errs_below_one_share). |
| `user_bounded_slippage_on_deposit_and_redeem` | deposit | Finding F8 | 1 of 4 verified | No instruction takes a minimum, so the rules check what one would protect: the quote before a donation or a slash. The fee variants and a price moved by another deposit or redemption are not checked. The "worth at least the payment less one share" bound is checked for process_deposit only, not for the exact or fee variants. That redeeming just before a slash shifts the loss to the holders who stay has no rule: by reading it does, because redemptions pay at the current price with no delay. |

### Calls that must succeed

A valid deposit, redemption, update or slash is not blocked.

| Property | Component | Result | Rules | Not checked |
|---|---|---|---|---|
| `deposits_live_when_shares_zero_assets_positive` | deposit | Finding F5 | 5 of 9 verified |  |
| `deposit_liveness_in_solvent_vault` | deposit | Verified | 3 of 3 verified | Checked on the operations. Account validation and the SPL Token calls of the handlers are outside these rules; the handlers are shown able to succeed only in the model, by the possible_into_empty_vault probes, which cross the stand-ins and the unconstrained PDA. |
| `holder_can_always_redeem_pro_rata` | redeem | Verified | 4 of 4 verified | "Never returns an error" is about the program's own checks and arithmetic, with the right accounts, an amount above zero and a sufficient vault balance; a panic would be pruned, and the success probe crosses the stand-ins. It does not follow a sequence of instructions: after process_deposit_with_fee_exact more shares exist than the vault records, and the excess cannot be redeemed (fee component). |
| `update_reward_always_syncable` | reward_slash | Finding F15 | 1 of 2 verified |  |
| `update_reward_liveness` | reward_slash | Verified | 1 of 1 verified | Rules out the program's own arithmetic error. A panic would be pruned, not reported; the operation contains none. |
| `slash_liveness_when_solvent` | reward_slash | Verified | 3 of 3 verified | The no-error half is on the operation vault_process_slash. The probe slash_of_whole_surplus_possible reaches success of the handler in the model only: it crosses the unconstrained PDA and the transfer stand-in. |
| `fee_account_state_cannot_block_fee_deposits` | fee | Skipped | none |  |
| `accrued_fees_collectible` | fee | Skipped | none |  |

### Fees

Fees are charged at the configured rate, sent to one place and never counted as share backing.

| Property | Component | Result | Rules | Not checked |
|---|---|---|---|---|
| `fee_amount_tracks_fee_tokens` | fee | Verified | 3 of 3 verified | Assuming the fee account is neither the vault's nor the user's token account, which the program does not check (VIOLATED: fee_deposit*_requires_separate_fee_account, and in protocol fee_deposit*_refuses_fee_account_as_user). collect_fee is checked on the operation: it pays the stored fee once. Its transfer is not covered, the handler not being compiled. |
| `deposit_with_fee_exact_effects` | fee | Verified | 3 of 3 verified | That no other vault field changes is checked in the protocol component and by no_stored_fee_fee_deposit in invariant_rules. That no other token account changes is not asserted. |
| `fee_tokens_never_back_shares` | fee | Verified | 2 of 2 verified | Checked for the two fee deposits. The other instructions move no fee; a reward update is checked against the stored fee in reward_slash. Tokens in a fee account that is the vault's own asset account are the violation of fee_account_distinct_from_vault_assets. |
| `fee_base_and_rounding_consistent` | fee | Finding F1, F7 | 5 of 9 verified | Debit = vault tokens + fee and debit <= amount assume separate accounts. The equality against what Vault.assets is credited fails for the exact variant, which credits nothing (fee_deposit_exact_credits_tokens_received). |
| `collect_fee_pays_exact_fee_amount_and_resets` | fee | Verified | 1 of 1 verified | Checked on the operation vault_collect_fee. The handler is not compiled, so its transfer, accounts and signer are not covered. The keys and bumps of the vault are not compared. |
| `fee_deposit_rejects_fee_bps_above_100_percent` | fee | Verified | 4 of 4 verified | That a failed call changes nothing is the runtime's rollback. |
| `no_fee_is_stored` | invariant_rules | Verified | 9 of 9 verified | The base case is Vault::new: no instruction creates a vault, so a deployment that writes other initial values is outside the proof. collect_fee is checked on the operation vault_collect_fee. |
| `update_reward_excludes_fee_tokens` | reward_slash | Verified | 1 of 1 verified | The stored fee is always zero (proved by no_stored_fee_* in invariant_rules), so the rule cannot tell a handler that subtracts it from one that does not. By reading, the handler does not subtract it. |
| `plain_deposit_bypasses_configured_fee` | deposit | Finding F9 | 0 of 2 verified | The rules check the first half, that the call fails. Charging the same fee would also satisfy the property; by reading, neither handler charges any. A design question for the team. |
| `deposit_variants_agree` | deposit | Finding F1 | 2 of 3 verified | "The same account checks" has no rule comparing them, and by reading it is false: process_deposit lacks the self-transfer check (protocol, deposit_refuses_vault_as_user), and the fee loader derives no PDA where the plain loader does. The rest is compared on the operations: state change and the amounts each asks the handler to move. The movements themselves are checked per handler elsewhere. |

### Who may act

Privileged and user actions need the right signature.

| Property | Component | Result | Rules | Not checked |
|---|---|---|---|---|
| `admin_roles_require_recorded_signer` | reward_slash | Verified | 1 of 1 verified | Slash only; process_collect_fee is not compiled. The rule says the signer is the admin recorded in the vault passed, not that the vault is genuine (protocol, slash_requires_program_owned_vault). |
| `redeem_requires_shares_owner_or_delegate` | redeem | Verified | 1 of 1 verified | The program checks the signature. That the signer owns the shares account, or is its delegate, is checked by SPL Token's burn, which the stand-in does not model. |
| `update_reward_rate_limited_per_epoch` | reward_slash | Finding F10 | 0 of 1 verified |  |
| `collect_and_slash_bounded_to_their_pools` | reward_slash | Verified | 2 of 2 verified | Slash only, and assuming the destination is not the vault's own account. process_collect_fee is not compiled; the operation is checked in the fee component. |

### Account validation

Handlers accept only the vault's own accounts.

| Property | Component | Result | Rules | Not checked |
|---|---|---|---|---|
| `vault_info_owned_by_program_and_typed` | protocol | Finding F13 | 0 of 7 verified | The owner. The program defines one account type and no discriminator, so there is no type check to test. |
| `vault_pdas_bound_to_vault` | protocol | Finding F11 | 11 of 12 verified | The recorded-key half, which a slash does not check (VIOLATED). The prover leaves derived addresses unconstrained, so the PDA half and the bumps are not checked. |
| `pda_checks_consistent_across_instructions` | protocol | Finding F11 | 11 of 12 verified | The recorded-key half; derived addresses are unconstrained in the prover. |
| `pda_signer_seeds_scoped_to_intended_ops` | protocol | Finding F11 | 11 of 12 verified | That the calls target SPL Token, and the recorded accounts except for a slash (slash_uses_recorded_vault_account, VIOLATED). The seeds, and the SPL instruction itself, are replaced by the stand-ins; their amounts are cpi_amounts_match_booked_effect. |
| `user_token_accounts_bound_to_vault_mints` | protocol | Verified | 5 of 5 verified | That the mints passed are the recorded ones. That the user's token accounts belong to those mints is checked by SPL Token, which the stand-ins do not model. |
| `instruction_isolated_to_own_vault_and_signer_accounts` | protocol | Finding F11 | 13 of 14 verified | That the vault-side accounts are the recorded ones and the authority signed. Which user accounts the authority may debit is SPL Token's check. Accounts not passed cannot change (runtime). |
| `self_transfer_rejected_all_paths` | protocol | Finding F12 | 4 of 7 verified | The user's asset account. A shares account owned by the vault is not checked: nothing in the program makes one. The last clause, no asset credit or debit against an unmoved balance, is also broken by a slash to the vault's own account (reward_slash, slash_refuses_vault_as_destination). |
| `fee_account_distinct_from_vault_assets` | fee | Finding F12 | 0 of 2 verified | The half about the user's account is in the protocol component: fee_deposit*_refuses_fee_account_as_user, both VIOLATED, and fee_deposit*_refuses_vault_as_user, VERIFIED. |
| `slash_destination_not_vault_assets` | reward_slash | Finding F11 | 0 of 1 verified | The rest of the claim, equal decreases of record and balance for any other destination, is slash_moves_exact_amount and slash_removes_exact_amount. |
| `slash_assets_mint_matches_vault` | reward_slash | Finding F11 | 0 of 1 verified | The mint passed. That the destination is a token account of that mint follows from SPL Token's transfer, which requires source and destination to share a mint; the stand-in does not model it. |
| `update_reward_assets_account_is_genuine_token_account` | reward_slash | Finding F12 | 0 of 1 verified | The owner program. That the key is the recorded one is checked in the protocol component (update_reward_uses_recorded_vault_account). The token account's mint and owner are not checked by the program or by a rule. |
| `vault_token_accounts_pinned` | protocol | Skipped | none |  |
| `redeem_vault_info_writable` | redeem | Skipped | none |  |

### What handlers leave alone and refuse

Configuration never changes, and empty or excessive amounts are refused.

| Property | Component | Result | Rules | Not checked |
|---|---|---|---|---|
| `config_fields_immutable` | protocol | Verified | 7 of 7 verified | That fee_bps is at most 10000 is not an invariant the program establishes: nothing creates or validates a vault. The fee deposits refuse a higher rate (fee component). That redemption changes no other user's token account is not asserted. |
| `no_lamport_owner_or_size_changes` | protocol | Verified | 7 of 7 verified | Data length, and lamports as far as the program's own code goes. The owner field and rent exemption are not checked. The stand-ins move no lamports, so the lamport half says nothing about SPL Token: with wrapped SOL as the asset, its transfers do move lamports of the token accounts, by design. |
| `update_reward_monotone_and_only_writes_assets` | reward_slash | Verified | 2 of 2 verified | The keys, rate and bumps are compared in the protocol component (update_reward_keeps_configuration), lamports and size in update_reward_keeps_lamports_and_size. The control shows that an underfunded update can end in the arithmetic error; that it always fails is the content of the violation recorded under update_reward_always_syncable. |
| `deposits_reject_zero_amount_or_zero_shares` | deposit | Finding F14 | 7 of 8 verified |  |
| `redeem_rejects_amount_above_supply_or_balance` | redeem | Verified | 1 of 1 verified | The bound by the user's balance is SPL Token's: the stand-in drops a burn above the balance, so that half holds by construction. The bound by Vault.shares is the program's. That a failed call changes nothing is the runtime's rollback. |
| `redeem_zero_supply_fails_cleanly` | redeem | Verified | 2 of 2 verified | That it returns an error rather than panicking is not distinguished: a panic would be pruned. |
| `slash_zero_amount_rejected` | reward_slash | Finding F11 | 0 of 1 verified |  |

### Entry and creation

The program can be called and vaults are created safely.

| Property | Component | Result | Rules | Not checked |
|---|---|---|---|---|
| `every_instruction_reachable_via_entrypoint` | protocol | Skipped | none |  |
| `prefunded_pda_cannot_block_vault_creation` | protocol | Skipped | none |  |
| `vault_initialised_once_atomically` | protocol | Skipped | none |  |

Descriptions, rule names and each rule's verdict are in `report.json`.

## What limits confidence

- Panics are pruned: rules speak about calls that return. `overflow-checks = true` in the release profile, so an overflow fails the transaction.
- The four SPL Token wrappers are replaced by stand-ins that move the amounts. Token account ownership, mints, delegates, frozen state, signer seeds and the instruction itself are not modelled; a transfer or burn above the balance is dropped. Two account entries with equal keys keep separate data in the model.
- Derived addresses are unconstrained in the prover, so no rule checks that an address is the right PDA.
- No instruction creates a vault. The shared invariants start from the constructor `Vault::new`; a deployment that writes other values is outside the proof.
- Rules that say so assume the user's token account is not the vault's, or that the fee account is separate. The gaps behind these assumptions are F11 and F12, and the limitation deposit_refuses_vault_as_user.
- Account sizes are assumed: 226 bytes for a vault, 165 for a token account, 82 for the shares mint.
- The prover treats `Rc::drop_slow` and `drop_in_place` of `AccountInfo` and `Signer` as external, and warns that results depending on them may be unsound. They free memory and compute nothing a rule reads.
- No sanity failures, no summaries added to CVLR's stock ones, no `optimistic_loop`; loops unrolled twice.
- The rules were written in one session, and separate agents that had not written them judged each module; all six were accepted in the second round, before the F2 fix. The fix and the updated texts were not judged again. Those agents are AI reviewers, not human auditors.

Classes of property that produced none:

- Lifecycle, closing and resizing accounts, undeclared accounts: the program has no such instruction or access.
- Where a PDA comes from: derived addresses are unconstrained in the prover.

## Changes to the crate

- `setup` added the CVLR crates to the workspace `Cargo.toml` and `Cargo.lock`; the `certora` and `certora_unit_*` features, optional dependencies and `[package.metadata.certora]` to `programs/vault/Cargo.toml`; and a feature-gated `mod certora;` to `programs/vault/src/lib.rs`.
- `programs/vault/src/processor/spl_token_utils.rs`: `mock_fn` attributes on the four SPL wrappers, active only with the `certora` feature. The Prover's own model of a CPI moves nothing, so every rule about a token balance or a mint's supply would pass or fail having checked nothing. The stand-ins apply the amount through cvlr_solana::token. Cost: Building the SPL instruction (program id, account order, authority, signer seeds) is not covered. The model checks no owner, mint, delegate, frozen state or signature; a transfer or burn above the balance is dropped rather than returned as an error; accounts with equal keys are a no-op transfer. Every mint, burn and transfer is taken to succeed otherwise.
- New directory `programs/vault/src/certora/` with the rules. No dependency was moved.
- `programs/vault/src/processor/deposit_exact.rs`: the F2 fix, the only change to the program's logic.

## Where the properties came from

The hosted property generator (run `a59024dc-1b4a-4b3b-91f9-f353eebe9416`) produced 66. 2 were dropped:

- `deposit_arithmetic_no_overflow_or_panic`: States that the handlers never panic. A panic fails the transaction and changes nothing, so it is excluded by the hard rules (reference/properties.md). The arithmetic half is moot: the release profile sets overflow-checks, so nothing wraps.
- `shared_loaders_and_math_never_panic`: States that every instruction returns an error rather than panicking. Excluded by the hard rules for the same reason.

One was added locally: `no_fee_is_stored`.

## Prover jobs

| Component | Rules | Job |
|---|---|---|
| deposit | 60 | [report](https://prover.certora.com/output/60724/8e770c6f283a4e0c900ccf0491f4ab61) |
| fee | 19 | [report](https://prover.certora.com/output/60724/b4d85ebbf80b4d70a753bc0206fcc89e) |
| redeem | 14 | [report](https://prover.certora.com/output/60724/45464f2ad3ba4d6c87061812c9d01f7e) |
| reward_slash | 17 | [report](https://prover.certora.com/output/60724/8148f5e6fefb4cf69d8fcea7964515fe) |
| protocol | 73 | [report](https://prover.certora.com/output/60724/a629ac1d8c164803a4ea2cfcb6f2d624) |
| invariant_rules | 18 | [report](https://prover.certora.com/output/60724/e7a0c85081da48919102342a9208a4ee) |

```
group   2b196795-30ad-460b-9946-d094d8a05214
budget  500 jobs, 5000 min
used    29 jobs, 101 min (0 running, counted at 30 min or their time so far)
left    471 jobs, 4899 min
  deposit                                         7 jobs     29 min   0 running
  protocol                                        4 jobs     26 min   0 running
  redeem                                          4 jobs     15 min   0 running
  fee                                             5 jobs     14 min   0 running
  reward_slash                                    5 jobs      9 min   0 running
  invariant_rules                                 4 jobs      8 min   0 running
```

## Re-running

One command per component, with default settings (`loop_iter` 2) and `CERTORAKEY` set:

```
certora-cvlr prove . --component deposit
certora-cvlr prove . --component fee
certora-cvlr prove . --component redeem
certora-cvlr prove . --component reward_slash
certora-cvlr prove . --component protocol
certora-cvlr prove . --component invariant_rules
```

`certora-cvlr` is AutoProver's wrapper, which this run kept in `.certora_internal/cvlr/` (not committed).
