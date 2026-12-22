VERDICT: ACCEPT

# redemption: judge review, round 2

Reviewed: `programs/vault/src/certora/specs/redemption.rs` as it is on disk (sha256
`340d9bf6cf4acab65dee8cd25daf97ca5ab46bce6db9d756427cb0943f985322`, the value the commentary
records), against `certora/properties/redemption.properties.json` (the authoritative text, with
`shares_before > 0` in `redeem_not_short_beyond_rounding`).

Also read: `judge.md` and `cvlr.md` in full, the reference `README.md`, `properties.md`, `author.md`
("When a rule should fail"), recipes K1 and K6; all of `lib.rs`, `state.rs`, `errors.rs`,
`constants.rs`, `instruction.rs`, `utils/`, `operations/`, `processor/`, `loaders/`;
`specs/invariants.rs`, `invariants/{cpi,pda,support}.rs`, `invariant_rules.rs`; the cited rules of
`specs/deposits.rs`, `deposits.status.json` and the first part of `deposits.judge-round2.md`;
`source_edits.json`, `dependency_moves.json`, `git diff HEAD` of the program source; the design
README and `application.json`; the status file, the commentary, the round-1 verdict and the
"ROUND 2" section of the generator's brief; cvlr-solana 0.4.7 `token.rs` and `nondet.rs`,
cvlr-mathint 0.6.4 `nativeint_u64.rs` (`muldiv`, division by zero yields 0), cvlr-nondet 0.6.4
`havoc.rs`.

What I checked against the prover's own output, myself:

* **Last full job** (`77508f55…`, round-2 job 3): `wait` prints FINISHED and 22 rules, all
  VERIFIED; no VIOLATED, TIMEOUT or SANITY_FAILED. I extracted the rule names from the module on
  disk (16 `#[rule]` functions plus 3 macros instantiated twice = 22), from the job (22), from
  `status.json` `last_full_job.verdicts` (22) and from `property_rules` (22 distinct): the four sets
  are equal, and the verdicts equal `status.json` entry by entry (compared by script).
* **The job is about the code on disk.** The job's submitted sources
  (`.certora_internal/26_12_22_01_42_54_…/.certora_sources`) differ from the tree only in
  `specs/fee_deposits.rs` and `specs/vault_maintenance.rs`, which this unit's build does not compile
  (`certora_unit_redemption`). `redemption.rs`, every program file, `invariants.rs`,
  `invariants/{cpi,pda,support}.rs`, `Cargo.toml`, `Cargo.lock` and the summaries and inlining files
  are byte-identical. Conf: `rule_sanity: basic`, `loop_iter: 2`, no `optimistic_loop`,
  `global_timeout: 3600`, one summaries file, identical to the setup default
  (`diff cvlr_summaries.txt cvlr_summaries_redemption.txt` is empty; `summaries/redemption.txt` does
  not exist). No function of the program is summarized.
* **Job 1** (`f9801e11…`): FINISHED, the two handler-level sequence rules TIMEOUT, with the
  statistics the commentary quotes (2^27 paths, 50 % proved; 2^28 paths, 12 % proved).
  **Job 2** (`3d2ad179…`): FINISHED, 21 VERIFIED.
* **`vault_solvent` on this round's shared code** (`2c3643c9…`): FINISHED, seven step rules
  VERIFIED; that job's submitted `invariants*`, `invariant_rules.rs`, `state.rs`, `processor/`,
  `loaders/`, `operations/`, `utils/` are byte-identical to the tree.
* **The cited `deposits` rules.** In `deposits.status.json` (last full job `edc3ca5a…`, module
  accepted by its round-2 judge): the five `rule_deposit_token_movements_*` rules this unit's
  `partial` names are VERIFIED, and I read their bodies: they assert what `partial` says they
  assert. `rule_deposit_takes_exactly_amount_process_deposit` and
  `rule_deposit_rejects_vault_assets_account_as_source_process_deposit` are VIOLATED there, marked
  `prover limitation` and `genuine issue` respectively.
* **The arithmetic, independently.** By hand, and by an exhaustive enumeration of the program's
  three accounting functions (native semantics, shares, assets < 26, amounts < 29): no
  counterexample to `paid*S <= x*A` (solvent), `(paid+1)*S > x*A` (`S > 0`), "never `Err` for
  `0 < x <= S`, solvent", or `paid <= taken` for either deposit followed by a redeem of the minted
  shares. So no VERIFIED rule here is a false property formulated to pass.

Why ACCEPT, in one paragraph: every rule drives the program's own handler or its own accounting
function; every pre-state assumption is the property's own words (and `vault_solvent` is the proved
shared predicate); the two wrong markings of round 1 are gone and the property they sat on is now
proved at the handler as written; every round-1 item was carried out; the last full run is clean
on the module and shared code as they are on disk. The one property that is not established in
full, `deposit_then_redeem_gives_no_profit`, is mapped `partial` with a text that says exactly what
is and is not shown, including the case in which it is false under the token model. Nothing I
found needs the module, the status file or the settings changed. The notes at the end concern the
report only.

## judge.md points

**1. What code is under test — no issue.**

| rule | code at the bottom |
|---|---|
| `rule_redeem_pays_at_most_proportional_assets`, `rule_redeem_not_short_beyond_rounding`, `rule_redeem_burns_exactly_amount`, `rule_redeem_pays_the_redeemer_the_recorded_decrease`, the two `rule_redeem_never_pays_into_*` | handler `crate::processor::process_redeem_shares` |
| `rule_redeem_can_exit_partial`, `rule_redeem_can_exit_full` | the same handler (probes); the two `_control` rules call nothing, as a control must |
| `rule_redeem_pays_at_most_proportional_assets_accounting`, `rule_redeem_not_short_beyond_rounding_accounting_shares_outstanding`, `rule_redeem_accounting_returns_what_it_records`, `rule_redeem_exit_accounting_never_errs`, `rule_redeem_exit_accounting_can_err_above_shares` | accounting fn `crate::operations::vault_redeem_shares` (declared narrowing, cost stated in each doc comment and in the commentary) |
| `rule_redeem_handler_applies_vault_redeem_shares` | handler AND accounting fn, both the program's |
| `rule_deposit_handler_applies_vault_deposit_assets`, `rule_deposit_exact_handler_applies_vault_deposit_assets_exact` | `crate::processor::process_deposit` / `process_deposit_exact` AND `crate::operations::vault_deposit_assets` / `vault_deposit_assets_exact` |
| `rule_deposit_accounting_returns_what_it_records_*` (2) | the two deposit accounting fns |
| `rule_deposit_then_redeem_gives_no_profit_accounting_deposit[_exact]` | deposit accounting fn, then `vault_redeem_shares`, on one `Vault` (declared) |

* Harness-defined functions a rule calls: `vault_of` (a read, the same expression as
  `VaultInfo::get`) and `assume_exit_pre_state` (reads, logs and four assumptions). Neither holds a
  state transition. The three macros only instantiate rule bodies that call `crate::…` functions.
* The `model` vault of the three `handler_applies` rules is a second `Vault` on which the PROGRAM's
  accounting function runs; nothing is reimplemented.
* Stand-ins, weighed:
  * Token CPIs (`mock_fn` -> `invariants/cpi.rs`, pre-existing; the diff against HEAD changes only
    the path). `spl_burn_shares` calls `spl_burn`, `spl_transfer_assets_from_vault` calls
    `spl_token_2022_transfer`: effect-preserving models, so the balance rules are not hollow in
    judge.md's sense. The functions replaced are EMPTY STUBS; the status file and the commentary
    say, beside every token statement, that the verdict is about what the handler hands to its CPI
    functions as the models move it. The added `cvlr_assume!` (vault assets balance covers the
    amount) prunes only executions the Token program refuses.
  * `utils/guards.rs`: same success set; every assertion rule is "success implies" and none
    asserts `is_err()` on a handler. No issue.
  * `utils/math.rs` `math_certora`: equal to native for a non-zero divisor. On a zero divisor it
    returns 0 where native returns `Err`. I checked which rules admit `shares == 0 != assets`: the
    one extra success is a redeem of 0 shares that pays 0, on which every assertion that admits the
    state holds (and would hold for ANY value the zero-divisor quotient took: with `shares == 0`
    property 1's inequality is `0 <= 0`, and the token rules are equalities with the recorded
    change). Property 2's rules, the probes and `never_errs` exclude the state through the
    property's own preconditions. Neither deposit function has an extra success (a zero quotient
    is refused by `mint_shares`).
  * PDA stand-in: `RedeemSharesContext::load`/`validate` never call `check_vault` (checked in
    `loaders/vault_loaders.rs`), so no redeem rule and no probe crosses it. The two deposit
    `handler_applies` rules do; they are assertions, which hold for every outcome of the
    derivation, and the commentary and `partial` say so.
* The four functions the prover treated as external are destructors of `AccountInfo` clones. They
  write no account data; the borrows the rules depend on are released by analyzed code (a live
  borrow would make the rules' own re-reads panic and the sanity check fail; it passed).

**2. Vacuity and over-assumption — no issue.**
* `vault_solvent` on the pre-state: only in rules of properties 1, 4 and 5, whose texts say
  "solvent vault"; it is the proved shared predicate (seven steps VERIFIED on this shared code, no
  base case, said so).
* `shares_before > 0` (property 2, both rules): the property's stated precondition. `vault_solvent`
  is NOT assumed there, as the text does not name it.
* `assume_exit_pre_state`: the four assumptions are the words of `redeem_can_exit`; `amount > 0`
  and `amount < shares_before` / `amount == shares_before` are its two cases. More assumptions make
  a probe's claim narrower, not weaker.
* `rule_redeem_exit_accounting_never_errs`: `vault_solvent`, `0 < amount <= shares_before`. The
  round-1 bare assumption is gone; `partial` states the range.
* `model.num_shares() == shares_before`, `model.num_assets() == assets_before`: they define an
  object the rule creates.
* No bare assumption, no lemma, no key, owner, signer or `data_len()` assumption anywhere. The
  implicit shape pruning (vault data at least a `Vault`, token accounts at least 165 / 82 bytes) is
  what the handler and its CPIs require too, and the commentary states it.
* All assertion rules passed `rule_sanity: basic`.

**3. Assertion weaker than the property — no issue.**
* Property 1: `paid` is the recorded decrease floored at zero; the floor loses nothing and
  `rule_redeem_pays_the_redeemer_the_recorded_decrease` asserts `assets_after <= assets_before` and
  the exact equality with the redeemer's balance for every successful call. No tolerance.
* Property 2: now the property as written, at the handler: `not_increased` and
  `(paid + 1) * shares_before > amount * assets_before`. The `+ 1` is the property text's.
* Property 3: exact equalities over `NativeInt`; "the vault assets account itself" asserted both
  ways (passed account, recorded key).
* Property 5: strict `paid <= taken`, no tolerance. What is not shown in one rule is in `partial`
  (see the property's section).
* No rule was weakened until it passed. The only rules removed since round 1 are the unrestricted
  accounting rule of property 2 (as the round-1 judge required) and the two sequence rules that
  never had a verdict (TIMEOUT twice across the rounds).

**4. Coverage — no issue.** All five titles are in `property_rules`. `process_redeem_shares` is
reached by handler-level rules for properties 1 to 4 and for the redeem leg of property 5;
`process_deposit` and `process_deposit_exact` are reached by the two deposit `handler_applies`
rules, and the rest of what property 5 says about them is in `partial` with rule names I checked.
Parts left to the `deposits` unit are visible there, with verdicts, in a closed module.

**5. Loops — no issue.** `loop_iter 2`, `optimistic_loop` off (read in the job's `run.conf`). No
assumption bounds a trip count; no rule came back on an unwinding assertion.

**6. Satisfy rules — no issue.** Five satisfy rules. The two handler probes call the handler
without `.unwrap()` and satisfy `result.is_ok()` (bound to a logged `bool`); each has a control
with the identical assumptions (shared helper), reached; an assertion rule stands beside them; the
added `rule_redeem_exit_accounting_can_err_above_shares` is the probe "the other way" `cvlr.md`
asks for beside an `is_ok()` assertion, and it is reached. Witness paths: no PDA derivation, no
zero divisor (`amount > 0` forces `shares_before > 0`), no summary; they do cross the two token
stand-ins, which no successful redeem can avoid, and `partial` says the Token program's acceptance
of the witness is not shown — the form judge.md accepts. The balances the models need are given by
the property's pre-state. The tool cannot print a reached witness (`cex` lists only violated
instances), so I checked the one way a probe could succeed falsely here, an `Err` of the handler
read as `Ok`: `rule_redeem_burns_exactly_amount` and
`rule_redeem_handler_applies_vault_redeem_shares` would be VIOLATED on any "success" that skipped
the burn or whose accounting call returned `Err`, and both are VERIFIED. No probe is marked
expected-to-fail.

**7. `clog!` discipline — no issue.** Every value an assertion reads is logged before it; `Result`
discriminants are bound to a `bool`, logged, and that `bool` is asserted or satisfied; key
comparisons are `==`, bound to a `bool` before the call and logged.

**8. Expected failures — none, and none is missing.**
* `expected_failures` is empty and the job has no non-VERIFIED rule. The two round-1 `genuine
  issue` markings were withdrawn, correctly: the counterexample was at `shares_before == 0`, which
  the property text excludes and where nothing is owed. The rule now assumes the stated
  precondition and is VERIFIED; the point is neither a defect nor a prover limitation.
* The opposite direction. Properties 1 to 4 hold of the program's code (checked independently,
  above). Property 5 does NOT hold at token level under the model for `process_deposit` with the
  vault's assets account as the source. No rule of this module hides that: this module's rules for
  the property speak of recorded amounts only, the mapping is `partial`, and the `partial` text
  says "NOT established, and under the token model it is false", names the two `deposits` rules
  that are VIOLATED on it, gives both conditions (the guard the program lacks; the transfer the
  Token program refuses without authority over the vault's assets account) and who acts. The
  finding is carried by exactly one `genuine issue` rule, in the `deposits` unit
  (`rule_deposit_rejects_vault_assets_account_as_source_process_deposit`); I agree it should not be
  duplicated here, and with the orchestrator's decision to keep the deposit-side token rules in
  one module.
* I looked for a defect of `process_redeem_shares` that a rule here should have failed on and
  found none within this unit's properties. The signer at position 5 is compared with nothing, but
  it is the authority the handler passes to the burn, whose check is the Token program's; the
  commentary and `partial` say that no rule shows whose shares are burned.

**9. Rule granularity — no issue.** Macros generate the per-function families. Multi-assertion
rules state one fact each (`not_increased` plus the inequality is one signed statement; the three
assertions of a `handler_applies` rule are "the accounting call is `Ok` with the same
post-state").

## Per property

### `redeem_pays_at_most_proportional_assets`
Established at the handler: `rule_redeem_pays_at_most_proportional_assets` (recorded decrease)
with `rule_redeem_pays_the_redeemer_the_recorded_decrease` (the redeemer's balance rises by exactly
that decrease, under the token model). The accounting rule and `handler_applies` are a second,
redundant statement. `partial` carries the token-model sentence (round-1 B4). Accepted.

### `redeem_not_short_beyond_rounding`
Established at the handler, as written: one assumption, the text's `shares_before > 0`; both
assertions; VERIFIED in jobs 2 and 3. It also holds for an insolvent vault with shares, which the
text does not exclude. One accounting rule beside it. No expected failure. `partial` carries the
token-model sentence only. Accepted.

### `redeem_burns_exactly_and_pays_the_redeemer`
Three clauses, four handler-level rules, no assumption, all VERIFIED. `partial` states the real
limits: equal keys never share data; the models make none of the Token program's checks; no rule
says whose shares are burned. Accepted.

### `redeem_can_exit`
Two probes with reached controls; `rule_redeem_exit_accounting_never_errs` beside them on the
accounting function, with its reverse probe. `partial` says: one success per case; through the
token stand-ins; the assertion is on the accounting function, and no rule shows that the handler
accepts every such call. I considered asking for a handler-level `is_ok()` assertion and do not:
the handler's own refusals are guards that panic in the verified build and are pruned, so such a
rule could state only "never returns `Err`", which adds the token program id check and nothing
about the guards; the property is an existence claim and the probes state it. Accepted as mapped.

### `deposit_then_redeem_gives_no_profit` — `partial`, accepted as partial
* The direct handler-level sequence was attempted once more, in the lighter recorded-terms form
  the round-1 judge specified, alone in a 60-minute job: both rules TIMEOUT (I read the job). With
  the round-1 attempt (recorded by the round-1 judge) that is two timeouts; a third is not
  warranted, and keeping the rules in the
  module would cut every full run at the job limit. Removing them and saying so is right. They
  have no verdict and are not reported as one.
* What stands in its place is sound. I re-derived the composition: for a successful deposit
  handler call from recorded `(S0, A0)` to `(S1, A1)` and a successful redeem handler call of
  `S1 - S0` from `(S1, A1)` to `A2`, take any solvent `Vault` `V` recording `(S0, A0)`. (c) makes
  the deposit accounting call on `V` `Ok` with post-state `(S1, A1)`; (b) makes its returned
  amounts `S1 - S0` and `A1 - A0`; (c) for the redeem, applied to `V` in that state, makes the
  redeem accounting call `Ok` with `A2`; (b) makes its returned amount `A1 - A2`; (a) gives
  `A1 - A2 <= A1 - A0`. Each `handler_applies` rule quantifies over EVERY `Vault` with the two
  recorded amounts, so `V` is covered without appeal to the code; the only step that rests on
  reading the code is the stated caveat (a deposit accounting call that panics in the verified
  build prunes the path; the handler runs the same function on the same three inputs and panics
  too).
* The token side: redeem leg here; deposit legs by five VERIFIED rules of the closed `deposits`
  module, named exactly. The failing case is stated (point 8).
* Remaining gap, as `partial` says: no single rule runs two handlers; the composition is done by
  hand; for `process_deposit` with the vault's assets account as the source the property is not
  established and is false under the token model.

## Round-1 feedback: item by item

| item | status |
|---|---|
| B1.1 handler rule assumes `shares_before > 0` only, on `certora_handler_accounts!`, both assertions kept | done; VERIFIED |
| B1.2 one accounting rule kept, bare assumption deleted | done |
| B1.3 both `expected_failures` entries deleted | done (`expected_failures` is `{}`) |
| B1.4 handler-level rule run; `partial` reduced to the token-model sentence | done |
| B2.1 one attempt at the recorded-terms sequence, alone in a job; fallback `handler_applies` for both deposit handlers with the stated caveat | done (job `f9801e11…`, 2 TIMEOUT; fallback VERIFIED; caveat in the doc comment, the commentary and `partial`) |
| B2.2 assets-side token link per deposit handler, the failing case marked with both conditions | done in the `deposits` module by the orchestrator's instruction; cited by exact name, with verdicts, as the round-1 text allowed |
| B2.3 shares-side token link per deposit handler | done in `deposits`, cited by name |
| B2.4 `partial` names the legs by rule, carries the required sentence and the PDA sentence | done |
| B3 `never_errs` uses `amount > 0` in place of the bare assumption; doc comment, commentary, `partial` updated | done |
| B4 `partial` entry for property 1; header comment rewritten | done |
| Recorded verdicts re-earned on the changed build | done (job 3; sources compared) |
| Text invalidated by the property correction removed | done (module comment block, `partial`, commentary) |
| Handler-level property-2 rule back | done |
| Sequence: one more attempt, not more than one job | done |
| Exact-length accounts everywhere, what they leave out said once | done |
| `vault_solvent` re-run cited | done (`2c3643c9…`) |
| The seven `Commentary:` notes | all carried into the commentary |

Rebuttals: none were filed, and none was needed. One remark for the orchestrator, not a fault of
the module: the property list embedded in the round-2 generator brief still had the pre-correction
text of `redeem_not_short_beyond_rounding`; the module follows the authoritative file.

## Blocking feedback

None.

## Commentary notes

Commentary: `deposit_then_redeem_gives_no_profit` must appear in the report as PARTIAL, never as
verified. Beside it the report must say: (1) no rule runs two handlers; the direct rule timed out
in both rounds (round 2: job `f9801e11…`, which I read; round 1: job `a7404ba9…`, as the round-1
commentary and judge record it, not re-read by me) and has no verdict; (2) what is VERIFIED is the
bound in recorded terms, by a hand composition of nine rules; (3) the token side of the deposit
legs rests on five rules of the `deposits` unit; (4) for `process_deposit` with the vault's assets
account as the source the property is false under the token model.

Commentary: where the commentary says the two `deposits` rules are "both VIOLATED", add their
kinds as `deposits.status.json` has them:
`rule_deposit_rejects_vault_assets_account_as_source_process_deposit` is the `genuine issue` (the
guard the program lacks), `rule_deposit_takes_exactly_amount_process_deposit` is a `prover
limitation` (the harm needs a transfer the Token program refuses). The report should
cross-reference this property to that one finding and not count a second one.

Commentary: in the paragraph "No zero divisor is reachable on a successful path", add the exact
deposit's second conversion, which divides by the recorded shares: with `shares == 0 < assets` the
first conversion gives 0 shares and `mint_shares` refuses, so no successful path of either
sequence rule crosses a zero divisor.

Commentary: `redeem_can_exit` reads: one successful call exists per case, in the model, through
the token stand-ins; and the accounting function never refuses a solvent exit of
`0 < amount <= shares`. It must not read "every holder can always exit": that the handler accepts
every such call is not shown.

Commentary: keep, beside every token statement of properties 1 to 4 and the redeem leg of
property 5, that the token CPI functions are empty stubs in the shipped source and the verdicts
are about what the handler hands to them as the cvlr-solana models move it; keep "no rule says
whose shares are burned"; keep that calls passing extra, unread accounts and one on-chain account
in two positions (shared data) are outside the handler-level rules; keep that `vault_solvent` has
no base case, so "from a solvent vault" reads "if the vault was created solvent".
