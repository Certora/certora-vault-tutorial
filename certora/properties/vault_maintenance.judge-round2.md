VERDICT: REJECT

# vault_maintenance: judge review, round 2

Reviewed: `programs/vault/src/certora/specs/vault_maintenance.rs` (656 lines, 17 rules, read from
disk; sha256 `6f53f1887eefc89e11098531b55aaba501e73d662ba7395a199fadc2204365ca`, equal to the copy
in the last full job's sources), against `certora/properties/vault_maintenance.properties.json`
(authoritative), with `vault_maintenance.status.json`, `vault_maintenance.commentary.md` and the
round-1 verdict.

Also read: `judge.md`, `cvlr.md`, the reference `README.md`, `author.md` ("When a rule should
fail"), recipes K1 and K17; all of `lib.rs`, `state.rs`, `errors.rs`, `utils/`, `operations/`,
`loaders/`, `processor/{mod,update_reward,slash,deposit,deposit_exact,redeem_shares,spl_token_utils}.rs`;
`specs/invariants.rs`, `invariants/{cpi,pda,support}.rs`; `source_edits.json`; the round-2 generator
brief; `README.md` of the project; cvlr-solana 0.4.7 `token.rs`; the status files of `deposits`,
`redemption`, `protocol`, `invariant_rules`.

Prover half, checked myself (read-only):

* Last full job (round-2 job 5, `84d283deec0f4cfca560af67770a76cc`): FINISHED; it lists exactly the
  17 rule names of the module on disk; 13 VERIFIED, 4 VIOLATED, no TIMEOUT, no SANITY_FAILED;
  identical to `last_full_job.verdicts`. Its conf: `rule_sanity: basic`, `loop_iter: 2`, no
  `optimistic_loop`, `global_timeout: 3600`. The shared files and program files in the job's
  sources are byte-identical to the ones on disk (`invariants.rs`, `invariants/*.rs`, `state.rs`,
  `loaders/vault_loaders.rs`, the four handlers, `spl_token_utils.rs`, `vault_operations.rs`,
  `guards.rs`, `math.rs`).
* `cex` read for all four VIOLATED rules of job 5, for the two strict slash rules of job 1
  (`cf161e28...`) and for `probe_pda_derivation_error_reads_as_error` of job 3 (`ad885cce...`);
  `wait` read for jobs 1 to 4. Every value and trace the commentary quotes is what the prover shows.
* The last job's binary (`.certora_internal/26_12_22_01_54_03_51049507c4/certora_vault.so`, sha256
  as the commentary records) disassembled with the platform tools' `llvm-objdump`.

**What the REJECT is and is not.** I found no unsound green verdict, no harness-written logic, no
unjustified assumption and no rule weakened in place. The module cannot be stamped for one reason:
the arrangement of `slash_removes_exactly_the_amount` (two `prover limitation` markings, two weaker
companion rules, one `partial` entry, two comment blocks) rests on a path of the model that the
orchestrator removes at the next barrier (the generator's own request 1). An acceptance is final
and forbids any change to the module and its markings, so it would stamp a module that will not
ship in this form. Everything else is judged for good below: fifteen of the seventeen rule bodies
must be kept verbatim in round 3 whatever happens, the other two (the weaker companions) stay or go
by the outcome of one re-run. Round 3 also has a short list of text edits (status and commentary)
that need no job of their own.

## The spurious success of `process_slash`: I agree with the generator's diagnosis

Evidence I checked, in the order that convinces:

1. Counterexamples of `rule_slash_assets_decrease_by_amount` and
   `rule_slash_destination_receives_amount`, job 5 and job 1 (two builds, same shape): `amount` 1;
   call trace `process_slash` -> `SlashContext::load` -> `SlashContext::validate` ->
   `CVT_nondet_u64: '0'`, then straight to the rule's post-state read; no "transferring assets from
   vault" line; recorded assets 227 -> 227 (job 1: 23813 -> 23813), destination 9083 -> 9083 with
   `destination_is_vault_assets_account: 0` (job 1: 7977 -> 7977). A slash of 1 that reaches
   `vault_process_slash` changes the recorded assets (`del_token`), so the handler returned out of
   its validation and the rule's `.unwrap()` took the result for `Ok`.
2. The stand-in's branch: `arbitrary_derivation` (0x8b68 in the job-5 binary) calls the nondet,
   `jeq r0, 0x0` goes to `stb [r7+0x0], 0x1` (error byte 1, `InvalidSeeds`) and tag 1 (`Err`). So
   `CVT_nondet_u64 = 0` is the well-formed `Err(PubkeyError::InvalidSeeds)`: the round-1 cause (a
   malformed result of the old summary) is not what happens here.
3. The conversion: in `SlashContext::validate`, 0x52a0-0x5310, the error side reads the error byte
   (`ldxb r1, [r10-0x3f]`), shifts it left by 3, adds `0x15380` and loads the `ProgramError` tag
   (`ldxdw r1, [r2+0x0]`); I read the three 8-byte entries at 0x15380 from `.rodata`:
   `0x800000000000000c`, `0x800000000000000d`, `0x8000000000000011`. It stores the loaded word as
   the first word of the error and sets the outer result's tag (`stb [r7+0x11a], 0x2`).
   `process_slash` (0x7fe8-0x8040) tests that tag and copies the three words into its own return
   value. `Ok(())` of `Result<(), ProgramError>` is the niche `0x8000000000000018` (the constant
   the binary compares against, e.g. at 0x51f8). A loaded word the prover does not tie to the table
   can therefore be the bit pattern of `Ok(())`.
4. The probe of job 3: a function that can only return through `?` on a failed derivation, asserted
   to return `Err`, is VIOLATED with `CVT_nondet_u64: '0'`, `reads_as_error: '0'`.
5. Scope: the shift-and-load from a table occurs in the program's own code only in
   `SlashContext::validate` (once) and `DepositContext::validate` (twice) (and in
   `VaultError`'s `Debug`); I searched the disassembly. So `process_slash`, `process_deposit` and
   `process_deposit_exact` are the affected handlers, as the generator says;
   `process_update_reward` and `process_redeem_shares` are not.

Conclusion: in the model a failed derivation's error can read back as `Ok(())`; in the program that
path returns `Err(ProgramError::InvalidSeeds)`. It is an over-approximation of the model (an extra
"success" that changes nothing), so it cannot make a VERIFIED assertion wrong; it makes "a success
moved exactly X" rules fail, lets a vacuity check be met by a no-op, and could reach a probe of the
form `satisfy(result.is_ok())`. Which of the two loads the prover leaves unconstrained (the error
byte read back from the stack, or the table) is not separated, as the generator says; the module's
comment block states the table load as fact, which is one step more than the evidence. It does not
matter for the remedy.

**The round-1 judge was wrong on this point, and I say so explicitly:** "the barrier invalidates
both markings: the summary they rest on is no longer reached", "round 2 settles it (the spurious
path is gone)" and the prediction that all three strict rules would verify. The summary is indeed
no longer reached, but the path never needed a malformed result. Rebuttal 1 carries prover output
and is conceded in full.

**The orchestrator's decision (request 1, diverging failing branch in `invariants/pda.rs`) is the
right one of the two remedies offered:** it changes harness code only, and pruning a failed
derivation is what every `require*!` of the verified build already does to a failing check. Its
cost is that a rule of the form "a failed derivation returns `Err`" would be vacuous; this module
has none. With it the conversion code is unreachable, so it removes the path whichever load is the
unconstrained one, unless the imprecision sits in the read of the result's tag byte itself; the
counterexamples give no sign of that (the `Err` branch is taken exactly with the nondet 0), and
outcome N1 below covers it.

## judge.md points 1-9

### 1. What code is under test: no issue

The module defines no `fn` except its 17 rules (checked with a search for `fn`, `impl`,
`macro_rules`, `mock_fn`); it imports `vault_of` (the expression of `VaultInfo::get`, no program
logic) and the predicate `vault_solvent`.

| rules | bottom of the call | whose code |
|---|---|---|
| the 3 `rule_update_reward_*` | `crate::processor::process_update_reward` | program handler |
| `rule_jit_reward_booked_after_deposit_was_held_before_it`, `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` | `crate::processor::process_deposit`, then `crate::processor::process_update_reward` | program handlers |
| `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` | `crate::processor::process_redeem_shares` | program handler |
| `rule_jit_deposit_cannot_capture_reward_accounting` | `crate::operations::vault_deposit_assets`, `vault_update_reward`, `vault_redeem_shares` | program accounting functions; subject declared, cost stated |
| the 2 authority rules, the 3 strict slash rules, the 2 companions, the probe | `crate::processor::process_slash` | program handler |
| `rule_slash_accounting_*` (2) | `crate::operations::vault_process_slash` | program accounting function; subject declared, cost stated |

Munges and stand-ins, weighed for this module:

* `utils/guards.rs` (panicking `require*!`): every rule is call, `.unwrap()`, assert or satisfy. No
  `is_err()` rule. No issue.
* `math_certora` (zero divisor gives 0): no `mul_div` on the `update_reward` and `slash` paths. In
  the accounting sequence rule `0 < shares <= assets` keeps both divisors non-zero. In the two
  deposit-and-book rules a zero divisor (assets 0, shares not 0) yields 0 shares and
  `mint_shares(0)` panics, so no success crosses it; the pinned rules have constant non-zero
  divisors. No issue.
* Token stand-ins (`invariants/cpi.rs` over cvlr-solana `spl_transfer`, `spl_mint_to`, `spl_burn`,
  read): effect-preserving, no check, equal keys a no-op, insufficient source dropped, overflow of
  the destination panics. The balance assertions of this module (`update_reward` first conjunct,
  the destination rules, the deposit-and-book rules, the pinned redemption) are therefore not
  hollow; what they establish is the amount and the accounts the handler hands its token call. The
  shipped token functions are empty stubs; the caveat is in the commentary and must stay there.
* PDA stand-in (`invariants/pda.rs`): accepts or refuses any account. No assertion here rests on
  which address is derived. The two reachability witnesses cross it; see point 6.
* No summary file for this unit; the conf carries the setup summaries only, and
  `create_program_address` is no longer reached from the program.

### 2. Vacuity and over-assumption: no issue

* Assumptions in the module, all of them: `vault_solvent` and `pre_shares > 0` in the accounting
  sequence rule (the proved invariant, seven steps VERIFIED on this shared code, job `2c3643c9...`
  read in `invariant_rules.status.json`; and the property's own precondition); the pins
  `8 / 10 / balance 80` of the reachability rule and `11 / 84` of the pinned redemption rule. A pin
  in a `satisfy` rule only narrows the existence claim. The pin of the VIOLATED redemption rule is a
  pre-state whose reachability is the marking's `pre_state`, checked under point 8. No lemma, no
  arithmetic fact assumed. Every other rule assumes nothing.
* No SANITY_FAILED in job 5. For the rules through `process_slash` and `process_deposit` that
  verdict can be met by the spurious no-op alone, which the commentary says. The real paths are
  shown by the two witnesses: `rule_slash_can_book_and_pay_a_nonzero_amount` (reached; requires
  recorded assets lower and destination higher, which the no-op cannot produce) for every
  `process_slash` rule, and `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit`
  (reached; requires 3 shares minted, 84 booked, 4 taken) for the guarded assertion of
  `rule_jit_reward_booked_after_deposit_was_held_before_it`: same two calls, a pre-state that
  satisfies both guards.

### 3. Assertion weaker than the property: no rule weakened; two exclusions to state in `partial`

* `update_reward_books_the_vault_balance`, `slash_only_by_slash_admin`: each conjunct asserted as
  the text states it. No issue.
* `slash_removes_exactly_the_amount`: the three strict rules are the text, with equalities over
  `NativeInt` built from `u64`s; the destination rule's guard is the property's own exclusion. The
  two weaker rules are declared weaker and stand beside the strict ones. No issue as a formulation.
* `reward_not_capturable_by_just_in_time_deposit`: the strict assertion (`redeem_paid <=
  deposit_took`; redeemer's balance `<=` before `+ 4`) is the text's last sentence, no tolerance.
  `rule_jit_reward_booked_after_deposit_was_held_before_it` leaves two cases out of its assertion:
  - `shares_after_deposit == pre_shares`. No execution of the program is in it: a successful
    `vault_deposit_assets` goes through `mint_shares`, which requires a non-zero amount and adds it
    with `checked_add`. Accepted; the guard stays.
  - the depositor's assets account has the key of the vault assets account. The rule says nothing
    there, and the reason the module and the commentary give ("a successful `process_redeem_shares`
    into that account is refused by its `SelfTransfer` guard, so the case is not part of the
    sequence") is not right: the property does not say the redemption pays the account the deposit
    was made from, and a redemption into any other account passes that guard. What actually closes
    the case is the `deposits` component: `process_deposit` lacks the comparison
    (`rule_deposit_rejects_vault_assets_account_as_source_process_deposit`, genuine issue), and the
    harm needs the Token program to accept a transfer out of the vault's own account on the
    depositor's authority. This is an exclusion by the author's judgement, so by judge.md point 3
    the mapping must say it: text edit T2 below. It does not touch the finding, whose instance has
    distinct accounts (the reachability rule requires it of its witness).

### 4. Coverage: no issue

All four titles are in `property_rules`; the rule lists equal the module's rules (17 = 17). Every
handler a property names is driven at handler level: `process_update_reward` (3 rules),
`process_slash` (8), and for the sequence `process_deposit` + `process_update_reward` (2 rules) and
`process_redeem_shares` (1). The parts left to other units are named with rules I can see:
`deposits`: `rule_deposit_token_movements_shares_process_deposit` (VERIFIED);
`redemption`: `rule_redeem_handler_applies_vault_redeem_shares`,
`rule_redeem_pays_the_redeemer_the_recorded_decrease`,
`rule_deposit_then_redeem_gives_no_profit_accounting_deposit` (all VERIFIED in the accepted
round-2 status); `protocol`: the three slash rules cited (present, VIOLATED there). The statuses the
commentary quotes for them are round-1 statuses: text edit T4.

### 5. Loops: no issue

`loop_iter` 2, no `optimistic_loop` (conf read). No trip count bounded. Every handler rule ends in
`core::mem::forget(account_array)`.

### 6. Satisfy rules: two witnesses, both acceptable; one declaration missing from `partial`

Both are witness rules in K1's sense (call, `.unwrap()`, `cvlr_satisfy!` of an effect), beside
assertion rules, never a property's only rule, and neither is mapped to an acceptance claim.

* `rule_slash_can_book_and_pay_a_nonzero_amount`: a non-vacuity witness of the real path of
  `process_slash`. Crosses the PDA stand-in and the transfer stand-in; declared in the commentary.
  Accepted.
* `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit`: the first two steps of the attack
  for one instance. It crosses `DepositContext`'s two `check_vault` calls (a success for some
  derived addresses, not for the canonical ones) and the transfer and mint stand-ins (no owner or
  authority check). The commentary says so; the `partial` entry and the marking that leans on this
  witness do not. cvlr.md: "when it does not [avoid them], say which one the success went through".
  Text edit T1. I accept the witness with that declaration: the handler's own computation on the
  path (3 shares for 4 at 8 / 10, the booking of 84) is the program's and is what the finding
  needs; the canonical accounts of a properly created vault are among the accounts the stand-in
  accepts.

No probe is marked expected-to-fail, so no control is owed.

### 7. `clog!` discipline: no issue

Every asserted or satisfied value is logged before its use in all 17 rules, including the composed
booleans (`reached`, `booked_and_paid`, `nothing_changed`, `booked_and_paid_amount`) and, in the
two deposit-and-book rules, the recorded assets and the balance of account 1 before the deposit
(the unbooked reward the round-1 judge asked to see). The four counterexamples show only `u64`s in
range and two `bool`s as 0; no `Imprecision detected` line.

### 8. Expected failures

* `rule_jit_deposit_cannot_capture_reward_accounting`, `genuine issue`: **agreed.** Counterexample
  read: 8 / 10, deposit 4 mints `floor(4*8/10)` = 3 (11 / 14), booking to 53, redemption of 3 pays
  `floor(3*53/11)` = 14 (8 / 39), 14 > 4; recomputed by hand against `convert_assets_to_shares` and
  `convert_shares_to_assets`; `del_token`'s solvency check passes. No stand-in, summary, narrow
  field or zero divisor on the path; not a degenerate point. The marking now separates what the
  rule shows from what makes it a capture and refers to the handler-level rules, as round-1
  Blocking 2 required.
* `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned`, `genuine issue`:
  **agreed, as the last link of a chain, not alone.** Counterexample read: 11 / 84, redemption of
  3, redeemer's balance 7 -> 29, vault 8 / 62, trace with "burning shares" and "transferring assets
  from vault"; 22 = `floor(3*84/11)`; no derivation on the path. Taken alone, a holder of 3 of 11
  shares of a vault recording 84 is owed 22; the defect is that those 3 shares cost 4 one
  instruction earlier while 70 of the 84 were already in the vault assets account. The `reason`
  says this through its references to the reachability rule and the lemma; Commentary A asks for
  the sentence itself. Pre-state checked against the code: 0 / 0, `process_deposit(8)` at par
  (8 / 8), two tokens arrive and are booked (8 / 10), 70 arrive (balance 80), `process_deposit(4)`
  (11 / 14, balance 84), `process_update_reward` (11 / 84), `process_redeem_shares(3)` pays 22;
  every guard on the way admits it (`DepositContext`/`RedeemSharesContext` with the vault's
  recorded accounts, a signing authority, `SelfTransfer` satisfied by the user's own account,
  `vault_update_reward` given a balance not below the recorded assets). Who acts is stated: one
  unprivileged signer, no authority the vault records, the Token program to specification, a
  reward in the vault assets account before it is booked (the README's "reward that is accumulated
  in the vault asset account"; `process_update_reward` "is permissionless"). The harm needs nothing
  the chain refuses. The seam (the redemption rule and the reachability rule share the recorded
  state, not an execution) is stated in `partial` and in the marking, and what crosses it is
  straight-line: the redemption validates the same vault, mints, vault assets account, signer and
  token program the deposit validated; the amount paid depends on the recorded state alone.
* `rule_slash_assets_decrease_by_amount`, `rule_slash_destination_receives_amount`,
  `prover limitation`: **kind agreed** (see the diagnosis above): a path the model admits and the
  program does not have; no guard of the program is missing here, so it is not a finding and not
  "both". The strict rules were kept and nothing was assumed away, which is right. The markings
  describe the build that the next barrier changes, so they cannot be final: Blocking 1.
* Opposite direction (a false property formulated to pass): none found. The three properties with
  green strict rules hold on the code as I read it; the property that does not hold has two
  failing rules and no rule inverted.

### 9. Granularity: no issue

One rule per conjunct; the joint companion rule asserts one disjunction and logs both disjuncts.

## Per property

### `update_reward_books_the_vault_balance`: accepted for good

Three handler-level rules, nothing assumed, each the text of one conjunct, all VERIFIED; no
derivation on the path, so neither the spurious success nor the round-3 barrier touches them.
**Keep the three rule bodies verbatim.** No `partial` entry is needed. The commentary's caveat on
the first conjunct (the balance read is the stand-in; the shipped function returns `Ok(0)`) stays.

### `reward_not_capturable_by_just_in_time_deposit`: accepted for good; text edits only

The verdict "the attack occurs" is established to the extent this run can establish it, and the
gap is stated:

* over every solvent vault with outstanding shares, on the accounting functions
  (`rule_jit_deposit_cannot_capture_reward_accounting`, VIOLATED);
* that the reward booked after a deposit was in the vault assets account before it, on the
  handlers, for every pre-state (`rule_jit_reward_booked_after_deposit_was_held_before_it`,
  VERIFIED). This is what round-1 point 3 found missing: the accounting rule's free argument is now
  tied to a token balance that exists before the deposit;
* one handler-level instance in two pieces meeting at recorded 11 / 84
  (`rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit`, reached, and
  `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned`, VIOLATED).

The three-handler rule was attempted as round-1 Blocking 1 specified (pinned form, alone, exact
length array, every balance free) and timed out at the 60-minute limit (job 2 read: TIMEOUT,
"splits attempted 41, 12 % proved", path count about 2^33); its removal is what Blocking 1
prescribed for that outcome. I do not ask for another attempt: a `satisfy` form of the same three
calls is the same query, and any other split leaves one seam too. The split goes beyond what
Blocking 1 required and all its pieces have verdicts.

**Keep all four rule bodies verbatim in round 3**, including the two guards of the lemma. After
the barrier the guard `shares_after_deposit != pre_shares` no longer excludes any path of the
model either; it stays (it costs nothing, and removing it would change a rule in the last round
for no gain in what the verdict means). Both markings stay `genuine issue`. The `partial` entry
stays, with text edits T1 and T2.

### `slash_only_by_slash_admin`: accepted for good

Two handler-level rules, nothing assumed, each conjunct read before the call and asserted after a
success. Both checks precede the derivation (`Signer::try_from` in `load`; `require_eq!` on
`slash_admin` first in `validate`), so the verdicts hold on real and spurious successes alike, and
the real path is witnessed (point 2). **Keep both rule bodies verbatim.** The commentary's note
that "the vault" is account 0 as passed, with the `protocol` rule cited, stays.

### `slash_removes_exactly_the_amount`: strict rules right; the rest waits for one re-run

* The three strict rules are the property as stated. Keep them verbatim in every outcome.
* As a fallback the present arrangement is acceptable: the two strict rules VIOLATED only through
  the spurious no-op and marked `prover limitation`; `rule_slash_books_and_pays_amount_or_changes_nothing`
  and `rule_slash_assets_unchanged_or_decrease_by_amount` VERIFIED and carrying the conjuncts
  without that case; the witness reached; the two `vault_process_slash` rules VERIFIED; `partial`
  saying what no rule establishes. But it is a fallback: the barrier removes the path, and the
  property must then be re-judged on the strict rules. What round 3 does in each outcome is
  Blocking 1.
* What the present verdicts already tell about the outcome: the joint companion rule is VERIFIED
  over every path of the model, and on a path through `vault_process_slash` with `amount > 0` the
  recorded assets change, so its second alternative holds there: every real success with a
  destination other than account 1 already satisfies both strict equalities. I expect the strict
  rules to verify once the no-op is gone. A prediction, as the round-1 judge's was.

## Round-1 feedback: item by item

| item | status |
|---|---|
| Blocking 1: re-add the three-handler rule, pinned, alone, exact-length array, balances free, unbooked reward logged | **done**: job 2, TIMEOUT at 60 minutes (read); removed as prescribed; job link, limit and array recorded in `partial`; body kept in the commentary. Beyond the item: the split, with verdicts. |
| Blocking 2: the accounting rule's marking separates what the counterexample shows from what makes it a capture; `partial` gets the same sentence | **done** (`reason`, `pre_state`, `partial` read) |
| Blocking 3: delete the two `prover limitation` entries, re-run the strict rules unchanged; if still VIOLATED read from scratch and do not reuse the old reason | **done, and its expectation rebutted with prover output** (jobs 1, 3, 5; disassembly). Conceded; the round-1 judge's diagnosis was incomplete and its prediction wrong. New reason written from the new counterexamples; `rule_slash_destination_unchanged_or_receives_amount` replaced by the stronger joint rule; comment blocks rewritten. |
| Sanity of the three slash rules that verified in round 1 to be re-read | **done**: no SANITY_FAILED; the generator also noticed that the vacuity check can be met by the no-op and added the witness, which is the right answer |
| Exact-length arrays; header comment and "Shape" paragraph updated | **done** |
| Stale text about the old summary corrected; `invariants/pda.rs` listed as a stand-in with its cost | **done** |
| Commentary 1 (shipped `spl_token_account_amount` returns `Ok(0)`) | **done**, at the property |
| Commentary 2 (account 0 is not checked to be a vault; cite `protocol`) | **done** |
| Commentary 3 (account 1 tied to the vault only by the PDA check; excluded case reported in `protocol`) | **done** |
| Commentary 4 (what the exploit requires; not a rounding effect, with the rule) | **done** |
| Commentary 5 (name the other units' rules with verdicts) | **done with round-1 statuses**; to refresh, T4 |
| Commentary 6 (equal keys share no data in the model) | **done** |
| Commentary 7 (external destructors) | **done** |

On the generator brief's "no `prover limitation` entry for a rule that has a verdict": the
generator followed the other instruction of the same brief, said so at the top of its commentary,
and my brief resolves it the same way. Not a fault.

## Blocking feedback

### Blocking 1. `slash_removes_exactly_the_amount` must be re-run on the changed stand-in and its arrangement settled by the outcome

After the orchestrator's change to `invariants/pda.rs`:

**Step 1.** Change nothing in the module. Submit one `--rule` job with the three strict rules,
`rule_slash_assets_decrease_by_amount`, `rule_slash_shares_unchanged`,
`rule_slash_destination_receives_amount`, and with `rule_slash_can_book_and_pay_a_nonzero_amount`.
Read the vacuity verdict of each before its assertion's.

**Outcome V: the three strict rules VERIFIED, none SANITY_FAILED, the witness reached.**
* Delete `rule_slash_assets_unchanged_or_decrease_by_amount` and
  `rule_slash_books_and_pays_amount_or_changes_nothing` from the module and from `property_rules`
  (they are then implied by the strict rules).
* Delete the `expected_failures` entries of `rule_slash_assets_decrease_by_amount` and
  `rule_slash_destination_receives_amount`.
* Delete the `partial` entry of `slash_removes_exactly_the_amount`.
* Keep, bodies verbatim: the three strict rules; `rule_slash_can_book_and_pay_a_nonzero_amount`
  (the witness that the verdicts are not met by zero slashes only);
  `rule_slash_accounting_assets_decrease_by_amount` and
  `rule_slash_accounting_transfers_exactly_amount` (supporting rules with a declared subject).
* Comments only: delete the block "Why two strict rules are VIOLATED in this build ..." and reword
  "Then rules that stand BESIDE ..." to what remains; in the doc comments of the witness, of
  `rule_jit_reward_booked_after_deposit_was_held_before_it` and of
  `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit`, replace "the model's spurious
  success" by the reason that holds without it (a successful deposit always mints at least one
  share); correct the `SelfTransfer` sentence as T2 says.
* Commentary: keep the account of the spurious success as history (what round 2 found, jobs 1, 3
  and 5, the disassembly, how the barrier removed it), because it explains verdicts of other
  components' earlier rounds; say that the round-3 run shows it gone.

**Outcome N1: a strict rule is VIOLATED again with the same shape** (the trace ends in
`SlashContext::load`/`validate`, no "transferring assets from vault" line, state unchanged for a
non-zero `amount`).
* Keep the module's rules as they are now, all 17, bodies verbatim.
* Keep both markings as `prover limitation`; rewrite `reason` and `pre_state` from the round-3
  counterexample (job link, values, the stand-in as it then is, and that the diverging branch did
  not remove the path), not from round 2's.
* Keep the `partial` entry, updated; keep the comment blocks, corrected to say that which load is
  unconstrained is not known.
* Say at the top of the commentary that the remedy did not work. This arrangement is then the
  final one for the property and I judge it acceptable as described under the property above.

**Outcome N2: a strict rule is VIOLATED with a different shape** (the transfer's log line is on
the trace, or the state changed by something other than `amount`, or the keys of accounts 1 and 2
coincide where the rule excludes it).
* It is a new counterexample on a real path. Read it from scratch: the keys of accounts 0, 1, 2,
  every logged value, each line of the trace.
* Keep the strict rules and both companions, bodies verbatim; do not weaken or guard anything.
* Decide the kind as the generator brief's "Handling results" says: something the Token program
  refuses and the model admits is `prover limitation`; a check the program itself should make is
  `genuine issue`, with the pre-state's reachability and who acts (the signer here is the
  `slash_admin` the vault records). Rewrite `partial` for what the companions still establish.
* Say at the top of the commentary that this outcome was not expected and why (the joint
  companion rule is VERIFIED today over every real path with distinct keys).

**In every outcome:** if `rule_slash_can_book_and_pay_a_nonzero_amount` is no longer reached, or
any `process_slash` rule is SANITY_FAILED, no real success of `process_slash` exists in the model
any more; then no slash verdict of that run is evidence, the cause is in the model (the stand-in on
the path), nothing is marked as an availability finding, and the top of the commentary says so with
the job link.

**Step 2.** The last job is a full run of the module as handed over; it must give all rules a
verdict (15 rules in outcome V, 17 otherwise). `status.json` (`property_rules`,
`expected_failures`, `partial`, `last_full_job`) and the commentary's table are rewritten for that
job, with the module's new sha256.

### Rule bodies that must be kept verbatim in round 3 (judged for good)

`rule_update_reward_assets_equal_vault_assets_account_balance`,
`rule_update_reward_assets_not_lower`, `rule_update_reward_shares_unchanged`,
`rule_jit_deposit_cannot_capture_reward_accounting`,
`rule_jit_reward_booked_after_deposit_was_held_before_it` (both guards included),
`rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit`,
`rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned`,
`rule_slash_authority_is_signer`, `rule_slash_authority_is_slash_admin`,
`rule_slash_assets_decrease_by_amount`, `rule_slash_shares_unchanged`,
`rule_slash_destination_receives_amount`, `rule_slash_can_book_and_pay_a_nonzero_amount`,
`rule_slash_accounting_assets_decrease_by_amount`,
`rule_slash_accounting_transfers_exactly_amount`.

The two `genuine issue` markings and the `partial` entry of
`reward_not_capturable_by_just_in_time_deposit` are kept, with the text edits below. No rule is to
be added in round 3. The rules through `process_deposit` are re-run by the full run only; their
verdicts are expected unchanged (`rule_jit_reward_booked_after_deposit_was_held_before_it`
VERIFIED, the reachability rule reached). If one differs, the rule is not edited: the difference
is reported at the top of the commentary with the counterexample, and the two `genuine issue`
markings are kept only if the reachability rule is still reached (without its witness the pinned
redemption rule's marking loses the link to the deposit and must say so).

### Text edits required in round 3 (status file, commentary, comments; no job of their own)

T1. `partial` of `reward_not_capturable_by_just_in_time_deposit`, and the `reason` of
`rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` where it cites the
reachability rule: add that the witness goes through `DepositContext`'s two PDA checks under the
stand-in (a success for some derived addresses, not shown for the canonical ones) and through the
transfer and mint stand-ins (no owner or authority check).

T2. Same `partial` entry: add that
`rule_jit_reward_booked_after_deposit_was_held_before_it` asserts nothing when the depositor's
assets account has the key of the vault assets account, and why that case is left out: the deposit
then moves no token in the model; `process_deposit` lacks the comparison
(`deposits`: `rule_deposit_rejects_vault_assets_account_as_source_process_deposit`, genuine
issue), and the harm needs the Token program to accept a transfer out of the vault's own account
on the depositor's authority. Remove the claim that the redemption's `SelfTransfer` guard takes
the case out of the sequence, in the module's doc comment and in the commentary (two places: the
lemma's section and "What the narrowing to the accounting functions costs"): a redemption into a
different account passes that guard.

T3. Update the `partial` entry's and the markings' job references to the round-3 full job where
they quote a verdict of this module.

T4. Commentary: replace the round-1 statuses quoted for other components by their final ones
(`deposits` and `redemption` are closed: `rule_deposit_takes_exactly_amount_process_deposit` is
VIOLATED there and marked `prover limitation`, the finding being carried by
`rule_deposit_rejects_vault_assets_account_as_source_process_deposit`; the three `redemption`
rules are VERIFIED), and cite `protocol`'s rules with the statuses of its last accepted round.

## Commentary notes (what the report must say beside a verdict)

Commentary A: beside `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned`,
say in one sentence that its violation alone is not the defect (3 of 11 shares of a vault recording
84 are owed 22); the defect is the chain: those 3 shares were minted for 4 by a deposit made while
70 of the 84 were already in the vault assets account and not booked, and booking is
permissionless. The report should present the finding once, with the accounting rule as its
general statement, the lemma as what ties the booked reward to the pre-deposit balance, and the
two pinned rules as its handler-level instance.

Commentary B: the finding's stated limits, all of which the commentary has and the report must
keep: no rule runs the three handlers in one execution (timeout at 60 minutes, job 2); the
handler-level instance is one state; the token movements are the stand-ins' (the shipped token
functions are empty stubs), so the finding is about what the vault records and the amounts it
hands its token calls; the source comment in `processor/update_reward.rs` ("IRL it should be
limited to once per epoch") shows the instruction is known to be unfinished, and a once-per-epoch
limit alone would not remove the capture.

Commentary C: beside every VERIFIED verdict through `process_slash` and `process_deposit`, the
report says that the PDA check accepts any account under the stand-in (after the barrier: that a
failed derivation is pruned like any failing check), so "the vault assets account" in the slash
rules is account 1 as passed; the `protocol` rules cited in the commentary carry what that leaves
open.

Commentary D: in outcome V the report should still record, once, that round 2 found a failed
derivation's error reading as `Ok(())` in the model, which handlers it affected, and that verdicts
of those handlers recorded before the barrier could have had their vacuity check met by a no-op.
