VERDICT: ACCEPT

# fee_deposits: judge review, round 2

This ACCEPT is conditional on one thing I could not see finished: the orchestrator's full re-run of
the unchanged module against the changed shared file `invariants/pda.rs` (job `7d61be6c…`) must
return, for each of the 47 rules, the verdict recorded for job `9e22bf1f…`. I read that re-run
twice (at the start and at the end of this review, 04:16 UTC): **RUNNING** both times, no verdict
printed. Nothing below is evidence about it.

Reviewed: `programs/vault/src/certora/specs/fee_deposits.rs` as on disk, sha256
`46b10168d77090b34e6a9360c51582444842878500b5abebc4a97b682d4573b2` (the value the commentary
records), against `certora/properties/fee_deposits.properties.json`.

Read in full: the brief; `judge.md`, `cvlr.md`, the reference `README.md`, `author.md` "When a rule
should fail"; the module; the status file; the commentary; the round-1 verdict; the round-2
generator brief; `lib.rs`, `state.rs`, `errors.rs`, `constants.rs`, `instruction.rs`, `utils/`,
`operations/`, `processor/` (incl. the unbuilt `collect_fee.rs`), `loaders/`;
`specs/invariants.rs`, `invariants/{cpi,pda,support}.rs`; `source_edits.json`,
`dependency_moves.json`; the `fee_deposits` component of `application.json`; the README's property
sections; cvlr-solana 0.4.7 `token.rs`; cvlr-mathint 0.6.4 `muldiv`.

## What I checked at the prover, not in the commentary

* `certora-cvlr wait` on the recorded last full job `9e22bf1f…`: **FINISHED**, 47 rules,
  32 VERIFIED, 15 VIOLATED, no TIMEOUT, no SANITY_FAILED.
* The job's rule list equals the module's: I extracted the 47 rule names from the module (the
  `pub fn rule_*` and the first argument of every macro invocation) and compared them with the
  job's list: no rule in one and not the other. Every printed verdict equals
  `status.json`'s `last_full_job.verdicts`. Every rule is mapped in `property_rules`, none twice,
  none mapped that does not exist. The 15 VIOLATED rules are exactly the 15 keys of
  `expected_failures`.
* The job ran the module on disk: the copy in the job's sources
  (`.certora_internal/26_12_22_03_10_53_…/.certora_sources/…/fee_deposits.rs`) has the same
  sha256. Its program sources equal the tree's except `invariants/pda.rs` (the change the
  orchestrator's re-run is for); `cpi.rs` and `support.rs` are identical.
* Job conf: `rule_sanity: basic`, `loop_iter: 2`, no `optimistic_loop`, only the setup's default
  summaries file (no unit summary file exists). Matches `settings`.
* All 15 counterexamples read with `certora-cvlr cex` and recomputed by hand from the source. Each
  shows the values the marking quotes, each is what the code computes, none has an
  `Imprecision detected` line, none goes through a zero divisor (each has `shares == assets` or
  both non-zero), every failing handler rule that reads token accounts logs `fee_is_vault: 0`, the
  four `distinct` ones log `fee_is_user: 0`, the five `_aliased` ones log `fee_is_user: 1` with
  `user_funds >= amount`.
* Round-2 job 1 (`c2cea03a…`), for the rebuttal and for the removed conservation form: FINISHED;
  the two `conserves_assets_any_keys_*` rules TIMEOUT (10 % and 28 % proved, path count about
  2^16), `rule_fee_not_below_rate_with_fee` TIMEOUT there. As the commentary says.
* `vault_solvent` job `2c3643c9…`: FINISHED, 7 VERIFIED (on the shared code before the last
  `pda.rs` change; see point 2).

## judge.md points

**1. What code is under test: no issue.**
Every rule bottoms out in the program's code. Handler layer (27 rules, incl. the control):
`crate::processor::process_deposit_with_fee` and `crate::processor::process_deposit_with_fee_exact`
(defined in `processor/deposit_with_fee*.rs`, exported by `processor/mod.rs`). Accounting layer
(20 rules): `crate::operations::vault_deposit_assets_with_fee`, `…_with_fee_exact`,
`vault_deposit_assets`, `vault_deposit_assets_exact`, `vault_collect_fee`. The module defines no
`fn` other than rules. Its five macros (`recorded!`, `arbitrary_vault_and_amount!`,
`fee_account_case!`, `counterexample_from_represented_state!`, `can_succeed_pre_state!`) read
fields, compare keys, log and assume; none computes anything the program computes. `BPS = 10_000`
is the literal the property texts contain. `rule_fee_deposit_can_succeed_control` drives no program
function and is declared as a control. The accounting layer stands beside handler rules for every
property about the two handlers, so it narrows nothing any more; for `collected_fee_paid_once` it
is the subject the property text itself names.

Stand-ins and munges, weighed for this unit:
* Token CPIs (`cvlr::mock_fn` to `invariants/cpi.rs`): the stand-ins call the effect-preserving
  cvlr-solana models, so the balances and the supply the handler rules assert over do move.
  Argument order checked again: `spl_transfer_assets_from_user(amount, dst, user, …)` becomes
  `transfer(user, dst, authority, amount)` after `assume(user_amount >= amount)`;
  `spl_mint_shares` becomes `spl_mint_to(mint, user_shares, mint, amount)`. No rule asserts over
  arithmetic a stand-in computes. The shipped CPI functions are empty stubs, so every balance
  statement is "the program asks the token model to move X from A to B"; the module header, the
  commentary's first section and every `partial` entry say so.
* `utils/guards.rs` (panicking `require*!`): every assertion rule is success-implies; none asserts
  `is_err()`.
* `utils/math.rs` `math_certora`: differs from native only on a zero divisor. Reached in this
  unit only on the exact path with `shares == 0 < assets` (or `assets == 0 < shares` where no
  solvency is assumed): an all-zero effect where native fails, a superset of successes, safe for
  an assertion rule. No counterexample and no probe goes through it (checked value by value; the
  probes pin 1_000_000 / 2_000_000).
* PDA stand-in: not on any path of this unit. `DepositWithFeeContext` holds the vault assets
  account and the shares mint as plain `AccountInfo`s and never calls `check_vault`; the plain
  deposits appear only as accounting functions. So the `pda.rs` change after job `9e22bf1f…`
  changes dead code for these rules; the re-run is the right precaution and I expect no verdict to
  move, but that is the orchestrator's check, not mine.
* Functions treated as external (`Rc::drop_slow_*`, `drop_in_place<Signer>`,
  `drop_in_place<AccountInfo>`): destructors of clones, no write to account data; the rules that
  read accounts after the handler reach their assertions and pass the vacuity check.
* No `summarize_for_prover`, `early_panic`, `swap_*`, `redirect_module` or narrowing munge.

**2. Vacuity and over-assumption: no issue; two rulings the orchestrator asked for.**
Every assumption written in the module, and what is behind it:
* Property hypotheses (`fee_bps > 0`, `fee_bps == 0`, the empty vault, "a solvent vault", the three
  accounts pairwise distinct for conservation): each is in the property's own text.
* `vault_solvent` beyond the property text: only in rules whose statement fails (to keep the
  counterexample inside the invariant) and in the two characterization rules. I checked by hand
  that both characterization statements hold without it (`fee = floor(a2v*bps/1e4)` gives the
  first for every vault; the second holds in the `shares == assets` branch, in both zero-divisor
  branches, and by the floor otherwise), so no green verdict of this unit depends on the invariant
  being proved. The seven steps were VERIFIED on the shared code of job `9e22bf1f…`; their re-run
  on the last `pda.rs` (three of them cross the derivation) is the orchestrator's, and removing
  the stand-in's `Err` branch only removes executions, which cannot turn a VERIFIED step into a
  violation.
* The case split `fee key != depositor key` (`distinct`) in `cost_exactly_amount_with_fee`,
  `fee_not_below_rate_*`, `fee_charged_when_rate_set_*`: not in those property texts, so it is a
  narrowing, and it is handled the way judge.md point 3 demands: the other half is in the module
  with the property's formula unchanged (five `_aliased` rules), has a verdict (VIOLATED) and a
  marking, and `partial` states the split. The two halves cover every call of
  `process_deposit_with_fee`. See the commentary note on the `_exact_aliased` halves.
* **Ruling (2) asked by the orchestrator: the "failing-rule pair"** (`vault_solvent` and
  `fee key != vault assets key`, added after job 4 to the nine failing handler rules that read
  token accounts). **Acceptable, and correctly declared.** It is carried by no VERIFIED rule: I
  checked each macro instantiation (`$fails` / `$solvent_vault` are `false` for every rule that
  verifies, and the `fee_charged_when_rate_set!` macro, which has it unconditionally, has no
  verifying instance). On a rule that stays VIOLATED an assumption can only remove
  counterexamples; it cannot produce a false verification. What it removes is the configuration
  "the vault's fee account is its own assets account", where the model holds two balances for one
  chain account and a "fee received of 0" would be a gain of the whole payment on chain, i.e. a
  counterexample there would be the model's, not the program's. So it makes the four `distinct`
  counterexamples faithful rather than weaker. In the five `_aliased` rules it is redundant (the
  program itself refuses `vault assets key == depositor key`, and there `fee key == depositor key`).
  Declared in: the module header ("Rules whose statement fails"), the comment of
  `counterexample_from_represented_state!` and of each macro that uses it, the commentary's table
  column and "Assumptions" section, and each marking ("pairwise different keys in the
  counterexample"). Job 4 (the same rules without the pair) had the same 15 violations.
* "The same vault" in the comparison rules: same recorded shares and assets on a second `Vault`,
  the only fields `vault_deposit_assets(_exact)` read (checked).
* The probes' pinned values.
* No lemma, no arithmetic fact assumed, no `data_len`, owner, signer or lamports assumption.
  Implicit pruning comes from the token models and matches the Token program (insufficient source,
  overflow, data shorter than a token account or mint).
I recomputed every VERIFIED statement from the code (fee `= floor(amt*bps/1e4)`, `net + fee == amt`;
exact: `a2v <= net`, `fee = floor(a2v*bps/1e4)`; `floor(net*S/A)*A <= net*S`; the empty vault takes
the `shares == assets` branch; `fee_bps == 0` gives a transfer of 0). Each is true of the program;
no green verdict is suspicious, and all passed `rule_sanity: basic`.

**3. Assertion weaker than the property: no issue.**
Each handler rule states its property's formula term by term on what the text names: the
depositor's account's decrease, the fee account's gain, the vault assets account's gain, the
supply's gain, the recorded shares, assets and `fee_bps`. Directions the wording presupposes
("received", "minted", "entered") are asserted, not assumed. No tolerance is introduced: the `+ 1`
of `fee_not_below…` is the text's own; the two rules with a slack term
(`…_exact_path_mint_excess_below_one_atom`, `…_exact_path_fee_is_floor_of_rate_on_net`) are mapped
as characterizations of a defect, the strict rules they accompany are in the module and VIOLATED,
and the one-atom bound is the README's ("limits rounding to 1 atom"). No strict rule was replaced
by a weaker one: compared with the round-1 module, every accounting rule is unchanged, and the
handler rules gained only the split and the failing-rule pair discussed above. The cases the model
does not represent (one chain account in two positions) are named in `partial` for every property
with a handler rule, including where a VERIFIED statement is false on chain in such a
configuration (`transfers_no_fee`, the empty-vault equality with fee account = vault assets
account).

**4. Coverage: no issue.**
All nine titles are in `property_rules`. Each of the seven properties about the two fee handlers
has handler-level rules at both handlers. `zero_fee_rate_matches_plain_deposit` represents
`process_deposit` / `process_deposit_exact` by their accounting functions, declared in `partial`
with its cost (their validation, PDA checks and CPIs outside; "where both succeed"); accepted in
round 1 and I agree: each plain handler's only write to the vault is that call.
`collected_fee_paid_once` is checked where its text says. What the commentary leaves to another
unit (the consequence of the unrecorded exact deposit) is visible there:
`rule_shares_equal_mint_supply_process_deposit_with_fee_exact` and
`rule_assets_track_tokens_process_deposit_with_fee_exact` exist in `protocol.rs`.

**5. Loops: no issue.** `loop_iter` 2, no `optimistic_loop`, no trip-count assumption; the handlers
have no loop.

**6. Satisfy rules: no issue.**
`fee_deposit_can_succeed` is an existence claim, so probes are its proper form. Each calls the
handler without `.unwrap()` and satisfies `ok && supply_post > supply_pre`; the second conjunct
means the witness ran to the mint with a positive amount, so it cannot be an early return misread
as `Ok`. The control shares the pre-state macro and is reached. The witness crosses the token
stand-ins (declared in `partial`; the shipped stubs are unconditional `Ok(())`, so the stand-ins
admit no success the program's own code lacks), no PDA derivation, no zero divisor (recomputed:
fee 100 / 99, net 9_900, 4_950 shares). All three VERIFIED = reached in the full run.

**7. `clog!` discipline: no issue.**
Every operand of every assertion is logged before it. The conservation rules log the three key
equalities; the nine failing handler rules that read token accounts log `fee_is_vault`,
`fee_is_user` where split, and the depositor's balance before and after where the fee account's
gain is read. No assertion reads an enum discriminant or a bitfield. The one narrowing of the
round-1 request is rebutted with prover output (below).

**8. Expected failures: all 15 accepted; my own classification.**
The author read every counterexample (the quoted values are the job's). The values are the
program's. Every recorded pre-state is solvent and reachable as described (`process_deposit(k)` on
the vault as created gives `k`/`k`; a donation to the vault assets account plus the permissionless
`process_update_reward` gives `shares < assets`; no instruction writes `fee_bps`; the fee handlers'
guards read neither the amount nor shares, assets or the rate). Each marking says who acts.
* The exact fee deposit is never recorded (2 rules): **genuine issue**, agreed, the most serious.
  `vault_deposit_assets_with_fee_exact` calls neither `mint_shares` nor `add_token`; the handler
  still transfers and mints. Any depositor; independent of `fee_bps`.
* The fee rounds to zero (4 rules: two handler `distinct`, two accounting): **genuine issue**,
  agreed. Not a degenerate point: the property text names exactly this case ("amounts whose fee
  rounds to zero") and the README states `fee_bps > 0 => fee > 0` for any successful execution; a
  non-zero deposit mints shares and pays nothing. Any depositor.
* The exact path applies the rate to the net amount (2 rules): **genuine issue** of the two kinds
  available, with the wording the marking now has: an inconsistency between the two fee paths
  measured against the property's definition; the README does not fix the base. The values are the
  program's arithmetic and any depositor reaches them. The handler counterexample now has three
  distinct accounts and shows the fee actually received.
* The exact path floors the assets taken (2 rules): **genuine issue**, agreed; the property has no
  tolerance, the size is given by a VERIFIED rule.
* The five `_aliased` rules: **genuine issue is the right one of the two kinds; not a
  `prover limitation`.** The failure is not something the model admits and the chain refuses: the
  Token program validates a transfer of an account to itself and moves nothing, exactly as the
  model does, so the chain produces these values whenever the caller owns the vault's recorded fee
  account (or is its delegate). It is BOTH things the brief distinguishes, and the markings say
  both: the program lacks its own guard `vault_fee_account != user_assets_account` (it has the
  twin guard for the vault assets account), and the path additionally needs the Token program to
  accept transfers out of the fee account, which restricts the caller to the fee recipient. It is
  a degenerate point of the formulas (payer and payee are one token account, nothing is owed to
  anyone else): the property texts do not exclude it, so the rule is right to fail and right to be
  kept apart from the rule that carries the property. All five markings state "no victim" and
  "the harm the property states does not occur", and the two `charged` ones say that their
  counterexample is the rounding defect inside the aliased half. That five rules carry the one
  observation is a consequence of the per-statement split round 1 asked for; see the commentary
  note on how to count it.
* Opposite direction (a false property made to pass): none found. I looked at each VERIFIED rule
  under the zero-divisor path, under equal keys, and for the by-value `Vault` of the accounting
  rules (a misread field would produce violations, not verifications, and the logged fields of the
  five accounting counterexamples equal the nondet inputs).

**9. Granularity: no issue.** One rule per handler or accounting function and per statement; the
multi-assert rules assert parts of one statement and the trace shows which failed.

## Per property

**fee_deposit_total_cost_bounded.** "At most `amount`": VERIFIED at both handlers with no
assumption. "Exactly `amount`" at `process_deposit_with_fee`: VERIFIED for a fee account that is
not the depositor's account; the other half VIOLATED (aliased observation). Two accounting rules
VERIFIED. `partial` accurate. Established, with the split stated.

**fee_deposit_conserves_assets.** Both handler rules VERIFIED under exactly the text's hypothesis.
The form without it timed out (job 1) and was removed, as round 1 allowed. `partial` accurate.
Established.

**fee_never_exceeds_configured_rate.** VERIFIED at both handlers with no assumption and at both
accounting functions. `partial` says what the model does not represent. Established.

**fee_not_below_configured_rate.** `process_deposit_with_fee`: VERIFIED (distinct), aliased half
VIOLATED. `process_deposit_with_fee_exact`: VIOLATED at the handler (both halves) and at the
accounting function; the characterization rule VERIFIED. `partial` accurate. Established at one
handler, refuted at the other.

**fee_charged_whenever_rate_is_set.** All six rules VIOLATED; `partial` says no part is
established. Refuted (the README's own property).

**fee_deposit_mints_for_net_assets_only.** `process_deposit_with_fee`: both clauses VERIFIED at the
handler and the accounting function. `process_deposit_with_fee_exact`: empty-vault clause VERIFIED
at both layers; proportional bound VIOLATED at both; size rule VERIFIED at the accounting function
only (said in `partial`, with the zero-divisor caveat). Accurate.

**zero_fee_rate_matches_plain_deposit.** "No fee transferred": VERIFIED at both handlers.
Recorded-state comparison: VERIFIED for `process_deposit_with_fee` at both layers; VIOLATED for
`process_deposit_with_fee_exact` at both. `partial` states the representation of the plain
handlers, "where both succeed", and the two configurations in which "unchanged" is false on chain.
Accurate.

**fee_deposit_can_succeed.** Both probes and the control reached. `partial`: existence only, for
the pinned pre-state, through the stand-ins. Accurate.

**collected_fee_paid_once.** Both rules VERIFIED on the function the text names; `partial` names
what the unbuilt handler would add. Accurate.

## Round-1 feedback: item by item

Blocking items:
1. Exact-length account arrays for every handler rule; a verdict for every rule in the final full
   run: **done**.
2. Conservation rules get a verdict, in the property's own form, with the key equalities logged;
   the unassumed form kept only if it finishes: **done** (VERIFIED; the unassumed form timed out in
   job 1 and was removed).
3. `rule_fee_deposit_cost_at_most_amount_with_fee_exact` restored: **done** (VERIFIED, no
   assumption).
4. The aliasing point separated from the properties it is not about: **done** (`distinct` rules;
   the two expected to verify do, the three expected to fail on their own defects do, with distinct
   accounts in the counterexamples).
5. One explicit aliased-case rule per affected statement, re-marked as a guard the program lacks
   plus what the Token program must accept, without a victim, from a pre-state the chain accepts:
   **done** (five rules; the orchestrator chose not to amend the property texts, which is a
   defensible choice: the rule stays and the report says what it is).
6. Handler-level rules for what was proved only on the `VaultEffect`: **done** (six new rules, all
   VERIFIED).
7. Size of two defects by rule, and the rate-base reason reworded: **done** (both VERIFIED).
8. `partial` for every property with a handler rule names the account model's limit and the two
   unrepresented configurations: **done**.
9. No `prover limitation` entry for a rule with a verdict; the handler-level flooring rule marked
   with its own counterexample and a reachability argument on the recorded fields only: **done**.

"For round 2 regardless": all verdicts re-earned on the round-2 shared code (**done**; the last
`pda.rs` change is the orchestrator's re-run); rules dropped for the old limit returned (**done**);
accounting rules, collection rules, probes and conventions kept (**done**, checked against the
round-1 source).

Point 7 (`clog!`): conservation key equalities **done**; `user_pre` in the `not_below` rules
**done** for the three that can produce a counterexample and **rebutted with evidence** for the
VERIFIED `rule_fee_not_below_rate_with_fee`: with the extra reads the rule had no verdict in job 1
(TIMEOUT, which I confirmed), without them it verified in jobs 2, 3, 4 and 6; and the reason for
the log (an equal-key counterexample) cannot arise in a rule that assumes the keys differ. Prover
output; conceded.

Round-1 `Commentary:` notes (token model said once and prominently; the unrecorded exact deposit
leads the findings, independent of `fee_bps`, with the `protocol` rules named; the rate-base defect
as an inconsistency with the code comment and the component model quoted; the rounding threshold
and severity; what the probes show; the zero-divisor paragraph): all **carried**.

## Blocking feedback

None.

**Ruling (1) asked by the orchestrator: the two header sentences that are broader than the rules.**
Not blocking. Both sentences claim MORE assumptions than the rules make ("a handler rule whose
statement fails carries two more assumptions": nine of ten do,
`rule_zero_fee_rate_matches_plain_deposit_with_fee_exact` assumes only `vault_solvent`; "an
accounting rule whose statement fails assumes `vault_solvent`": four of five do,
`rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact` assumes nothing on the vault).
The error is in the safe direction (a reader of the header takes two failing rules to be narrower
than they are), both rules are VIOLATED, each rule's own comment and the commentary's table are
exact, and the commentary declares the discrepancy in a section of its own. Correcting a comment
would change the module's hash and cost a full run for no change in what any verdict means.

## Notes for the report

Commentary: the report must take each rule's assumptions from the commentary's table and the
rules' own comments, not from the two summarizing sentences of the module header named above.

Commentary: count the findings as four defects and one observation, not fifteen. The five
`_aliased` rules are one observation (the missing guard
`vault_fee_account != user_assets_account`), reachable only by the owner or delegate of the vault's
recorded fee account, who pays its own fee to itself; no other party's balance differs from an
ordinary deposit of the net amount. Grade it informational, state it once, and give the remedy
(the one-line guard, as for the vault assets account, or the hypothesis "the fee account is not
the depositor's account" in the three property texts). It must not read as "a depositor can avoid
the fee".

Commentary: in the `pre_state` of `rule_fee_not_below_rate_with_fee_exact` the three token
balances shown (vault assets account 2^64 - 5, fee account 2^64 - 2, depositor 7) cannot coexist
on one mint, whose supply is a `u64`. They are arbitrary and play no part, as the commentary says
for all counterexamples in general; say it for this one specifically, as the other entries do. The
same violation on fully reachable values, computed by hand from the source (not a prover output):
vault recording 2 and 2 after `process_deposit(2)`, `fee_bps` 6667, vault assets account 2, fee
account 0, `process_deposit_with_fee_exact(5)`: 2 enter the vault, fee 1, where the rate on the
total payment of 3 is 2. It also needs no extreme rate: at `fee_bps` 100 on a vault recording
1_000_000 and 1_000_000, an amount of 1_010_000 takes 999_900 into the vault and a fee of 9_999,
where the rate on the total payment of 1_009_899 is 10_098.

Commentary: in the two `_exact_aliased` rules the assumption "the depositor's account holds at
least `amount`" is stronger than what the chain requires on the exact path (the two funds checks
need only `assets_to_vault + fee`, which can be less than `amount`). It is the form round 1 asked
for and it only removes counterexamples from rules that stay VIOLATED; for
`process_deposit_with_fee` it is implied by success (`assets_to_vault + fee == amount`).

Commentary: the zero-divisor difference of the verified build (an all-zero effect on a vault with
`shares == 0 < assets` where the native program fails) applies to every VERIFIED rule of
`process_deposit_with_fee_exact`, at the handler and at the accounting function, not only to the
property whose `partial` entry mentions it; keep the commentary's general paragraph in the report.

Commentary: no green verdict of this unit rests on `vault_solvent` being proved: where a VERIFIED
rule assumes it, either the property's text states it or (the two characterization rules) the
statement holds without it. The invariant matters here only for the claim that the
counterexamples' recorded states are reachable.

Commentary: every token-balance and supply statement is about the cvlr-solana token model put in
place of the program's CPI helpers, which are empty stubs in the shipped source; and a
handler-level verdict covers pairwise-distinct token accounts (the two unrepresented
configurations are in the commentary's first section). Keep both statements beside the verdicts.

Commentary: the re-run on the current `invariants/pda.rs` (job `7d61be6c…`) was RUNNING when this
review ended. If it returns a verdict different from the recorded one for any rule, including a
TIMEOUT (this module's full run took 20 minutes once and 42 minutes once), this acceptance does not
cover that state of the unit.
