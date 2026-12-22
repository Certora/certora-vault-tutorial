VERDICT: ACCEPT

# vault_maintenance: judge review, round 3 (final)

Reviewed: `programs/vault/src/certora/specs/vault_maintenance.rs` (576 lines, 15 rules, read from
disk; sha256 `800960cfe2520f95c13dac42c53d86c037fbbdbde69543a231a9f3e13c893c12`, equal to the copy
in the last full job's sources and to the value the commentary records), against
`certora/properties/vault_maintenance.properties.json` (authoritative), with
`vault_maintenance.status.json`, `vault_maintenance.commentary.md`, and the round-1 and round-2
verdicts.

Also read: `judge.md`, `cvlr.md`, the reference `README.md`, `author.md` ("When a rule should
fail"), `properties.md`, recipes K1, K6, K7, K17; all of `lib.rs`, `state.rs`, `errors.rs`,
`constants.rs`, `instruction.rs`, `utils/{guards,math}.rs`, `operations/*.rs`,
`loaders/{utils,vault_loaders}.rs`, `processor/{mod,update_reward,slash,deposit,redeem_shares,spl_token_utils}.rs`;
`specs/invariants.rs`, `invariants/{cpi,pda,support}.rs`; `source_edits.json`,
`dependency_moves.json`; the project `README.md`; cvlr-solana 0.4.7 `token.rs` and `layout.rs`,
cvlr-nondet 0.6.4 `havoc.rs`; the status files of `deposits`, `redemption`, `protocol`,
`fee_deposits`, `invariant_rules`.

Prover half, checked myself (read-only):

* Last full job (round-3 job 2, `b978442bd04946f0ae90e7d27ea2327a`): FINISHED. It lists exactly
  the 15 rule names of the module on disk. 13 VERIFIED, 2 VIOLATED, no TIMEOUT, no SANITY_FAILED;
  identical to `last_full_job.verdicts`. Its `run.conf`: `rule_sanity: basic`, `loop_iter: 2`, no
  `optimistic_loop`, `global_timeout: 3600`, only the setup's summaries file. I unpacked the
  job's sources and compared the whole `programs/vault/src` tree with the tree on disk: no file
  differs (module, `invariants.rs`, `invariants/{cpi,pda,support}.rs`, every program file, both
  `Cargo.toml`). The local binary's sha256 is the one the commentary records.
* `cex` read for both VIOLATED rules of that job. Every value the status file and the commentary
  quote is what the prover shows (accounting rule: 8 / 10, deposit 4 mints 3, booking to 53,
  redemption pays 14, vault 8 / 39; pinned redemption: 11 / 84, redeemer's balance 5 -> 27, vault
  8 / 62, trace `process_redeem_shares` -> `RedeemSharesContext::load` -> `validate`, "burning
  shares", "transferring assets from vault"). All logged values are `u64`s inside their type; no
  `Imprecision detected` line; the eight account lengths of the second counterexample are
  plausible (226 for the vault, 165 / 166 for the token accounts).
* Round-3 job 1 (`fa564fecdfa94431a513f5d10e649101`): FINISHED, the four rules the round-2 plan
  named, all VERIFIED. Its sources hold the round-2 module (sha256 `6f53f188...`, equal to
  `git show HEAD:`) and the `pda.rs` and `cpi.rs` that are on disk now. So step 1 ran on the
  unchanged module and the changed stand-in, as prescribed.
* `vault_solvent` re-run on the final shared code (`5347e7b11e7f4b5a9689d2b68e13b614`): FINISHED,
  seven steps VERIFIED.
* Round-2 job 2 (`f7ef3c7363a94209885127e7c607bd1c`): the three-handler rule, TIMEOUT ("splits
  attempted 41, 12 % proved", path count about 2^33), as `partial` says.
* The other units' re-run jobs (`f33a19f5...` protocol, `cf73f3d3...` deposits, `05e5d164...`
  redemption): FINISHED; the nine rules this unit's commentary cites have the verdicts it quotes.

**What the ACCEPT rests on.** The round-2 verdict judged thirteen things for good and left one
open: the arrangement of `slash_removes_exactly_the_amount`, to be settled by one re-run on the
changed PDA stand-in. The re-run gave outcome V. The module now states that property by its three
strict handler-level rules, all VERIFIED with nothing assumed, and the fallback (two weaker
companions, two `prover limitation` markings, one `partial` entry) is gone. I compared the two
modules mechanically: the fifteen remaining `#[rule]` functions are byte-identical to the
round-2 ones, two rules are removed, none is added, the `use` lines are unchanged, and every
other difference is a comment the plan asked to change. I re-derived points 1-9 from the source
rather than from the round-2 verdict and found no unsound green verdict, no harness-written
logic, no unjustified assumption, no weakened rule, and both expected-failure markings are
supported by counterexamples I read.

## judge.md points 1-9

### 1. What code is under test: no issue

The module defines 15 functions, all `#[rule]`s (15 `fn`, 15 `#[rule]`, no `impl`, no
`macro_rules`, no `mock_fn`, no `unsafe`). It imports `vault_of` (the expression of
`VaultInfo::get` without the validation; no program logic), the predicate `vault_solvent` and the
macro `certora_handler_accounts!` (one `cvlr_new_account_info()` per position).

| rules | bottom of the call | whose code |
|---|---|---|
| 3 `rule_update_reward_*` | `crate::processor::process_update_reward` | program handler |
| `rule_jit_reward_booked_after_deposit_was_held_before_it`, `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` | `crate::processor::process_deposit`, then `crate::processor::process_update_reward` | program handlers |
| `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` | `crate::processor::process_redeem_shares` | program handler |
| `rule_jit_deposit_cannot_capture_reward_accounting` | `crate::operations::vault_deposit_assets`, `vault_update_reward`, `vault_redeem_shares` | program accounting functions; subject declared in the doc comment and the commentary's table, cost stated (K7) |
| 2 authority rules, 3 strict slash rules, the witness | `crate::processor::process_slash` | program handler |
| 2 `rule_slash_accounting_*` | `crate::operations::vault_process_slash` | program accounting function; subject declared, cost stated |

Munges and stand-ins, weighed for this module:

* `utils/guards.rs` (`require*!` panics under `certora`): every rule is call, `.unwrap()`, then
  assert or satisfy. There is no `is_err()` rule, so no rule is vacuous on a refusal. No issue.
* `math_certora` (`NativeInt::muldiv`, 0 on a zero divisor): `process_update_reward` and
  `process_slash` call no `mul_div`. In the accounting sequence rule `0 < shares <= assets` keeps
  both divisors non-zero. In the two deposit-and-book rules a zero divisor yields 0 shares and
  `Vault::mint_shares(0)` panics, so no success crosses it; the pinned rules divide by 10 and 11.
  No verdict of this module goes through a zero divisor.
* Token stand-ins (`invariants/cpi.rs`, read; over cvlr-solana `spl_transfer`, `spl_mint_to`,
  `spl_burn`, read): effect-preserving, so the balance assertions here are not hollow (the
  transfer moves `amount` between the two accounts the handler passes; equal keys are a no-op; an
  insufficient source is dropped; a destination overflow panics). Every one of those departures
  removes or keeps executions the Token program would also refuse, or adds successes, so a
  success-implies assertion stays sound. What such a verdict establishes is the amount and the
  accounts the handler hands its token call: the shipped functions are empty stubs. The
  commentary says so at each place; see Commentary 1.
* PDA stand-in (`invariants/pda.rs` as changed at the barrier, read): `Ok` of an arbitrary
  address. Successes of the program are a subset of successes of the model (a real derivation
  that succeeds yields one of the addresses the stand-in can return; one that fails makes the
  handler return `Err`, which is not a success). So removing the `Err` branch cannot make a
  success-implies assertion pass wrongly. No assertion here rests on which address is derived.
  The two witnesses cross it and say so (point 6).
* No summary file for this unit. The conf carries the setup's summaries only;
  `create_program_address` is not reached from the program.
* The four functions the prover treated as external are destructors of `AccountInfo` clones. No
  rule reads what they would write, and the rules' post-state borrows succeed (no SANITY_FAILED,
  two witnesses reached), so the handlers' own `RefMut`s are released by analyzed code.

### 2. Vacuity and over-assumption: no issue

* The module has seven `cvlr_assume!`s: `vault_solvent` and `pre_shares > 0` in the accounting
  sequence rule (the proved shared invariant, seven steps VERIFIED on the final shared code, no
  base case because no instruction creates a vault; and the property's own precondition); the
  pins 8 / 10 / balance 80 of the reachability rule; the pins 11 / 84 of the pinned redemption
  rule. The rule that assumes the invariant is VIOLATED, so the assumption supports no green
  verdict. A pin in a `satisfy` rule only narrows an existence claim. The pin of the VIOLATED
  redemption rule is a pre-state whose reachability the marking gives (point 8). The ten other
  rules assume nothing. No lemma, no arithmetic fact assumed.
* No SANITY_FAILED. Since the barrier the vacuity verdict of a rule through `process_slash` or
  `process_deposit` can no longer be met by a failed derivation read as `Ok(())`. It could still
  be met by a slash of 0 alone, and the reached witness
  `rule_slash_can_book_and_pay_a_nonzero_amount` (non-zero amount, distinct keys, recorded assets
  lower, destination higher) shows the path through `vault_process_slash` and the transfer
  exists; it also shows the guarded assertion of `rule_slash_destination_receives_amount` is
  reachable. The reached `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` does the
  same for both guards of `rule_jit_reward_booked_after_deposit_was_held_before_it` and for a
  booking of a non-zero reward by `process_update_reward`.

### 3. Assertion weaker than the property: no rule weakened

* `update_reward_books_the_vault_balance`: three conjuncts, three assertions, each the text
  (`post_assets == post_balance`, `post_assets >= pre_assets`, `post_shares == pre_shares`).
  Checked against `vault_update_reward`: a success leaves `assets == new_amt` and never writes
  `shares`.
* `slash_only_by_slash_admin`: both conjuncts read before the call and asserted after a success.
* `slash_removes_exactly_the_amount`: `post_assets + amount == pre_assets`,
  `post_shares == pre_shares`, `post_destination == pre_destination + amount` over `NativeInt`
  built from `u64`s; equalities, no tolerance. The only guard is the property's own exclusion
  ("when the destination is not the vault assets account"), taken as a difference of the keys of
  accounts 2 and 1. The two rules deleted in round 3 were weaker than these and implied by them,
  so nothing strict was replaced: the strict rules were never removed, they failed in round 2 for
  a cause in the model, and they verify now.
* `reward_not_capturable_by_just_in_time_deposit`: `redeem_paid <= deposit_took` and
  "redeemer's balance `<=` before `+ 4`", no tolerance; both are the text's last sentence. The
  lemma leaves two cases out of its assertion. `shares_after_deposit == pre_shares` holds for no
  successful deposit (`mint_shares` requires a non-zero amount and adds it with `checked_add`).
  The equal-keys case (account 4 has the key of account 1) is an exclusion by the author's
  judgement, and `partial` now says so with the reason, as point 3 requires.
* Tolerances: no rule of this module permits a loss or a rounding.

### 4. Coverage: no issue

Checked mechanically: the four titles of the property file are the four keys of
`property_rules`; the 15 mapped rules are the 15 rules of the module, each mapped once; the 15
verdicts of `last_full_job` are the same set; the two non-VERIFIED rules are exactly the two keys
of `expected_failures`. Every handler a property names is driven at handler level:
`process_update_reward` (3 rules and inside 2 more), `process_slash` (6), `process_deposit` (2),
`process_redeem_shares` (1). The parts the commentary leaves to other units are rules I can see,
with the verdicts it quotes (prover half above). The one property not mapped in full has a
`partial` entry whose reason I accept (per property below).

### 5. Loops: no issue

`loop_iter` 2, `optimistic_loop` off (read from the job's conf). No trip count is bounded by an
assumption. No rule stopped on an unwinding assertion.

### 6. Satisfy rules: two witnesses, both acceptable

Both are K1 witness rules (call, `.unwrap()`, `cvlr_satisfy!` of an effect), each beside
assertion rules of the same property, neither a property's only rule, neither mapped to an
acceptance claim, neither marked expected-to-fail (so no control is owed; a reached witness is
its own control).

* `rule_slash_can_book_and_pay_a_nonzero_amount`: reached in both round-3 jobs. Crosses the PDA
  stand-in and the transfer stand-in; the commentary declares both. No `mul_div` on the path.
* `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit`: reached. Crosses
  `DepositContext`'s two `check_vault` calls and the transfer and mint stand-ins; declared in the
  rule's doc comment, in `partial` and in the marking that leans on it (round-2 T1, done).
  Divisor 10, no zero-divisor path. I accept it as the round-2 judge did: the computation on the
  path that the finding needs (3 shares for 4 at 8 / 10, the booking of 84) is the program's, and
  the canonical accounts of a properly created vault are among those the stand-in accepts.

### 7. `clog!` discipline: no issue

Every value an assertion or a `satisfy` reads is logged before it, including the composed
booleans (`reached`, `booked_and_paid`, `destination_is_vault_assets_account`,
`depositor_account_is_vault_assets_account`, `authority_is_signer`, `authority_is_slash_admin`).
Both counterexamples are readable from the log alone. No assertion over an enum discriminant or a
bitfield.

### 8. Expected failures: both markings agreed, `genuine issue`

* `rule_jit_deposit_cannot_capture_reward_accounting`: agreed. Counterexample read and recomputed
  against `convert_assets_to_shares` / `convert_shares_to_assets`: `floor(4*8/10)` = 3,
  `floor(3*53/11)` = 14, `del_token`'s solvency check 8 <= 39 passes; 14 > 4. No stand-in,
  summary, narrow field or zero divisor on the path; not a degenerate point (shares 8, assets
  10). The marking says what the trace alone shows and what it does not (the booked balance is a
  free argument), and refers to the handler-level rules for what makes it a capture.
* `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned`: agreed, as the last
  link of a chain. `floor(3*84/11)` = 22; 8 <= 62. The `reason` now says in so many words that
  the violation alone is not the defect and what the chain is. Pre-state checked against the
  code: an empty vault, `process_deposit(8)` at par (8 / 8), 2 tokens arrive and are booked
  (8 / 10), 70 arrive (balance 80), `process_deposit(4)` (11 / 14, balance 84),
  `process_update_reward` (11 / 84), `process_redeem_shares(3)` pays 22. Every guard on the way
  admits it. Who acts is stated: one unprivileged signer, `process_update_reward` needs none, no
  authority the vault records, the Token program to specification, a reward in the vault assets
  account before it is booked (README: "process reward that is accumulated in the vault asset
  account"). The harm needs nothing the chain refuses, so this is the program's (it prices a
  deposit against the recorded assets while unbooked tokens sit in its own account), not "both".
* No `prover limitation` entry remains, and none is owed: no rule is VIOLATED through the model.
* Opposite direction: none found. The property that does not hold has two failing rules and no
  rule inverted; the three properties with green rules hold on the code as I read it, in the
  build with the stand-ins (Commentary 1 for what that means against the shipped stubs).

### 9. Granularity: no issue

One rule per conjunct; one assertion or one `satisfy` per rule.

## Per property

### `update_reward_books_the_vault_balance`: accepted

Three handler-level rules, nothing assumed, all VERIFIED; no derivation and no `mul_div` on the
path. Bodies verbatim since round 2. No `partial` entry (none is owed for the mapping; the stub
caveat is Commentary 1).

### `reward_not_capturable_by_just_in_time_deposit`: accepted; verdict "the attack occurs", stated with its limits

* General statement, every solvent vault with outstanding shares, accounting functions:
  `rule_jit_deposit_cannot_capture_reward_accounting`, VIOLATED, genuine issue.
* What ties the booked reward to the pre-deposit balance, handlers, every pre-state with distinct
  depositor and vault assets accounts: `rule_jit_reward_booked_after_deposit_was_held_before_it`,
  VERIFIED on the final shared code.
* Handler-level instance in two pieces meeting at recorded 11 / 84: the reachability rule
  (reached) and the pinned redemption rule (VIOLATED, genuine issue).

The `partial` entry is accurate and complete: no single execution of the three handlers (timeout
at 60 minutes, job read); one instance at handler level; the seam between the two pieces read
from the code (I read it too: `RedeemSharesContext::validate` checks the same three recorded keys
the deposit checked, the `SelfTransfer` guard is met by the depositor's own account, 84 >= 22,
the 3 shares are in the depositor's shares account); what the witness goes through; the lemma's
equal-keys exclusion and why. I accept the gap. A further handler-level attempt is not owed: the
pinned three-handler rule timed out alone under the 60-minute limit, a `satisfy` form is the same
query, and there is no further round.

### `slash_only_by_slash_admin`: accepted

Two handler-level rules, nothing assumed, both VERIFIED. Both checks precede the derivation
(`Signer::try_from` in `load`; the `slash_admin` comparison first in `validate`). The rule reads
`is_signer` from the same byte, at the same width, that the handler reads, so the narrow-field
caveat of `cvlr.md` does not apply. That a slashing success exists in the model is the witness.

### `slash_removes_exactly_the_amount`: accepted, on the strict rules

The three strict handler-level rules are the property as written and are VERIFIED with nothing
assumed, in round-3 job 1 (unchanged round-2 module) and again in the last full job. Their
round-2 violations came only from a failed derivation's error reading as `Ok(())`, which the
changed stand-in makes unreachable; the round-3 verdicts confirm it. Deleting the two weaker
companions, both `prover limitation` markings and the property's `partial` entry is what outcome
V prescribed, and I agree with it on the merits: a `partial` entry says what no rule establishes,
and here each conjunct has its rule. The witness and the two `vault_process_slash` rules stand
beside the strict rules with declared subjects.

## Round-2 plan: item by item

| item | status |
|---|---|
| Blocking 1, step 1: module unchanged, one `--rule` job on the three strict slash rules and the witness, after the change to `pda.rs` | **done**: job `fa564fec...`; its sources hold the round-2 module (sha256 checked) and the new `pda.rs`; 4 VERIFIED, no SANITY_FAILED |
| Outcome determined | **V**, read by me from the job |
| Outcome V: delete the two companions from the module and from `property_rules` | **done** (module diff; `property_rules` diff against git HEAD) |
| Outcome V: delete the two `prover limitation` markings | **done** |
| Outcome V: delete the `partial` entry of `slash_removes_exactly_the_amount` | **done** |
| Outcome V: keep fifteen rule bodies verbatim; add no rule | **done**: mechanical comparison, 15 IDENTICAL, 2 removed, 0 added, 0 changed |
| Outcome V: comment edits (delete "Why two strict rules are VIOLATED ..."; reword "Then rules that stand BESIDE ..."; replace "the model's spurious success" in three doc comments; correct the `SelfTransfer` sentence) | **done**; the module no longer contains "spurious", "SelfTransfer", "prover limitation" or "companion" |
| Outcome V: commentary keeps the account of the false success as history and says round 3 shows it gone | **done** (section "History") |
| "In every outcome": witness still reached, no `process_slash` rule SANITY_FAILED | **holds** |
| Step 2: the last job is a full run of the module as handed over; `status.json` and the table rewritten for it with the new sha256 | **done**: job `b978442b...`, 15 of 15 with a verdict; sources equal the disk |
| Rules through `process_deposit` keep their verdicts | **holds** (lemma VERIFIED, reachability rule reached) |
| T1 (what the reachability witness goes through, in `partial` and in the pinned rule's `reason`) | **done** |
| T2 (equal-keys exclusion and its reason in `partial`; `SelfTransfer` claim withdrawn) | **done**; the commentary's remaining mentions of `SelfTransfer` are the withdrawal itself and two correct statements |
| T3 (job references of this module's verdicts point to the round-3 full job) | **done**; the redemption counterexample is re-read (5 -> 27); the timeout keeps its own job |
| T4 (other components' final statuses) | **done**; checked against the three status files and the three re-run jobs |
| Commentary A (the redemption violation alone is not the defect; present the finding once) | **done**, in the commentary and also in the marking's `reason` |
| Commentary B (the finding's limits) | **done** |
| Commentary C (PDA check accepts any account; account 1 as passed; `protocol` rules) | **done** |
| Commentary D (record the false success once, with the handlers it affected) | **done** |

Did anything else change? In the module: nothing (the full diff is the two deleted rules and the
comment edits above). In the status file: `last_full_job`, and the texts T1-T3 and A asked for;
`settings` unchanged. Shared code: `invariants/pda.rs` only, by the orchestrator, recorded as the
last entry of `source_edits.json`. Program source: unchanged since round 2.

## Blocking feedback

None.

## Commentary notes (what the report must say beside a verdict)

Commentary 1: three properties of this unit have no `partial` entry, so the report must take the
following from the commentary, where it is already written, and print it beside the verdicts.
The token functions of `processor/spl_token_utils.rs` are empty stubs in the shipped source, and
every verdict about a token balance is about the build in which each is replaced by its
cvlr-solana model. Beside `rule_update_reward_assets_equal_vault_assets_account_balance`: the
shipped `spl_token_account_amount` returns `Ok(0)`, so the shipped handler books 0 and succeeds
only when the recorded assets are 0; the rule shows that the handler books what its balance read
returns for account 1. Beside `rule_slash_destination_receives_amount` (and the balance reads of
the just-in-time rules): the rule shows the amount and the two accounts `process_slash` hands its
transfer; the models make none of the Token program's checks.

Commentary 2: beside the VERIFIED slash verdicts, "the vault" is account 0 as passed and "the
vault assets account" is account 1 as passed, tied to the vault only by the PDA check, which
under the stand-in accepts any account. The `protocol` rules that carry what this leaves open
are the three the commentary cites, and a fourth on the same handler that it does not:
`rule_own_accounts_process_slash_assets_mint` (VIOLATED, genuine issue: `SlashContext` never
compares the assets mint with the vault's). Beside the VERIFIED `process_update_reward`
verdicts the same holds for account 0, and two `protocol` findings concern that handler:
`rule_vault_owned_by_program_process_update_reward` and
`rule_no_assets_without_shares_process_update_reward` (both VIOLATED, genuine issue). A reader of
"update_reward: 3 VERIFIED" should see them.

Commentary 3: the just-in-time finding is presented once, with the four rules in the roles of the
commentary's table, and with its limits: no rule runs the three handlers in one execution
(timeout at the 60-minute limit); the handler-level instance is one state and its two pieces
share the recorded state, not an execution; the general statement is on the accounting functions;
the witness goes through the PDA stand-in and the token stand-ins; the lemma says nothing when
the depositor's assets account has the vault assets account's key. Its reachability account
starts from an empty vault, which no instruction of this program creates (the initial state is
written outside the program). The finding is shown for `process_deposit`, the handler the
property names; no rule of this unit drives the other three deposit handlers through the
sequence.

Commentary 4: the model limit that two account positions holding one key share no data is wider
than the commentary's "it matters to no assertion here" suggests: an account passed both as a
token account and in another role (for example the depositor's shares account with the vault
assets account's key) would move a balance the rules read from only one position. Each such case
needs the Token program to accept one account as a token account of two mints or a non-token
account as a token account, so it is the model's and not a finding, but the report should state
the limit as "aliased positions are not covered" rather than as immaterial.

Commentary 5: the report keeps, once, the history of the false success (a failed derivation's
error reading as `Ok(())` in rounds 1 and 2, the handlers it affected, that the round-3 stand-in
removed it and the strict slash rules verify), because verdicts of earlier rounds of this and
other units were produced with it.
