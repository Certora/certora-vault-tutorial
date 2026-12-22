# deposits: commentary (round 2)

Module: `programs/vault/src/certora/specs/deposits.rs`, built with `--features certora,certora_unit_deposits`
(cvlr 0.6.4, cvlr-solana 0.4.7). Settings: `loop_iter` 2, `optimistic_loop` off (the unit's default conf,
unchanged). No summary file was written. No program source was changed by this unit.

Handlers of the component: `crate::processor::process_deposit`, `crate::processor::process_deposit_exact`.

**At the top, as the brief asks:**

* The last job (job 3) is a full run of the module exactly as handed over, and it gave **every one of the 44
  rules a verdict**: 34 VERIFIED, 10 VIOLATED, no TIMEOUT, no SANITY_FAILED, no rule without a status.
* **The `vault_solvent` re-run on this round's shared code verified all seven steps.** The orchestrator's job
  https://prover.certora.com/output/60724/2c3643c9803e46768de08f42feabb304?anonymousKey=ec9f6a78fba2b43e59f5e51854a40152f5ebd35f
  was still `RUNNING` when job 3 finished and when the hand-over files were first written; read again with
  `certora-cvlr wait` just before hand-over (01:10 UTC) it printed FINISHED with
  `rule_vault_solvent_process_deposit`, `_process_deposit_exact`, `_process_deposit_with_fee`,
  `_process_deposit_with_fee_exact`, `_process_redeem_shares`, `_process_slash` and `_process_update_reward`
  all VERIFIED. Nothing to flag. The rules that assume the invariant are listed under "Where `vault_solvent`
  is assumed".
* Every verdict below is from round-2 jobs, on the code as the barrier left it (PDA stand-ins of
  `invariants/pda.rs`, funded-source transfer stand-ins of `invariants/cpi.rs`, exact-length account arrays).
  No round-1 verdict is used as evidence; round-1 jobs are cited only as history.

## Result of the last full job (job 3)

https://prover.certora.com/output/60724/edc3ca5aa423472ea23125333430db49?anonymousKey=6061db695f9c9d07d2d2d35b65d8b5d537a04c55

Module sha256 at submission and at hand-over (unchanged since):
`0b34f597f6678ea2550bebb5d396ee66376ae69035ac5664c6cca3aebbea8299`
(`programs/vault/src/certora/specs/deposits.rs`).

44 rules, every one with a verdict, FINISHED inside the first 8-minute wait (7 prover minutes by
`prover-cli --budget`).

| rule | drives | verdict | reading |
|---|---|---|---|
| `rule_deposit_rejects_vault_assets_account_as_source_process_deposit` | `crate::processor::process_deposit` | VIOLATED | finding 1 (genuine issue) |
| `rule_deposit_rejects_vault_assets_account_as_source_process_deposit_exact` | `crate::processor::process_deposit_exact` | VERIFIED | |
| `rule_deposit_mints_at_most_proportional_shares_process_deposit` | `crate::processor::process_deposit` | VIOLATED | consequence of finding 1 through the token model (prover limitation) |
| `rule_deposit_mints_at_most_proportional_shares_process_deposit_distinct_source` | `crate::processor::process_deposit` | VERIFIED | |
| `rule_deposit_mints_at_most_proportional_shares_process_deposit_exact` | `crate::processor::process_deposit_exact` | VIOLATED | finding 2 on the token accounts (genuine issue) |
| `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets` | `crate::operations::vault_deposit_assets` | VERIFIED | |
| `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets_exact` | `crate::operations::vault_deposit_assets_exact` | VIOLATED | finding 2 (genuine issue) |
| `rule_deposit_empty_vault_one_share_per_asset_process_deposit` | `crate::processor::process_deposit` | VIOLATED | consequence of finding 1 through the token model (prover limitation) |
| `rule_deposit_empty_vault_one_share_per_asset_process_deposit_distinct_source` | `crate::processor::process_deposit` | VERIFIED | |
| `rule_deposit_empty_vault_one_share_per_asset_process_deposit_exact` | `crate::processor::process_deposit_exact` | VERIFIED | |
| `rule_deposit_empty_vault_one_share_per_asset_vault_deposit_assets` | `crate::operations::vault_deposit_assets` | VERIFIED | |
| `rule_deposit_empty_vault_one_share_per_asset_vault_deposit_assets_exact` | `crate::operations::vault_deposit_assets_exact` | VERIFIED | |
| `rule_deposit_shares_not_short_beyond_rounding_process_deposit` | `crate::processor::process_deposit` | VERIFIED | |
| `rule_deposit_shares_not_short_beyond_rounding_process_deposit_exact` | `crate::processor::process_deposit_exact` | VERIFIED | |
| `rule_deposit_shares_not_short_beyond_rounding_vault_deposit_assets` | `crate::operations::vault_deposit_assets` | VERIFIED | |
| `rule_deposit_shares_not_short_beyond_rounding_vault_deposit_assets_exact` | `crate::operations::vault_deposit_assets_exact` | VERIFIED | |
| `rule_deposit_takes_exactly_amount_process_deposit` | `crate::processor::process_deposit` | VIOLATED | consequence of finding 1 through the token model (prover limitation) |
| `rule_deposit_token_movements_assets_process_deposit_distinct_source` | `crate::processor::process_deposit` | VERIFIED | |
| `rule_deposit_exact_takes_at_most_amount_process_deposit_exact` | `crate::processor::process_deposit_exact` | VERIFIED | |
| `rule_deposit_token_movements_assets_from_user_process_deposit_exact` | `crate::processor::process_deposit_exact` | VERIFIED | |
| `rule_deposit_token_movements_assets_to_vault_process_deposit_exact` | `crate::processor::process_deposit_exact` | VERIFIED | |
| `rule_deposit_token_movements_shares_process_deposit` | `crate::processor::process_deposit` | VERIFIED | |
| `rule_deposit_token_movements_shares_process_deposit_exact` | `crate::processor::process_deposit_exact` | VERIFIED | |
| `rule_deposit_accounting_takes_amount_and_mints_vault_deposit_assets` | `crate::operations::vault_deposit_assets` | VERIFIED | |
| `rule_deposit_accounting_takes_and_mints_at_least_one_vault_deposit_assets_exact` | `crate::operations::vault_deposit_assets_exact` | VERIFIED | |
| `rule_deposit_accounting_takes_at_most_amount_vault_deposit_assets_exact` | `crate::operations::vault_deposit_assets_exact` | VERIFIED | |
| `rule_probe_deposit_can_succeed_with_shares_process_deposit` | `crate::processor::process_deposit` | VERIFIED | probe reached |
| `rule_probe_deposit_can_succeed_empty_vault_process_deposit` | `crate::processor::process_deposit` | VERIFIED | probe reached |
| `rule_probe_deposit_can_succeed_zero_shares_with_assets_process_deposit` | `crate::processor::process_deposit` | VIOLATED | probe NOT reachable: finding 3 (genuine issue) |
| `rule_probe_deposit_can_succeed_with_shares_process_deposit_exact` | `crate::processor::process_deposit_exact` | VERIFIED | probe reached |
| `rule_probe_deposit_can_succeed_empty_vault_process_deposit_exact` | `crate::processor::process_deposit_exact` | VERIFIED | probe reached |
| `rule_probe_deposit_can_succeed_zero_shares_with_assets_process_deposit_exact` | `crate::processor::process_deposit_exact` | VIOLATED | probe NOT reachable: finding 3 (genuine issue) |
| `rule_control_deposit_can_succeed_with_shares`, `_empty_vault`, `_zero_shares_with_assets` | no call (controls of the handler probes) | VERIFIED ×3 | control reached |
| `rule_probe_accounting_can_succeed_with_shares_vault_deposit_assets` | `crate::operations::vault_deposit_assets` | VERIFIED | probe reached |
| `rule_probe_accounting_can_succeed_empty_vault_vault_deposit_assets` | `crate::operations::vault_deposit_assets` | VERIFIED | probe reached |
| `rule_probe_accounting_can_succeed_zero_shares_with_assets_vault_deposit_assets` | `crate::operations::vault_deposit_assets` | VIOLATED | probe NOT reachable: finding 3 (genuine issue) |
| `rule_probe_accounting_can_succeed_with_shares_vault_deposit_assets_exact` | `crate::operations::vault_deposit_assets_exact` | VERIFIED | probe reached |
| `rule_probe_accounting_can_succeed_empty_vault_vault_deposit_assets_exact` | `crate::operations::vault_deposit_assets_exact` | VERIFIED | probe reached |
| `rule_probe_accounting_can_succeed_zero_shares_with_assets_vault_deposit_assets_exact` | `crate::operations::vault_deposit_assets_exact` | VIOLATED | probe NOT reachable: finding 3 (genuine issue) |
| `rule_control_accounting_can_succeed_with_shares`, `_empty_vault`, `_zero_shares_with_assets` | no call (controls of the accounting probes) | VERIFIED ×3 | control reached |

**How to read a probe or control.** They are `cvlr_satisfy!` rules. VERIFIED means the prover found an
execution that reaches the `satisfy` with its condition true (the call returned `Ok`; for a control, the
pre-state exists). VIOLATED means no execution does: from that pre-state the call cannot return `Ok`. The
status file records the word `wait` printed.

Three findings (three root causes), ten rules that are not VERIFIED, all ten in `expected_failures`:

1. `process_deposit` accepts the vault's own assets account as the depositor's assets account. One rule states
   it and is a `genuine issue`; three more strict rules fail only on that case and only because the token model
   carries out the self-transfer, and are `prover limitation` (4 rules in all).
2. `vault_deposit_assets_exact`, so `process_deposit_exact`, rounds the assets it takes DOWN: the depositor
   gets more shares than it pays for. Shown on the accounting function and, new in round 2, on the token
   accounts through the handler (2 rules, `genuine issue`).
3. A vault with zero shares and positive recorded assets accepts no deposit, and anyone can put an empty vault
   in that state (4 rules, `genuine issue`, availability).

On the kinds: the three `prover limitation` entries are for rules that are VIOLATED by a counterexample that
is the model's and not the program's (brief, "Handling results" (3); round-1 judge, blocking item 3). No
entry is for a rule that timed out, and no rule of the module is without a verdict.

## What changed against round 1 (the judge's blocking list)

1. Token-movement rules are back in the module, for both handlers and both sides:
   `rule_deposit_token_movements_shares_process_deposit_exact` (macro, unchanged),
   `rule_deposit_token_movements_assets_process_deposit_distinct_source` (same body, written out as a function,
   with the doc comment the judge asked for), and the `process_deposit_exact` assets rule split in two, each
   reading one token account and the vault: `rule_deposit_token_movements_assets_from_user_process_deposit_exact`
   and `rule_deposit_token_movements_assets_to_vault_process_deposit_exact`. All VERIFIED. `partial` is rewritten.
2. The two strict handler rules for `process_deposit_exact` are back:
   `rule_deposit_mints_at_most_proportional_shares_process_deposit_exact` (same body as the `process_deposit`
   one, by the same macro) is VIOLATED with finding 2's shape and a distinct source, so it is marked
   `genuine issue` as finding 2 seen on the token accounts;
   `rule_deposit_exact_takes_at_most_amount_process_deposit_exact` is VERIFIED.
3. `rule_deposit_mints_at_most_proportional_shares_process_deposit` and
   `rule_deposit_takes_exactly_amount_process_deposit` are now `prover limitation`, with the full reason in each
   marking. Neither body was changed and no assumption was added; the distinct-source rules stand beside them.
4. The `pre_state` of the four case-(c) markings and of both finding-2 markings says that the pre-state is
   booked by `process_update_reward` through `spl_token_account_amount`, a stub returning 0 in the shipped
   source and a read of the token balance in the verified build.
5. The stale text about the PDA summary is gone from the module, the status file and this commentary: handler
   witnesses cross the stand-ins of `invariants/pda.rs` and show success for some derived address.

Also from "For round 2 regardless of the verdict": every handler rule, probe and control uses
`crate::certora_handler_accounts!`; the module header describes the eight-account array; the optional twin
(`rule_deposit_mints_at_most_proportional_shares_process_deposit_distinct_source`) and handler-level rules for
`deposit_shares_not_short_beyond_rounding` were written and VERIFIED. Beyond what the judge asked: handler-level
rules for the empty-vault clause (three, one of them a strict rule that fails on finding 1's case).

## Two kinds of rule

* **Handler rules** build `crate::certora_handler_accounts!(<handler>)`: a `Box<[AccountInfo; 8]>` with one
  `cvlr_solana::cvlr_new_account_info()` per account the handler takes (the same constructor
  `cvlr_deserialize_nondet_accounts` uses for each of its 16), pass `&array[..]`, and end with
  `core::mem::forget(array)`. Keys, owners, flags, lamports, data and data lengths are arbitrary; accounts
  occupy disjoint memory and their keys may coincide. The handlers take their accounts with
  `next_account_info` and never look at the rest of the slice, so eight accounts in the loader's order is the
  same input as the first eight of sixteen (read from the code). A rule reads what it needs, calls the handler
  with a nondet `amount` and `.unwrap()`s it, then asserts ("success implies"). In the verified build the
  program's `require*!` guards panic; a path that panics or returns `Err` is pruned, as the runtime reverts it.
  The vault is read in place with the shared `crate::certora::specs::invariants::support::vault_of`; token
  amounts with `cvlr_solana::token::spl_token_account_get_amount`. Account positions: 0 vault, 1 vault assets
  account, 2 assets mint, 3 shares mint, 4 user assets account, 5 authority, 6 user shares account, 7 token
  program.
* **Accounting rules** call `crate::operations::vault_deposit_assets` or
  `crate::operations::vault_deposit_assets_exact` on `let mut vault: Vault = nondet();` (the shared
  `impl Nondet for Vault`, every field unconstrained) with a nondet `amount`, `.unwrap()` the result and assert
  over the returned `VaultEffect` (`shares_to_user`, `assets_to_vault`: the two amounts the handler then passes
  to `spl_mint_shares` and `spl_transfer_assets_from_user`) and over the vault's fields.
  **What that narrowing costs:** account validation (`DepositContext::load`: the three key comparisons with the
  vault's recorded keys, the signer flag, the token program id, the PDA checks), the self-transfer guard of
  `process_deposit_exact`, and the token movement itself are outside an accounting rule. It says what the
  program's accounting computes and records, not what tokens moved. The functions are the program's own; no
  logic is reimplemented in the harness.

In round 2 every clause of every property has a handler rule; the accounting rules stay beside them (they are
free of the token model and of the PDA stand-ins, and they carry finding 2 and finding 3 with nothing but the
program's arithmetic on the path).

Functions the harness defines: `recorded`, `source_is_vault_assets_account`, `int`, `assume_case`,
`well_formed_deposit`, `well_formed_accounting_deposit` (reads, a key comparison, a widening and assumption
helpers; none reproduces program logic or a state transition).

## Where `vault_solvent` is assumed

`cvlr_assume!(vault_solvent(&vault))` on the PRE-state, only where the property's own text says "a solvent
vault": the five `rule_deposit_mints_at_most_proportional_shares_*`, the four
`rule_deposit_shares_not_short_beyond_rounding_*`, and all probes and controls of `deposit_can_succeed`. Behind
it are the seven step rules of `invariant_rules.rs`: `rule_vault_solvent_process_deposit`,
`_process_deposit_exact`, `_process_deposit_with_fee`, `_process_deposit_with_fee_exact`,
`_process_redeem_shares`, `_process_update_reward`, `_process_slash`. Their re-run on this round's shared code
is the orchestrator's job 2c3643c9 (link at the top of this file): FINISHED, all seven VERIFIED. There is no
base case (no instruction creates a `Vault`), so everything that assumes it is conditional on
the vault having been created solvent, outside the program. It is never restated locally.

The rules of `deposit_takes_what_was_agreed_and_mints_something` and
`deposit_rejects_vault_assets_account_as_source`, and the six empty-vault rules, do not assume it (an empty
vault is solvent by its own hypothesis).

## Per property

### deposit_rejects_vault_assets_account_as_source (attack vector)

`rule_deposit_rejects_vault_assets_account_as_source_<handler>` (handler rules, one per handler). Shape: compare
`accounts[4].key == accounts[1].key` before the call (the comparison `process_deposit_exact` itself makes; a key
does not change), call, `.unwrap()`, `cvlr_assert!(!source_is_vault_assets_account)`. Stated success-implies
because the guard panics in the verified build (an `is_err()` assertion would be vacuous).

* Assumptions: none. Implicit, by pruning, and the same as the handler's own first read: the vault account
  holds at least `size_of::<Vault>()` bytes (the rule logs recorded shares and assets before the call).
* "The same account" is "the same key": two positions never share data, so an account passed twice appears as
  two accounts with equal keys. `==` on keys is not affected by the ordering caveat of `cvlr.md`.
* `process_deposit_exact`: VERIFIED (vacuity check passed). The guard is a plain key comparison; the verdict
  does not depend on which address the PDA stand-ins derive.
* `process_deposit`: VIOLATED. Finding 1 below.

### deposit_mints_at_most_proportional_shares

`minted` is the increase of the token amount of accounts[6], `assets_taken` the increase of the token amount of
accounts[1] ("what entered the vault" is tokens, not the recorded `assets`: the attack-vector property's text
separates the two). The cross-multiplication is over `NativeInt` built from the `u64`s read, so every operand
is below 2^64 and no product wraps.

* `rule_deposit_mints_at_most_proportional_shares_process_deposit` and `..._process_deposit_exact` (handler
  rules, one macro, the strict statement). Assert both amounts are increases, then
  `minted * assets_before <= assets_taken * shares_before`. Assumption: `vault_solvent` (the property's own
  hypothesis). Implicit: accounts[1] and accounts[6] hold at least the 165 bytes of a token account (the rule
  reads their amounts before the call; when accounts[4] has the key of accounts[1] the handler's transfer does
  not read accounts[1], so for that account this is the rule's narrowing; every SPL token account has 165
  bytes or more). `process_deposit`: VIOLATED, only with the vault's assets account as the source (finding 1's
  case, `prover limitation`). `process_deposit_exact`: VIOLATED with a distinct source (finding 2,
  `genuine issue`).
* `rule_deposit_mints_at_most_proportional_shares_process_deposit_distinct_source` (handler rule, the same
  macro body). Assumptions: `vault_solvent`, and that accounts[4] does not have the key of accounts[1]. The
  second is **not** a fact about `process_deposit` (which does not check it) and is not claimed to be: it
  excludes exactly the case on which the strict rule fails, and the strict rule stays in the module and keeps
  that case in view. What it costs: this rule says nothing about a deposit whose source is the vault's assets
  account. VERIFIED: for every other source the inequality holds on the token accounts.
* `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets` and `..._vault_deposit_assets_exact`
  (accounting rules). Assumption: `vault_solvent`. `minted = effect.shares_to_user`,
  `assets_taken = effect.assets_to_vault`. `vault_deposit_assets`: VERIFIED. `vault_deposit_assets_exact`:
  VIOLATED, finding 2.
* Empty-vault clause, handler rules `rule_deposit_empty_vault_one_share_per_asset_process_deposit`,
  `..._process_deposit_exact`, `..._process_deposit_distinct_source` (one macro). Assumptions:
  `shares == 0` and `assets == 0` on the vault account (the clause's own hypothesis); the companion also
  assumes a distinct source, on the same terms as above. Assert both amounts are increases and
  `minted == assets_taken` on the token accounts. `process_deposit` strict: VIOLATED, only with the vault's
  assets account as the source (`prover limitation`); `process_deposit` with a distinct source: VERIFIED;
  `process_deposit_exact`: VERIFIED with nothing else assumed.
* Empty-vault clause, accounting rules `rule_deposit_empty_vault_one_share_per_asset_vault_deposit_assets`
  and `..._exact`: same hypothesis, `shares_to_user == assets_to_vault`. Both VERIFIED.

### deposit_shares_not_short_beyond_rounding

* `rule_deposit_shares_not_short_beyond_rounding_process_deposit` and `..._process_deposit_exact` (handler
  rules, one macro). Assumptions: `vault_solvent` and `shares_before > 0` ("with outstanding shares"), both the
  property's own hypotheses; nothing about the source account. `minted` is the increase of the token amount of
  accounts[6] (asserted to be an increase). Assert `(minted + 1) * assets_before > amount * shares_before` over
  `NativeInt` from `u64`s. Both VERIFIED: the property holds on the depositor's shares account, for both
  handlers, in one rule each. (For `process_deposit` it also holds when the source is the vault's assets
  account: the shares minted do not depend on the transfer.)
* `rule_deposit_shares_not_short_beyond_rounding_vault_deposit_assets` and `..._exact` (accounting rules), same
  two assumptions, on `shares_to_user`. Both VERIFIED.
* No zero divisor is on a successful path here: `assets >= shares > 0`.

### deposit_takes_what_was_agreed_and_mints_something

The property states no hypothesis on the vault, so none of its rules assumes solvency.

* `rule_deposit_takes_exactly_amount_process_deposit` (handler rule, nothing assumed, body unchanged from round
  1): the token amount of accounts[4] before equals the amount after plus `amount`. Implicit: accounts[4], [1]
  and [6] hold at least 165 bytes (read before the call, the last two only for the counterexample's log).
  VIOLATED, only with the vault's assets account as the source (`prover limitation`).
* `rule_deposit_token_movements_assets_process_deposit_distinct_source` (handler rule): assumes only that
  accounts[4] does not have the key of accounts[1] (not a fact about `process_deposit`; it excludes exactly
  finding 1's case, which `rule_deposit_takes_exactly_amount_process_deposit` keeps in view). Asserts: the
  depositor's assets account loses exactly `amount`; what it loses arrives in the vault's assets account; what
  arrives there is what the vault's recorded `assets` grow by. VERIFIED.
* `rule_deposit_exact_takes_at_most_amount_process_deposit_exact` (handler rule, nothing assumed): the token
  amount of accounts[4] falls by no more than `amount`. VERIFIED.
* `rule_deposit_token_movements_assets_from_user_process_deposit_exact` (handler rule, nothing assumed): the
  token amount of accounts[4] falls by at least 1, and by exactly the growth of the vault's recorded `assets`.
  VERIFIED. This is "decreases it by at least one asset".
* `rule_deposit_token_movements_assets_to_vault_process_deposit_exact` (handler rule, nothing assumed): the
  token amount of accounts[1] rises by exactly the growth of the vault's recorded `assets`. VERIFIED. (Not a
  clause of this property; it is the other half of the link the judge asked for, and with the previous rule
  it says the tokens the depositor loses are the tokens the vault's assets account gains.)
* `rule_deposit_token_movements_shares_process_deposit` and `..._process_deposit_exact` (handler rules, one
  macro, nothing assumed): the token amount of accounts[6] rises by at least 1, and by exactly the growth of
  the vault's recorded `shares`. The handler's own mint reads accounts[6] on every successful path, so the
  rule's read prunes nothing more. Both VERIFIED. This is "both mint at least one share to the depositor's
  shares account", for every source account; "a deposit that would mint zero shares does not succeed" is its
  success-implies reading.
* `rule_deposit_accounting_takes_amount_and_mints_vault_deposit_assets`,
  `rule_deposit_accounting_takes_and_mints_at_least_one_vault_deposit_assets_exact`,
  `rule_deposit_accounting_takes_at_most_amount_vault_deposit_assets_exact` (accounting rules, nothing assumed):
  `assets_to_vault == amount` / `>= 1` / `<= amount`, `shares_to_user >= 1`, and the vault's `shares` and
  `assets` grow by exactly those two amounts. All VERIFIED.

### deposit_can_succeed

Probes as `cvlr.md` describes under *Checking that a call can succeed*: the pre-state assumptions, the call
without `.unwrap()`, `cvlr_satisfy!(result.is_ok())`; beside each case a control with the same pre-state and
`cvlr_satisfy!(true)`. One control per case serves the probes of both handlers (both take the same eight
accounts and the pre-state does not depend on the handler).

* Handler probes `rule_probe_deposit_can_succeed_<case>_<handler>`, pre-state `well_formed_deposit::<CASE>`:
  `vault_solvent` (the property's hypothesis); `amount > 0` ("a positive amount"); accounts[4] does not have the
  key of accounts[1] (so that a witness is a deposit in which tokens move, not finding 1's self-transfer); and
  the case. "A depositor holding enough assets" is not assumed in the rule: the transfer stand-in assumes the
  source holds at least the amount, so every witness has it. All of these narrow an existence claim, the safe
  direction.
  * (a) `with_shares`: pinned to shares 2, recorded assets 3, amount 3 (a price other than one, so the witness
    goes through `mul_div_floor` with divisors 3 and 2, no zero divisor).
  * (b) `empty_vault`: shares 0, assets 0, any positive amount (the equal-price branch, no `muldiv`).
  * (c) `zero_shares_with_assets`: shares 0, assets > 0, any positive amount (not pinned: unreachability is
    claimed for all of them).
* Accounting probes `rule_probe_accounting_can_succeed_<case>_<op>`, pre-state
  `well_formed_accounting_deposit::<CASE>`: `vault_solvent`, `amount > 0`, the same case assumptions, on a
  nondet `Vault`. No summary, no stand-in and no external call is on their path.
* Verdicts (job 3): (a) and (b) reached for both handlers and both accounting functions; (c) unreachable for
  both handlers and both accounting functions; all six controls reached. Finding 3.
* **What a reached handler probe shows:** one successful execution in the model. Its path crosses the PDA
  stand-ins of `invariants/pda.rs` (each of the two derivations returns an arbitrary well-formed result, so the
  witness is a success for *some* derived address, not for the real one) and the token CPI stand-ins (which
  succeed without the Token program's owner, authority and mint checks). Both admit successes the deployed
  program need not have. The false success of round 1's build (a malformed derivation result reading as
  `Ok(())`) is excluded by the stand-in; consistent with that, the shares-link rules verify "every success
  credits at least one share token" with nothing assumed, and the handler probes of case (c) are unreachable.
  The accounting probes show the same cases succeeding with none of those on the path, but without account
  validation and token movement. Success is shown for some inputs, not all (in `partial`).

## Findings (expected failures)

### Finding 1: `process_deposit` accepts the vault's assets account as the depositor's assets account

Rule that states it: `rule_deposit_rejects_vault_assets_account_as_source_process_deposit`, `genuine issue`.
Rules that fail only as its consequence through the token model, `prover limitation`:
`rule_deposit_mints_at_most_proportional_shares_process_deposit`,
`rule_deposit_empty_vault_one_share_per_asset_process_deposit`,
`rule_deposit_takes_exactly_amount_process_deposit`. One root cause; the report should count it once.

* Code: in `processor/deposit.rs` the `require_ne!(vault_assets_account.as_ref().key, user_assets_account.key,
  SelfTransfer)` is commented out. `process_deposit_exact`, `process_deposit_with_fee`,
  `process_deposit_with_fee_exact` and `process_redeem_shares` have the guard.
* Counterexamples, job 3 (every one logs `source_is_vault_assets_account: 1`, and the trace goes through
  `DepositContext::load` / `validate`, "transferring assets from user", "minting shares"):
  * rejects rule: shares 8, assets 6, amount 4 → after the call shares 13, assets 10 (this rule assumes
    nothing, so the pre-state need not be solvent; round 1's counterexample was the solvent (7, 7)).
  * proportional rule: shares 2, assets 2, amount 3; vault token balance 3 before and after; depositor's share
    tokens 1 → 4: minted 3, assets_taken 0; the two "is an increase" assertions pass and the inequality fails.
  * empty-vault rule: shares 0, assets 0, amount 2; vault token balance 16372 before and after; share tokens
    27288 → 27290: minted 2, assets_taken 0. (Job 2: amount 3507, minted 3507, assets_taken 0.)
  * takes-exactly rule: shares 3, assets 4, amount 3; accounts[4] holds 9 before and after (a funded source, as
    the transfer stand-in now assumes); recorded shares 5 and assets 7 after; share tokens 6 → 8. The "same"
    account holds 9 through position 4 and 2^34 + 41 through position 1: the model's two copies. The violation
    does not depend on that: with one shared balance the self-transfer is still a no-op.
  No `Imprecision detected` line in any of them; the values are `u64`s within range.
* Pre-state: any vault the handler accepts. No preparation through other instructions is needed.
* Who acts: one caller. It signs as accounts[5]; `DepositContext` only requires that account to be a signer and
  compares its key with nothing, so it is not an authority the vault records. It chooses accounts[4] to be the
  vault's assets account (the key recorded in `Vault::vault_assets_account`, which the program could tell from
  any other account by the comparison it makes in the four sibling handlers) and accounts[6] to be its own
  shares token account.
* What the external program has to do: the effect (shares minted, recorded assets raised, nothing paid) needs
  the token transfer whose source and destination are both the vault's assets account to go through on the
  caller's authority. In the model it does: the stand-in `invariants/cpi.rs::spl_transfer_assets_from_user`
  assumes the source holds the amount and calls `cvlr_solana::token::spl_token_2022_transfer`, whose
  `spl_transfer` makes no owner or authority check and does nothing for equal keys (cvlr-solana 0.4.7,
  `src/token.rs`, "non-op if self-transfer"). In the shipped program `spl_transfer_assets_from_user` is an
  empty stub, so nothing checks either. The real SPL Token program does check: `process_transfer` runs
  `validate_owner` against the source account's owner or delegate before its self-transfer return
  (spl-token 4.0.3 `src/processor.rs`, lines 273 to 312: "to ensure self-transfers are fully
  validated"), so with a real CPI the caller would have to be the owner or a delegate of the vault's assets
  account (the comments name the PDA as its owner; the program itself never checks the token owner).
* Why the kinds differ. The missing comparison is a check on an account's identity against a key the vault
  records, which is the program's to make, and the attack-vector property's text is that check: the rejects
  rule is a `genuine issue`, and it is BOTH a guard the program lacks and an exploit that additionally needs
  the Token program to accept that transfer. The other three rules state effects on token accounts; their only
  counterexample needs the transfer the Token program refuses, so they are the model's (`prover limitation`),
  and with the guard restored they have no such counterexample. It must not be reported as "anyone can mint
  shares for free".
* What holds outside this case, each in one VERIFIED rule of job 3 with the source assumed distinct:
  `rule_deposit_mints_at_most_proportional_shares_process_deposit_distinct_source`,
  `rule_deposit_empty_vault_one_share_per_asset_process_deposit_distinct_source`,
  `rule_deposit_token_movements_assets_process_deposit_distinct_source`.

### Finding 2: `process_deposit_exact` rounds the assets it takes down

Rules: `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets_exact` (accounting rule) and
`rule_deposit_mints_at_most_proportional_shares_process_deposit_exact` (handler rule, token accounts). Kind:
`genuine issue` for both; one root cause.

* Code: `operations/vault_exact_deposit_operations.rs` computes
  `shares_to_user = convert_assets_to_shares(amount)` (floor) and then
  `assets_to_vault = convert_shares_to_assets(shares_to_user)`, also floor (`mul_div_floor`).
  `Vault::convert_shares_to_assets_ceil` exists in `state.rs` and is not used here.
* Counterexample on the accounting function (job 3; the same values as in round 1): shares 8, assets 9, amount
  14. `shares_to_user` = floor(14·8/9) = 12, `assets_to_vault` = floor(12·9/8) = 13. `12 · 9 = 108 > 13 · 8 =
  104`: the depositor gets 12 shares, worth 13.5 assets at the price before, for 13 assets. Afterwards the vault
  is (20, 22): the assets-per-share ratio fell from 1.125 to 1.1, which the README's "No dilution" section says
  must not happen.
* Counterexample on the token accounts through `crate::processor::process_deposit_exact` (job 3): shares 4,
  assets 6, amount 14, `source_is_vault_assets_account: 0`; the trace goes through `DepositContext::load` /
  `validate`, `vault_deposit_assets_exact`, "transferring assets from user", "minting shares"; vault token
  balance 1 → 14, depositor's share tokens 1 → 10: minted 9 = floor(14·4/6), assets_taken 13 = floor(9·6/4);
  `9 · 6 = 54 > 13 · 4 = 52`. (Job 1, the same rule: shares 3, assets 5, amount 2 → minted 1, assets_taken 1,
  `5 > 3`.) No zero divisor on any of these paths, no `Imprecision detected` line, every value a `u64` in
  range. The transfer and the mint in these traces are what an honest Token program does with the amounts the
  program passed; the model's missing checks play no part. In the token-level counterexample the vault's
  assets account holds 1 token while 6 are recorded (nothing in this unit ties the two); the rule reads only
  the increase of that balance, so the violation is the same from a balance of 6.
* Pre-states, solvent, reached with the program's instructions: (8, 9): `process_deposit(8)` on an empty vault
  gives (8, 8); one asset token arriving in the vault's assets account (a reward, or a plain transfer by
  anyone) followed by the permissionless `process_update_reward` gives (8, 9). (4, 6): `process_deposit(4)`,
  two tokens, `process_update_reward`. A share price other than one is the vault's normal state after any
  reward. **The step that books the reward goes through `spl_token_account_amount`**, which is a stub returning
  0 in the shipped source and a read of the token balance (the stand-in, what the stub's comment says it should
  do) in the verified build; with the shipped stub, `process_update_reward` never raises the recorded assets.
* Guards above the accounting function: `process_deposit_exact` runs `DepositContext::load` (key, signer,
  program-id and PDA checks) and the self-transfer guard, then calls `vault_deposit_assets_exact(&mut vault,
  amount)` on the vault in place with the caller's `amount`. None of those guards constrains shares, assets or
  amount; the handler-level rule now shows that directly.
* Who acts: any depositor, signing as accounts[5] for its own assets account, with an amount it chooses. No
  authority the vault records is involved; the accounts are the honest ones; the Token program does what its
  specification says (transfer 13, mint 9 or 12).
* Size, **by hand calculation with the program's formulas, not a prover result**: from (10, 19), ten calls of
  `process_deposit_exact(2)` each mint 1 share for 1 asset and reach (20, 29); redeeming those 10 shares pays
  floor(10·29/20) = 14, leaving (10, 15): 4 assets moved from the earlier holders to the depositor.

### Finding 3: a vault with zero shares and positive recorded assets accepts no deposit

Rules: `rule_probe_deposit_can_succeed_zero_shares_with_assets_process_deposit`,
`..._process_deposit_exact`, `rule_probe_accounting_can_succeed_zero_shares_with_assets_vault_deposit_assets`,
`..._vault_deposit_assets_exact`. Verdict VIOLATED = the `satisfy` is unreachable. Kind: `genuine issue`
(availability; not an attack on funds).

* Why no call succeeds: `convert_assets_to_shares` returns floor(amount·0/assets) = 0 for every amount, and
  `Vault::mint_shares` has `require_gt!(amt, 0)`. No counterexample trace exists for an unreachable `satisfy`
  (`cex` on job 3: "The Prover wrote no call trace for this instance").
* Not the model: the three handler controls and three accounting controls are reached; probes (a) and (b) on
  the same handlers, same harness, same PDA and token stand-ins are reached; and the accounting probes of case
  (c), which have no summary, stand-in or external call on their path, are unreachable as well. Whatever the
  PDA stand-ins return, the handler fails in the accounting function. Zero divisor: in case (c)
  `process_deposit_exact` computes `convert_shares_to_assets(0)` with divisor `shares` = 0, which is 0 in the
  verified build and `Err(MathOverflow)` natively; the native program fails there, the verified build fails at
  `mint_shares(0)` one step later. No success either way. `process_deposit` meets no zero divisor (it divides
  by `assets > 0`).
* Pre-state reached with the program's instructions: a vault with no shares outstanding (as created with zero
  shares, or after all shares were redeemed: redeeming every share pays out every recorded asset and leaves
  (0, 0)). Then (1) anyone sends at least one asset token to the vault's assets account with a plain token
  transfer, signing only for its own tokens; (2) anyone calls `process_update_reward`: `UpdateRewardContext`
  checks only that accounts[1] is the vault's recorded assets account, there is no signer, and
  `vault_update_reward` records the balance (`add_token(n)`), giving (0, n) with n > 0. **Step (2) reads the
  balance through `spl_token_account_amount`**: a stub returning 0 in the shipped source, a read of the token
  balance in the verified build (as the stub's comment says it should be); with the shipped stub the state is
  not reached this way.
* Who acts: any account holder, with no authority the vault records, at the cost of one token unit. Afterwards
  every `process_deposit` and `process_deposit_exact` by anyone fails. Only the slash admin can undo it
  (`process_slash` of the whole recorded amount returns the vault to (0, 0) and sends the tokens to an account
  it names), and steps (1)-(2) can be repeated.

## What the verdicts rest on, beyond the program's own code

* **Token CPI stand-ins** (`invariants/cpi.rs`, shared, on the cvlr-solana 0.4.7 token models). The program's
  CPI functions are empty stubs in the shipped source, so the model is the only definition of what a CPI does.
  The stand-ins move amounts and supply and make none of the Token program's checks (owner, authority and
  signer, mint match); a transfer between equal keys moves nothing; the transfer stand-in assumes the source
  holds at least the amount (also for equal keys, since the barrier), so an execution with an underfunded
  source is dropped, as the Token program refuses it. Every rule that reads a token amount reads what these
  stand-ins wrote, with the amount and the accounts the *program* passed: the token-level verdicts are about
  the program's wiring to the model (which amount goes to which account), and the Token program's own checks
  are in no verdict.
* **Distinct accounts have disjoint data.** The case "one account passed in two positions and written through
  one, read through the other" is not modelled; it appears only as equal keys.
* **PDA derivation**: the program's `create_vault_assets_account_address` and
  `create_vault_shares_mint_address` are the stand-ins of `invariants/pda.rs` (each call returns `Ok` of an
  arbitrary address or `Err(InvalidSeeds)`), an over-approximation of a fixed hash. No assertion of this module
  speaks about the derivation and none rests on which address is derived; the reached handler probes pass
  through it (above).
* **`mul_div_floor`** is the program's `math_certora` version. It differs from the native one only on a zero
  divisor (0 instead of `Err(MathOverflow)`). No successful execution of either accounting function crosses
  one: a zero `assets` divisor with `shares != assets` gives 0 shares, and a zero `shares` divisor is reached
  only with 0 shares to convert; both end in `mint_shares(0)`, which panics. So the verified build has no
  success the native build lacks, the assertion rules' verdicts are the same for the native build, and finding
  3 says what differs on the failing path.
* **`Nondet for Vault`** (shared) builds the vault by value. The accounting rules read `shares` and `assets`
  from that same local before and after the call (8-byte `PodU64` fields), so what the rule reads is what the
  function reads and writes.
* **`require*!` panics** in the verified build (`utils/guards.rs`): the success set is unchanged; every assert
  rule is "success implies" and none asserts `is_err()`.

## Summaries

None. `programs/vault/src/certora/summaries/deposits.txt` was not created.

## Functions the prover treated as external

Printed by `wait` for every job of this round, job 3 included:

* `alloc::rc::Rc<T,A>::drop_slow_0`, `alloc::rc::Rc<T,A>::drop_slow_1`
* `core::ptr::drop_in_place<certora_vault::loaders::utils::Signer>`
* `core::ptr::drop_in_place<solana_program::account_info::AccountInfo>`

All are destructors of the `AccountInfo` clones held by the handler's `DepositContext` (reference counts of
`lamports` and `data`). An external call writes nothing, so those counts are not decremented in the model. No
rule reads a count, and none of these functions writes account data or returns a value a rule uses. The
handler's `RefMut<Vault>` is released by analyzed code: the rules' post-state `try_borrow_data().unwrap()` in
`vault_of` would otherwise prune every path, and the vacuity checks of the VERIFIED handler rules passed (no
SANITY_FAILED) and the handler probes (a) and (b) are reached. The accounting rules call none of them.

## Jobs (round 2)

| # | kind | link | outcome |
|---|---|---|---|
| 1 | `--rule`, the 9 handler rules that are new or back | https://prover.certora.com/output/60724/05cf6e933f084b66af0a63005462697b?anonymousKey=8e69b7ef475a40b62853c84e55c4869001649a21 | FINISHED. 8 VERIFIED (`..._proportional_shares_process_deposit_distinct_source`, both `..._shares_not_short_beyond_rounding_process_*`, `rule_deposit_exact_takes_at_most_amount_process_deposit_exact`, `..._token_movements_shares_process_deposit_exact`, `..._token_movements_assets_process_deposit_distinct_source`, `..._assets_from_user_process_deposit_exact`, `..._assets_to_vault_process_deposit_exact`), 1 VIOLATED (`rule_deposit_mints_at_most_proportional_shares_process_deposit_exact`: shares 3, assets 5, amount 2, distinct source, minted 1, taken 1). |
| 2 | `--rule`, the 3 handler rules of the empty-vault clause | https://prover.certora.com/output/60724/b22245ec478c4d45ab6877edd97ac8d3?anonymousKey=2da1ba57df4c3f9abc97c7c169bf55302a2e701c | FINISHED. `..._process_deposit` VIOLATED (source is the vault's assets account, amount 3507, minted 3507, taken 0), `..._process_deposit_distinct_source` VERIFIED, `..._process_deposit_exact` VERIFIED. |
| 3 | full run, 44 rules (the module as handed over, sha256 above) | https://prover.certora.com/output/60724/edc3ca5aa423472ea23125333430db49?anonymousKey=6061db695f9c9d07d2d2d35b65d8b5d537a04c55 | FINISHED. 34 VERIFIED, 10 VIOLATED, 0 TIMEOUT. Same verdict as jobs 1 and 2 for each of their 12 rules. |

Used in round 2: **3 jobs of 8 and 15 prover minutes of 480**, as counted by `prover-cli --budget` (the
component's total went from 6 jobs / 110 min to 9 jobs / 125 min; per job about 6, 2 and 7). One full run
(job 3), which is the last job. No `--unsat-core` job was needed (no rule was SANITY_FAILED). No rule timed
out in any round-2 job, so no timeout lever was used; no property used more than a quarter of the allowance.
The counterexamples of the six VIOLATED assert rules of job 3 were read with `cex` (values above), and so
were two of its four unreachable probes (no call trace, as expected).

History only, not evidence for this round: the round-1 jobs (c80b3895, e48a5ab9, 2c9780e0, 1b545cfa, e28b5f6a,
619dcd46) ran on the 16-account array and the old PDA summary under a 25-minute limit; the rules that timed out
there (`rule_deposit_mints_at_most_proportional_shares_process_deposit_exact`,
`rule_deposit_exact_takes_at_most_amount_process_deposit_exact`, the combined token-movement rules,
`rule_deposit_token_movements_assets_process_deposit_exact`) all have a verdict in job 3, the last one as its
two halves.

## Rebuttals to the round-1 judge

None. Every blocking item and every "regardless" item was carried out as written.

One point of interpretation, not a rebuttal: the round-2 brief says "No `prover limitation` entry for a rule
that has a verdict", and the judge's blocking item 3 (and the brief's "Handling results" (3)) say to mark a rule
whose only counterexample is the model's as `prover limitation`. I followed the judge and "Handling results":
the three `prover limitation` entries are VIOLATED rules whose counterexample needs a transfer the Token
program refuses. I read the first sentence as being about rules without a verdict (timeouts), of which there
are none.

## Notes for the report (carried from the round-1 judge)

* Findings 1, 2 and 3 each have a counterpart in the protocol unit (`rule_assets_backed_process_deposit` and
  `rule_assets_track_tokens_process_deposit`; `rule_share_price_never_decreases_vault_deposit_assets_exact`;
  `rule_no_assets_without_shares_process_update_reward`). The report should count each root cause once.
* Finding 1 must be reported with what the exploit requires: the handler lacks its own guard, and free shares
  additionally need the Token program to accept a transfer from the vault's assets account on the caller's
  authority. It must not be reported as "anyone can mint shares for free".
* Finding 2 was shown in round 1 only on `crate::operations::vault_deposit_assets_exact`. The handler rule the
  judge asked for now has a verdict: it is VIOLATED on the token accounts (job 3), so finding 2 is shown
  through `crate::processor::process_deposit_exact` as well. The profit figure (4 assets from (10, 19)) is a
  hand calculation.
* Finding 3 is an availability finding. Its pre-state and finding 2's are reached through the intended
  behaviour of `spl_token_account_amount`, which the shipped source stubs out.
* All token-level verdicts are about the program's wiring to the cvlr-solana token models. The shipped token
  CPIs are empty stubs, so the model is the only definition of what a CPI does; the Token program's owner,
  authority and mint checks are in no verdict.
* `vault_solvent` has no base case. Every rule that assumes it is conditional on the vault having been created
  solvent, outside the program.
* A handler-level witness of `deposit_can_succeed` is a success in the model, for some derived PDA address and
  with unchecked token CPIs. The accounting-level witnesses are free of both and leave out account validation
  and token movement.

## Requests for the barrier

1. **An authority check in the transfer stand-in** (`invariants/cpi.rs::spl_transfer_assets_from_user`), if
   the run wants the three `prover limitation` rules to speak about the deployed program: the Token program
   refuses a transfer whose authority is neither the source's owner nor its delegate, also for a self-transfer.
   A stand-in that assumed "the authority's key is the source token account's owner field" (the delegate case
   left out, and said so) would remove the self-transfer counterexample from
   `rule_deposit_mints_at_most_proportional_shares_process_deposit`,
   `rule_deposit_empty_vault_one_share_per_asset_process_deposit` and
   `rule_deposit_takes_exactly_amount_process_deposit` unless the caller owns the vault's assets account, and
   would leave `rule_deposit_rejects_vault_assets_account_as_source_process_deposit` VIOLATED (the handler
   still lacks the guard). It is a change to shared code under every unit, so it is the barrier's to decide;
   the protocol unit asked for the same in round 1. Not needed for any verdict recorded here.
2. **No new shared invariant is needed.** The only pre-state assumption beyond the properties' own text is
   `vault_solvent`; the distinct-source assumption of the three companion rules is declared as a narrowing of
   those rules, not as a fact about the program.


## Orchestrator note (barrier after round 2)

After this module's round-2 full run (https://prover.certora.com/output/60724/edc3ca5aa423472ea23125333430db49?anonymousKey=6061db695f9c9d07d2d2d35b65d8b5d537a04c55) and its judge's ACCEPT, the barrier changed one shared
file: `invariants/pda.rs` now returns only `Ok(arbitrary address)` (see its header and the last
entry of `certora/analysis/source_edits.json`). The module itself is unchanged. It was re-run in
full against the new shared code:

https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2

FINISHED; every rule has the same verdict as in the round-2 full run (compared rule by rule:
44 rules, no difference). `status.json` records this job as `last_full_job`. Where the
text above says a witness or a check "crosses the PDA stand-in", read the stand-in as it is now:
it returns an arbitrary address and never fails.
