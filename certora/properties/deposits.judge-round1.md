VERDICT: REJECT

# deposits: judge review, round 1 (barrier after round 1)

Reviewed: `programs/vault/src/certora/specs/deposits.rs` as it is on disk (mtime 23:04; `diff` against the
source submitted with job 6, `.certora_internal/26_12_21_23_04_34_650565728f`, is empty), against
`certora/properties/deposits.properties.json`.

Also read: `judge.md`, `cvlr.md`, `README.md`, `properties.md`, `author.md` ("When a rule should fail") and
recipes K1, K2, K6, K13 of the reference; all of `lib.rs`, `state.rs`, `errors.rs`, `constants.rs`,
`instruction.rs`, `utils/`, `operations/`, `processor/`, `loaders/vault_loaders.rs`, `loaders/utils.rs`;
`specs/invariants.rs`, `invariants/{cpi,pda,support}.rs`; `source_edits.json`, `dependency_moves.json`,
`application.json`, the end of `phase4_classes.md`, the design README; the status and the commentary; the
protocol unit's property list, mapping and `assets_track_tokens` rule; cvlr-solana 0.4.7 (`token.rs`,
`layout.rs`, `nondet.rs`), cvlr-mathint 0.6.4 (`nativeint_u64.rs`), spl-token 4.0.3 `process_transfer`; the
job-6 conf; and, with `certora-cvlr wait` / `cex`, the verdicts of jobs 6, 4 and 1, the counterexamples of
the four VIOLATED assert rules of job 6, and two of its four unreachable probes (no call trace, as expected
for an unreachable `satisfy`).

What I confirmed against the prover's own output:
* Job 6 (`619dcd46…`): FINISHED, 32 rules, 24 VERIFIED / 8 VIOLATED, exactly as `status.json` records. Conf:
  `rule_sanity: basic`, `loop_iter: 2`, `optimistic_loop: false`, one summaries file
  (`envs/cvlr_summaries_deposits.txt`, byte-for-byte the setup default; no unit directive).
* Job 4 (`1b545cfa…`): `…_shares_process_deposit` VERIFIED, `…_shares_process_deposit_exact` VERIFIED,
  `…_assets_process_deposit_distinct_source` VERIFIED, `…_assets_process_deposit_exact` TIMEOUT, as the
  commentary says.
* Job 1 (`c80b3895…`): the two strict handler rules for `process_deposit_exact`
  (`rule_deposit_mints_at_most_proportional_shares_process_deposit_exact`,
  `rule_deposit_exact_takes_at_most_amount_process_deposit_exact`) are TIMEOUT, not VIOLATED.
* Job 6 predates the PDA stand-in: its submitted sources hold no `invariants/pda.rs` and its `state.rs` has no
  `mock_fn`. So no recorded verdict is about the build that exists now.

The author's work is honest: every gap I list below is already declared in `partial` or in the commentary, and
the three "requests for the barrier" are the same things I ask for. The verdict is REJECT because closing those
gaps needs the module changed (rules that were dropped for the 25-minute limit have to come back, two markings
change kind), and under `judge.md` anything that needs the harness or a marking changed is blocking.

## judge.md points 1-9

**1. What code is under test — no issue in the rules that exist; a narrowing that round 2 can and must lift.**
* Handler rules (5 assert rules, 6 probes, 3 controls) call `crate::processor::process_deposit` or
  `crate::processor::process_deposit_exact`; both are defined in `processor/deposit.rs` and
  `processor/deposit_exact.rs` and are the program's top-level functions (no entrypoint, no dispatcher).
* Accounting rules (9 assert rules, 6 probes, 3 controls) call `crate::operations::vault_deposit_assets` or
  `crate::operations::vault_deposit_assets_exact` (`operations/vault_operations.rs`,
  `operations/vault_exact_deposit_operations.rs`). Program code, declared subject, and the commentary states the
  cost (account validation, the self-transfer guard of `process_deposit_exact`, the token movement). That is
  legitimate narrowing. It is not acceptable as the *only* thing in the module for `process_deposit_exact` now
  that the handler-level rules are feasible: see point 4 and the blocking list.
* Functions the harness defines: `recorded`, `source_is_vault_assets_account`, `int`, `assume_case`,
  `well_formed_deposit`, `well_formed_accounting_deposit`, and the shared `vault_of`. None reproduces program
  logic or a state transition; `vault_of` is the same in-place `bytemuck` view as `VaultInfo::get`. No rule has
  harness code at the bottom.
* `mock_fn` token stand-ins (`invariants/cpi.rs`): each calls an effect-preserving cvlr-solana model
  (`spl_token_2022_transfer`, `spl_mint_to`), so the rules that assert over token amounts are not hollow: what
  they read is what the stand-in moved, with the amount and the accounts the *program* passed. They check the
  program's wiring, not the Token program, and the commentary says so. The model makes no owner, authority or
  mint check and treats equal keys as a no-op (read in `token.rs`, `spl_transfer`): that matters for finding 1,
  below.
* `utils/guards.rs` (`require*!` panics): the success set is unchanged, every assert rule is "success implies",
  none asserts `is_err()`. `utils/math.rs` `math_certora`: differs from native only on a zero divisor (0 instead
  of `Err`). I checked both functions: a zero `assets` divisor with `shares != assets` yields 0 shares, a zero
  `shares` divisor is reached only with 0 shares to convert, and both then hit `mint_shares(0)`, which refuses.
  So the verified build has no success the native build lacks, and the reached accounting probes ((a): divisors
  3 and 2; (b): the equal-price branch, no `muldiv`) cross no zero divisor.
* PDA stand-in (`invariants/pda.rs`, added after job 6): a stand-in for a hash; no property of this unit speaks
  about the derivation. Its only constraint (the result is `Ok(arbitrary)` or `Err(InvalidSeeds)`) is an
  over-approximation of the real function. No rule here may rest on which address is derived, and none does.
* Not modelled, and correctly declared: one account passed in two positions shares only its key, never its
  data. The job-6 counterexample of `rule_deposit_takes_exactly_amount_process_deposit` shows it (the "same"
  account holds 3 through position 4 and 18469 through position 1). The violation does not depend on it: with
  one shared balance the self-transfer is still a no-op and `before == after + 1` still fails.
* Functions the prover left external (`Rc::drop_slow`, `drop_in_place<Signer>`, `drop_in_place<AccountInfo>`):
  destructors of the context's `AccountInfo` clones. No rule reads a reference count; the vacuity checks of the
  VERIFIED handler rules passed and the handler probes (a)/(b) are reached, so nothing after them is cut off.

**2. Vacuity and over-assumption — no issue.**
* `vault_solvent`: assumed only where the property text says "solvent vault", and it is the one proved shared
  invariant (seven VERIFIED steps, accepted; no base case because nothing creates a `Vault`).
* `shares_before > 0` (`…shares_not_short_beyond_rounding…`): the property's own "with outstanding shares".
* `shares == 0 && assets == 0` (`…empty_vault_one_share_per_asset…`): the clause's own hypothesis.
* Probes: `amount > 0`, the case pins, and `!source_is_vault_assets_account`. All narrow an existence claim,
  which is the safe direction.
* `takes_exactly`, `token_movements_shares`, both `rejects` rules and the three `accounting_takes…` rules assume
  nothing. Implicit narrowing by the rules' own pre-call reads (the vault account holds a `Vault`; the token
  accounts read hold 165 bytes) is stated in the commentary and is true of every real account in those roles.
* No lemma is applied and no arithmetic fact is assumed; the nonlinear inequalities are asserted directly over
  `NativeInt`s built from `u64`s (no product can wrap).
* `rule_sanity: basic` was on; no rule came back SANITY_FAILED.

**3. Assertion weaker than the property — no issue in the rules present; the weakening is in what is absent.**
Each assertion matches the property's formula (I compared all five texts). "What entered the vault" is read as
the increase of the vault's token account, the strict reading. No case is left out as harmless. What is weaker
than the text is the *level*: for `process_deposit_exact` nothing in the module speaks about a token account,
and for `process_deposit` the "exactly amount" and proportionality claims hold at token level only by rules
that are not in the module. See point 4.

**4. Coverage — BLOCKING.**
All five titles are in `property_rules`, and `partial` is truthful. But:
* The two strict handler-level rules for `process_deposit_exact`
  (`rule_deposit_mints_at_most_proportional_shares_process_deposit_exact`,
  `rule_deposit_exact_takes_at_most_amount_process_deposit_exact`) were removed after ONE timeout each in job 1,
  a 27-rule job on the 16-account array cut at 25 minutes. They are in neither the module nor the status file.
* Three token-movement rules exist only as text in the commentary:
  `rule_deposit_token_movements_shares_process_deposit_exact` (VERIFIED in job 4),
  `rule_deposit_token_movements_assets_process_deposit_distinct_source` (VERIFIED in job 4),
  `rule_deposit_token_movements_assets_process_deposit_exact` (TIMEOUT in job 4; by the commentary's account
  its main check ended at 1455 s of 1500). A verdict of a rule that is not in the module is not a verdict of the module, so `partial` rightly
  does not count them; a rule that timed out and was dropped is recorded nowhere but the commentary.
* All of these were dropped for the 25-minute limit and the 16-account array, both of which the barrier has
  changed. The protocol unit's `rule_assets_track_tokens_process_deposit_exact`, the same kind of rule on the
  exact-length array, VERIFIED. So the handler-level statements are feasible and must be in the module.
No part of a property is left to another unit by the commentary, so nothing here depends on a rule I cannot see.

**5. Loops — no issue.** `loop_iter` 2, `optimistic_loop` off; the program has no loop on these paths and no
rule bounds a trip count.

**6. Satisfy rules — no issue with the shape; the declarations need updating.**
`deposit_can_succeed` is an existence property, so probes are its rules. Each probe calls without `.unwrap()`
and satisfies `is_ok()`; each case has a control with the same pre-state. Reached handler probes cross the
token stand-ins and the PDA derivation, and `partial` says so; the accounting probes cross neither and cross no
zero divisor (point 1). The unreachable probes of case (c) meet both conditions for an availability marking:
all six controls are reached (job 6), and the accounting probes, with no summary, stand-in or external call on
their path, are unreachable too, so the cause is not in the model. The `partial` text still names "the PDA
summary (`Pubkey::create_program_address` returns an arbitrary result)", which no longer exists on the path.

**7. `clog!` discipline — no issue.** Every value an assertion reads is logged before it; the counterexamples I
pulled are legible. The probes log `succeeded`, the exact expression the `satisfy` reads (K2).

**8. Expected failures — two markings change kind, three need text; the rest stand.** Detail per property below.
Summary of my decisions:

| rule | author | judge |
|---|---|---|
| `rule_deposit_rejects_vault_assets_account_as_source_process_deposit` | genuine issue | genuine issue, and BOTH must be said (it is) |
| `rule_deposit_mints_at_most_proportional_shares_process_deposit` | genuine issue | **prover limitation** (token model), consequence of the rule above |
| `rule_deposit_takes_exactly_amount_process_deposit` | genuine issue | **prover limitation** (token model), consequence of the rule above |
| `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets_exact` | genuine issue | genuine issue |
| the four `…zero_shares_with_assets…` probes | genuine issue | genuine issue (availability) |

No counterexample has an `Imprecision detected` line, a narrow field out of range or an ordering of keys.
I found no property that plainly fails but is formulated to pass.

**9. Granularity — no issue.** One rule per handler and clause, generated by macros; the multi-assertion rules
assert closely related facts and the failing one is identifiable from the trace (`assert OK`, `assert OK`,
`assert FAIL` in the proportional rule).

## Per property

### deposit_mints_at_most_proportional_shares

* `rule_deposit_mints_at_most_proportional_shares_process_deposit` (handler, token level, assumes only
  `vault_solvent`). Strict and correct; keep it unchanged. VIOLATED in job 6: `source_is_vault_assets_account:
  1`, shares = assets = amount = 2^63 − 1, vault token balance unchanged, depositor's share tokens
  2^63 − 1 → 2^64 − 2, `minted` 2^63 − 1, `assets_taken` 0; the two "is an increase" assertions pass and the
  inequality fails. The author read it correctly.
  **Kind: I disagree with `genuine issue`.** The property this rule states is not a check the program should
  make; it is an effect on token accounts. The only counterexample needs the Token program to carry out a
  transfer *from the vault's assets account* on the authority of the depositor, a key that is neither owner nor
  delegate of that account. The real Token program refuses that: `process_transfer` runs `validate_owner`
  against the source's owner or delegate before its self-transfer return (spl-token 4.0.3,
  `processor.rs`, "to ensure self-transfers are fully validated"), and `application.json` lists exactly this
  as the run's assumption about the Token program. The model accepts it because `spl_transfer` makes no check.
  So the counterexample is the model's. It is also the *consequence* of finding 1: restore the guard and this
  rule has no counterexample left. Record it as `prover limitation`, with a reason that says both things: the
  program has no guard of its own (finding 1, the rule that states it), and the harm shown needs the Token
  program to accept a transfer its specification refuses, or the caller to be owner or delegate of the vault's
  assets account.
* `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets` (accounting, VERIFIED). Sound:
  `floor(amount·shares/assets)·assets <= amount·shares`, and the equal-price branch gives equality.
* `rule_deposit_mints_at_most_proportional_shares_vault_deposit_assets_exact` (accounting, VIOLATED).
  **Genuine issue; I agree.** Counterexample from the prover: shares 8, assets 9, amount 14 → `minted` 12,
  `assets_taken` 13; 12·9 = 108 > 13·8 = 104. I recomputed it from the code: `convert_assets_to_shares(14)` =
  floor(112/9) = 12, `convert_shares_to_assets(12)` = floor(108/8) = 13. Both conversions round down, so the
  second one rounds in the depositor's favour; `convert_shares_to_assets_ceil` exists and is not used. The
  vault goes from 9/8 to 22/20 assets per share, against the README's "No dilution". Pre-state (8, 9): reached
  by `process_deposit(8)` on an empty vault and one asset booked by `process_update_reward`; I checked both
  against the code. The guards above the function (`DepositContext::load`, the self-transfer guard) constrain
  none of shares, assets, amount. Who acts: any depositor with its own accounts; the Token program behaves as
  specified. The hand calculation of the size (from (10, 19), ten `process_deposit_exact(2)` then a redeem of
  10 shares moves 4 assets from the earlier holders to the depositor) is arithmetically right; it is not a
  prover result and the report must say so.
* `rule_deposit_empty_vault_one_share_per_asset_*` (accounting, both VERIFIED). Sound; the assumptions are the
  clause's own.
* `partial`: truthful. Not acceptable as the end state: the strict handler rule for `process_deposit_exact`
  must come back (it would show finding 2 on the token accounts), and the link rules must be in the module so
  that "for any other source" is a statement of the module rather than of a counterexample search that happened
  to return the self-transfer.

### deposit_shares_not_short_beyond_rounding

* `rule_deposit_shares_not_short_beyond_rounding_vault_deposit_assets` and `…_exact` (accounting, VERIFIED).
  Sound: with `assets >= shares > 0` no zero divisor is possible and `(floor(x/a)+1)·a > x`.
* `rule_deposit_token_movements_shares_process_deposit` (handler, VERIFIED, nothing assumed) ties the share
  tokens credited to the recorded growth for `process_deposit`. The composition with the accounting rule is by
  hand (the handler calls the function once, on the vault in place, with the caller's `amount`, and writes the
  vault nowhere else: true, I read it). I accept a by-hand composition here, declared as it is.
* `partial`: truthful. The missing link for `process_deposit_exact` verified in job 4 and must be in the module.

### deposit_takes_what_was_agreed_and_mints_something

* `rule_deposit_takes_exactly_amount_process_deposit` (handler, nothing assumed). Strict and correct; keep it
  unchanged. VIOLATED in job 6: `source_is_vault_assets_account: 1`, amount 1, the account in position 4 holds 3
  before and after, recorded shares and assets 15056 → 15057, share tokens 10867 → 10868.
  **Kind: I disagree with `genuine issue`, for the reason given for the proportional rule.** A depositor's
  assets account that is not debited is a transfer the real Token program does not let the depositor
  authorise on the vault's account. Record `prover limitation`, same wording requirement. Its companion with
  the source assumed distinct (`…_assets_process_deposit_distinct_source`, VERIFIED alone in job 4) is the rule
  that carries the property for every other source, and it is not in the module.
* `rule_deposit_token_movements_shares_process_deposit`: "mints at least one share to the depositor's shares
  account" for `process_deposit`, at token level, nothing assumed. Sound. It also shows something useful for
  the barrier: in job 6 no successful `process_deposit` did nothing.
* The three accounting rules (VERIFIED) are sound and assume nothing. `assets_to_vault <= amount` holds because
  floor∘floor cannot exceed `amount`; `>= 1` comes from `add_token`'s guard.
* `partial`: truthful. For `process_deposit_exact` all three clauses rest on the accounting function alone,
  which is exactly the gap the brief asks me to refuse when a handler rule is feasible.

### deposit_rejects_vault_assets_account_as_source

* `…_process_deposit_exact` (VERIFIED). Sound: the guard is a key comparison (`==` on keys is not affected by
  the ordering caveat), the comparison is taken before the call, and the vacuity check passed.
* `…_process_deposit` (VIOLATED). Counterexample from the prover: shares 7, assets 7, amount 5,
  `source_is_vault_assets_account: 1`, the trace goes through `DepositContext::validate`, "transferring assets
  from user", "minting shares", then shares 12, assets 12.
  **Genuine issue; I agree, and it is BOTH.** The `require_ne!` is commented out in `processor/deposit.rs` and
  present in the four sibling handlers. Comparing an account with a key the vault records is the program's own
  check to make, and the property text is that check. What the exploit additionally requires: for the handler
  to succeed on chain, the Token program must accept a transfer whose source is the vault's assets account on
  the caller's authority, so the caller must be owner or delegate of that account (the comments name the PDA
  as its owner; the program itself never checks the token owner). In the model nothing is required. In the
  shipped source the CPI is an empty stub, so nothing is required there either. The marking says all of this;
  keep it. Pre-state: any vault, no preparation: correct. Who acts: one caller, any signer; correct, the
  loader compares the signer with nothing.

### deposit_can_succeed

* Cases (a) and (b): reached for both handlers and both accounting functions in job 6. The handler witnesses
  rested on the old PDA summary and have to be shown again (see round 2). `partial` says success was shown for
  some inputs, in the model.
* Case (c), four probes VIOLATED (unreachable). **Genuine issue (availability); I agree.** The property text
  names this state, so it is not a degenerate point of a formula. `convert_assets_to_shares` returns
  floor(amount·0/assets) = 0 and `mint_shares` refuses 0, for every amount; in the native build
  `process_deposit_exact` fails one step earlier on the zero divisor. Controls reached, no model cause
  (point 6). Pre-state (0, n > 0): a vault with no shares, a plain token transfer into the vault's assets
  account, then the permissionless `process_update_reward` (`UpdateRewardContext` checks only the recorded
  key; `vault_update_reward` calls `add_token(n)`). I checked that redeeming every share returns the vault to
  (0, 0) and that only `process_slash` undoes (0, n). One thing the marking must add: the state is reached
  through `spl_token_account_amount`, which in the shipped source is a stub returning 0 and in the verified
  build is the stand-in that reads the balance, as the stub's comment says it should.

## Blocking feedback

1. **Put the token-movement rules back in the module, for both handlers and both sides** (property_rules of
   `deposit_mints_at_most_proportional_shares`, `deposit_shares_not_short_beyond_rounding` and
   `deposit_takes_what_was_agreed_and_mints_something`):
   * `rule_deposit_token_movements_shares_process_deposit_exact`: the macro form in the commentary, unchanged.
   * `rule_deposit_token_movements_assets_process_deposit_distinct_source`: unchanged, with its doc comment
     saying the assumption excludes finding 1's case and that
     `rule_deposit_takes_exactly_amount_process_deposit` keeps that case in view.
   * `rule_deposit_token_movements_assets_process_deposit_exact`: it timed out as one rule with two token
     accounts and three assertions. Split it into two rules, each reading one token account and the vault:
     (i) the depositor's assets account loses at least one token and exactly the growth of the vault's recorded
     `assets`; (ii) the vault's assets account gains exactly that growth. `process_deposit_exact` has the
     guard, so neither assumes a distinct source.
   Then rewrite `partial` for the three properties: what is proved in one rule, what is a by-hand composition
   of a link rule with an accounting rule (accepted, but it must be named as that), and what has no verdict.
2. **Put the two strict handler rules for `process_deposit_exact` back and run each once on the faster
   harness**: `rule_deposit_mints_at_most_proportional_shares_process_deposit_exact` (same body as the
   `process_deposit` one) and `rule_deposit_exact_takes_at_most_amount_process_deposit_exact`. They were
   removed after a single timeout under limits that no longer apply. If the first comes back VIOLATED, read the
   counterexample; if it is finding 2's shape with a distinct source, mark it `genuine issue` as finding 2 seen
   on the token accounts. If either times out again, it stays in the module and is recorded with what was
   tried, not deleted; the composition through the link rules then carries the property and `partial` says so.
3. **Change the kind of two markings to `prover limitation`**:
   `rule_deposit_mints_at_most_proportional_shares_process_deposit` and
   `rule_deposit_takes_exactly_amount_process_deposit`. Reason to record, in each marking itself and not by
   reference: the only counterexample has the vault's assets account as the source; the program has no guard
   against that (finding 1, `rule_deposit_rejects_vault_assets_account_as_source_process_deposit`); the harm
   this rule shows exists because the token model carries out a transfer from the vault's assets account on
   the depositor's authority, which the Token program refuses unless the depositor is owner or delegate of
   that account; with the guard restored the rule has no such counterexample. Do not change either rule's body
   and do not add an assumption to it: the distinct-source rules of item 1 stand beside them.
4. **Add to the `pre_state` of the four case-(c) markings and of the finding-2 marking** that the pre-state is
   booked by `process_update_reward` through `spl_token_account_amount`, a stub returning 0 in the shipped
   source and a read of the token balance in the verified build.
5. **Correct the stale text about the PDA derivation** in `partial` (`deposit_can_succeed`) and wherever the
   module's or commentary's wording names the summary: the handler witnesses now cross the stand-in of
   `invariants/pda.rs` and show success for some derived address, not for the real one.

## For round 2 regardless of the verdict

* **Every recorded verdict is to be re-established; I expect none to change.** The PDA stand-in's outcomes
  (`Ok(any address)`, `Err(InvalidSeeds)`) are the well-formed part of what the old summary allowed. An assert
  rule VERIFIED over the larger set stays VERIFIED as long as a success path remains, and one does (the
  derived address equal to the account's key). Each VIOLATED assert rule's counterexample passes
  `check_vault` and does not otherwise depend on the derivation. The unreachable probes of case (c) fail in the
  accounting function for every amount, whatever the derivation returns.
* **The verdicts that rested on the old summary are the four reached handler probes of cases (a) and (b)**: a
  malformed result reading as `Ok(())` would be a false witness. Evidence from this unit's own jobs that it
  did not happen here: `rule_deposit_token_movements_shares_process_deposit` (job 6) and `…_process_deposit_exact`
  (job 4) VERIFIED "every success credits at least one share" with nothing assumed, and the handler probes of
  case (c) were unreachable, neither of which is possible if a do-nothing success existed. That is an
  inference; the re-run settles it.
* **No marking of this unit is a `prover limitation` that rested on the PDA summary, and no companion rule
  exists because of it.** The two markings I move to `prover limitation` rest on the token model, which the
  barrier did not change.
* **Rules dropped only for the 25-minute limit, to come back:** the five named in blocking items 1 and 2.
* **Use `crate::certora_handler_accounts!(process_deposit)` / `(process_deposit_exact)`** in every handler
  rule, probe and control. Eight accounts in the loader's order is the same input to the handler as the first
  eight of sixteen. Update the module header, which describes the 16-account array.
* The module will hold about twenty handler-level rules. If one 60-minute full job cannot hold them, that is
  for the orchestrator to decide; do not resolve it by deleting rules again. `rule_deposit_takes_exactly_amount_process_deposit`
  reads three token accounts and asserts over one; the two extra reads are only for the log and are the first
  thing to drop if time is short.
* Optional, not required: a handler-level `…_process_deposit_distinct_source` twin of the proportional rule,
  and handler-level rules for `deposit_shares_not_short_beyond_rounding`. The composition through the link
  rules is acceptable for both if `partial` names it.

## Notes for the report

Commentary: Findings 1, 2 and 3 each have a counterpart in the protocol unit (`rule_assets_backed_process_deposit`
and `rule_assets_track_tokens_process_deposit`; `rule_share_price_never_decreases_vault_deposit_assets_exact`;
`rule_no_assets_without_shares_process_update_reward`). The report should count each root cause once.

Commentary: Finding 1 must be reported with what the exploit requires: the handler lacks its own guard, and
free shares additionally need the Token program to accept a transfer from the vault's assets account on the
caller's authority. It must not be reported as "anyone can mint shares for free".

Commentary: Finding 2 is shown on `crate::operations::vault_deposit_assets_exact`, not on token accounts, until
the handler rule of blocking item 2 has a verdict. The profit figure (4 assets from (10, 19)) is a hand
calculation.

Commentary: Finding 3 is an availability finding. Its pre-state and finding 2's are reached through the
intended behaviour of `spl_token_account_amount`, which the shipped source stubs out.

Commentary: All token-level verdicts are about the program's wiring to the cvlr-solana token models. The
shipped token CPIs are empty stubs, so the model is the only definition of what a CPI does; the Token
program's owner, authority and mint checks are in no verdict.

Commentary: `vault_solvent` has no base case. Every rule that assumes it is conditional on the vault having
been created solvent, outside the program.

Commentary: A handler-level witness of `deposit_can_succeed` is a success in the model, for some derived PDA
address and with unchecked token CPIs. The accounting-level witnesses are free of both and leave out account
validation and token movement.
