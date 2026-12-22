VERDICT: REJECT

# vault_maintenance: judge review, round 1

Reviewed: `programs/vault/src/certora/specs/vault_maintenance.rs` (411 lines, read from disk),
against `certora/properties/vault_maintenance.properties.json` (authoritative), with
`vault_maintenance.status.json` and `vault_maintenance.commentary.md`.
Also read: all of `lib.rs`, `state.rs`, `errors.rs`, `utils/`, `operations/`, `processor/`
(`mod.rs`, `update_reward.rs`, `slash.rs`, `deposit.rs`, `redeem_shares.rs`, `spl_token_utils.rs`),
`loaders/`; `specs/invariants.rs`, `invariants/{cpi,pda,support}.rs`, `invariant_rules.rs`;
`source_edits.json`, `dependency_moves.json`, `application.json`, the end of `phase4_classes.md`,
`README.md`; the property and status files of `deposits`, `redemption`, `protocol`; cvlr-solana
0.4.7 (`token.rs`, `layout.rs`), cvlr-nondet 0.6.4 (`havoc.rs`); the conf of the last full job
(`.certora_internal/26_12_21_22_35_34_511301d662/run.conf`: `rule_sanity: basic`, `loop_iter: 2`,
no `optimistic_loop`, `global_timeout: 1500`, the setup summaries only); and the job itself with
`certora-cvlr wait` (13 verdicts, identical to `status.json`) and `certora-cvlr cex` for the three
VIOLATED rules (values identical to the commentary's).

**What the REJECT is and is not.** I found no unsound green verdict, no harness-written logic, no
unjustified assumption and no weakened rule. Ten of the thirteen rules are right as written and
must be kept verbatim. The module cannot be stamped because three things in it have to change, and
an acceptance would be a stamp on a module that will not ship in this form:

1. the attack-vector property has no rule that can tell the attack from ordinary yield (the
   accounting rule's reward is a free argument), and the handler-level rule that can was dropped
   under limits that no longer apply;
2. the `genuine issue` marking's `reason` and `pre_state` describe a scenario (a reward already in
   the token account at deposit time) that the marked rule does not model;
3. two `prover limitation` markings, two companion rules, one `partial` entry and two comment blocks
   rest on a summary that is no longer in the build.

Items 1 and 3 became actionable through the barrier; item 2 is independent of it.

## judge.md points 1-9

### 1. What code is under test: no issue with authorship; two declared narrowings, one of which is not acceptable as the property's only rule

The module defines no `fn` except its 13 rules; it imports only `vault_of` (the same expression as
`VaultInfo::get`, no program logic) and the predicate `vault_solvent`.

| rule | bottom of the call | whose code |
|---|---|---|
| `rule_update_reward_assets_equal_vault_assets_account_balance`, `_assets_not_lower`, `_shares_unchanged` | `crate::processor::process_update_reward` | program handler |
| `rule_slash_authority_is_signer`, `_is_slash_admin`, `rule_slash_assets_decrease_by_amount`, `rule_slash_shares_unchanged`, `rule_slash_destination_receives_amount`, the two `_unchanged_or_` rules | `crate::processor::process_slash` | program handler |
| `rule_slash_accounting_assets_decrease_by_amount`, `_transfers_exactly_amount` | `crate::operations::vault_process_slash` | program accounting function; subject declared, cost stated (validation, authority check, transfer outside) |
| `rule_jit_deposit_cannot_capture_reward_accounting` | `crate::operations::vault_deposit_assets`, `vault_update_reward`, `vault_redeem_shares` | program accounting functions; subject declared, cost stated in `partial` |

Munges and stand-ins, weighed for this module:

* `utils/guards.rs` (`require*!` panic under `certora`): every handler rule is "call, `.unwrap()`,
  assert", the shape that is sound under a panicking guard. No `is_err()` rule exists. No issue.
* `utils/math.rs` `math_certora` (zero divisor gives 0, native gives `Err`): no `mul_div` on the
  `process_update_reward` or `process_slash` paths. In the sequence rule the deposit divides by
  `assets >= shares > 0` and the redemption by `shares + minted > 0`; checked against
  `Vault::convert_*`. No zero-divisor path. No issue.
* `mock_fn` on `spl_token_account_amount` (shipped body: `Ok(0)`): the first `update_reward` rule
  asserts that the handler books what the read returns for account 1, not what the read computes;
  the stand-in is the read, the program's code is the validation and `vault_update_reward`. That is
  a stand-in doing its job. The caveat (verdict is about the build with the stand-in) is in the
  commentary and must reach the report: see Commentary 1.
* `mock_fn` on `spl_transfer_assets_from_vault` (shipped body: empty): the destination rules assert
  over a balance only the stand-in moves. It calls `cvlr_solana::token::spl_token_2022_transfer`,
  an effect-preserving model (read: moves `amount` when the keys differ, drops executions with an
  insufficient source, no-op on equal keys, checks nothing). So the destination rules are not
  hollow; what they establish is that `process_slash` hands `amount`, account 1 as source and
  account 2 as destination to its transfer. Caveat stated in the commentary. No issue.
* `mock_fn` on the two PDA derivations (`invariants/pda.rs`, added at the barrier): `Ok` of an
  arbitrary key or `Err(InvalidSeeds)`. Its behaviours are a subset of the old summary's well-formed
  ones, so no assertion that verified under the old summary can fail under it; this module has no
  reachability probe that could be a false witness through it. Cost for this module: account 1 of
  `process_slash` is tied to the vault only by this check, so "the vault assets account" in the
  slash rules is whatever account 1 is. Commentary 3.

The narrowing of the sequence rule is legitimate as a narrowing, but see point 3 and the property
section: it is not sufficient as the only rule of this property.

### 2. Vacuity and over-assumption: no issue

* Nine handler rules and both `vault_process_slash` rules assume nothing (verified by reading every
  rule body: no `cvlr_assume!`). Implicit pruning only where the rule's own read panics on an
  account shorter than a `Vault` or a 165-byte token account; the handler or its stand-in panics on
  the same accounts on every path the assertion is evaluated on.
* The sequence rule assumes `vault_solvent(vault)` (the one proved shared invariant; seven VERIFIED
  steps, accepted in `invariant_rules.judge-round1.md`, none marked expected-to-fail) and
  `pre_shares > 0` (the property's own words, "a solvent vault with outstanding shares"). Nothing on
  the deposit amount or the new balance. No lemma, no arithmetic assumption.
* Sanity: `rule_sanity: basic` in the conf; no SANITY_FAILED in the job.
* One thing the round-1 sanity verdicts do NOT show: under the old PDA summary `process_slash` had a
  spurious success path (below). The sanity check of the six VERIFIED `process_slash` rules may
  have been met by that path alone, so round 1 gives no evidence that the path through
  `vault_process_slash` and the transfer was reached in those rules. Round 2 settles it (the
  spurious path is gone): read the sanity verdict of every `process_slash` rule before its
  assertion's.

### 3. Assertion weaker than the property: one finding (sequence property), otherwise no issue

* `update_reward_books_the_vault_balance`: three conjuncts, three assertions, each the property's
  words (`post_assets == balance of account 1 after the call`, `post_assets >= pre_assets`,
  `post_shares == pre_shares`). No issue.
* `slash_only_by_slash_admin`: both conjuncts, each read before the call and asserted after a
  success. No issue.
* `slash_removes_exactly_the_amount`: three strict assertions, equalities over `NativeInt` built
  from `u64`s (no wrap, no pruning by `overflow-checks`). The guard of the destination rule
  (`accounts[2].key != accounts[1].key`) is the property's own exclusion. The two `_unchanged_or_`
  rules are weaker, are declared weaker, and stand beside the strict rules. No rule was weakened in
  place. No issue in round 1; stale after the barrier (see below).
* `reward_not_capturable_by_just_in_time_deposit`: **finding.** The assertion
  `redeem_paid <= deposit_took` matches the property's last sentence, but on the accounting
  functions the reward is `new_vault_assets_account_balance`, a free argument. The rule therefore
  cannot distinguish the property's scenario (a reward that was in the vault assets account BEFORE
  the deposit and "accrued to the earlier holders") from a holder who deposits, earns a reward that
  arrives afterwards and redeems, which is what a vault is for. Its counterexample fits both
  readings equally. Only a rule in which the token balance of the vault assets account exists
  before the deposit and nothing but the three handlers moves it can state the attack: the
  handler-level sequence. `partial` says the handlers are outside the rule; it does not say that
  the distinction the property is about is outside it. See the property section and Blocking 1, 2.

### 4. Coverage: no property dropped; one mapping insufficient

All four titles are in `property_rules`. `process_update_reward` and `process_slash` are covered at
the handler. The sequence property names `process_deposit`, `process_update_reward`,
`process_redeem_shares` and has no handler-level verdict; `partial` says so. I do not accept that
gap for round 2: the two handler-level attempts timed out on the 16-account array under a
25-minute limit, and both conditions have changed (Blocking 1).

Parts left to other units, checked where the rule is visible: "the deposit and redemption handlers
pass their amount straight to the accounting function; their handler-level rules belong to other
components" is not named in the commentary. The rules exist and I read their status:
`deposits`: `rule_deposit_takes_exactly_amount_process_deposit` (VIOLATED only with the vault's own
assets account as the source, the `deposits` finding) and
`rule_deposit_token_movements_shares_process_deposit` (VERIFIED); `redemption`:
`rule_redeem_handler_applies_vault_redeem_shares` and
`rule_redeem_pays_the_redeemer_the_recorded_decrease` (both VERIFIED). Commentary 5.

### 5. Loops: no issue

`loop_iter` 2, `optimistic_loop` off (conf read). No rule bounds a trip count; no unwinding
violation in the job. The array is `mem::forget`-ed so its drop loop is not on any path.

### 6. Satisfy rules and probes: none in the module, none required

No property here is an existence claim. No `cvlr_satisfy!` anywhere. The removed
`probe_pda_derivation_error_reads_as_error` was a diagnostic of the model with an assertion, not a
reachability probe, and was correctly kept out of `property_rules`.

### 7. `clog!` discipline: no issue

Every asserted value is logged before its assertion in all 13 rules. The two `bool`s asserted
(`authority_is_signer`, `authority_is_slash_admin`) are logged as the exact expressions read, and
both rules are VERIFIED, so no counterexample rests on a narrow field. The three counterexamples I
pulled show only `u64` values, all inside their type, no `Imprecision detected` line.
For the handler-level sequence rule of round 2, the unbooked reward (balance of account 1 minus
recorded assets, before the deposit) must be logged: it is the value the finding is about.

### 8. Expected failures: one marking right in kind but overstated in what the rule shows; two right when written and invalidated by the barrier

* `rule_jit_deposit_cannot_capture_reward_accounting`, `genuine issue`. Counterexample read
  (`cex`): shares 8, assets 10, deposit 4, minted 3, 11/14, new balance 84, paid 22, 8/62.
  Recomputed by hand against `convert_assets_to_shares` (`floor(4*8/10) = 3`) and
  `convert_shares_to_assets` (`floor(3*84/11) = 22`), `del_token`'s solvency check passes
  (8 <= 62). The program produces these values; no summary, stand-in, narrow field or zero divisor
  on the path. Not a degenerate point (no zero shares or amounts). Pre-state 8/10 is reachable as
  the author says (0/0 at creation, `process_deposit(8)` at par, two tokens arrive,
  `process_update_reward`); the guards of the three handlers admit each step
  (`DepositContext`/`RedeemSharesContext` with the vault's own accounts, a signing authority,
  `SelfTransfer` guard satisfied by a user account). Who acts is stated: one unprivileged user,
  no recorded authority, Token program to specification, a reward paid into the vault assets
  account by whoever pays rewards.
  **I agree with `genuine issue`:** `process_deposit` prices against the recorded assets and
  neither reads nor books the vault assets account's balance, `process_update_reward` is
  permissionless, and the README's design is that rewards accumulate in that account before being
  booked, so an unbooked reward is the normal state between two bookings. The exploit needs no
  misbehaviour of the Token program and no trusted party; it needs only that a reward sits unbooked.
  **What is wrong with the marking:** its `reason` and `pre_state` narrate "a reward sits unbooked
  in the vault assets account" and "70 of reward not yet booked", but the marked rule has no vault
  assets account; the 70 is a free number. That the reward can precede the deposit is the author's
  reading of the handlers (correct), linked by
  `rule_update_reward_assets_equal_vault_assets_account_balance`, and is not shown by the rule.
  The marking must say so, or move to a rule that shows it (Blocking 1, 2).
* `rule_slash_assets_decrease_by_amount` and `rule_slash_destination_receives_amount`,
  `prover limitation`. Counterexamples read: `pre_assets` 5, `amount` 12, `post_assets` 5; and
  destination 2^63-1, amount 2^63-1, destination unchanged; both call traces end in
  `SlashContext::validate`, with no transfer log line. The program cannot return `Ok` there
  (`del_token(12)` on 5 is `Err`), the only `?` in `SlashContext::validate` after the two panicking
  checks is the derivation's, the summary text (`cvlr_summaries.txt`, 33 untyped-as-enum bytes)
  admits a malformed result, and the probe of job 4 confirmed it. **I agree: prover limitation, not
  a finding, and not both** (no guard of the program is missing here). The author kept the strict
  rules and did not assume the failure away, which is right.
  **The barrier invalidates both markings**: the summary they rest on is no longer reached
  (`mock_fn` on `create_vault_assets_account_address`). They must not be carried into round 2.
* Opposite direction (a false property formulated to pass): none found. The three properties with
  green rules hold on the code as I read it.

### 9. Granularity: no issue

One rule per conjunct; one verdict per claim. Two handlers with different signatures and different
properties, so no `cvlr_rules!` grid is called for.

## Per property

### `update_reward_books_the_vault_balance`: rules accepted as written

Three rules on the handler, nothing assumed, assertions equal to the text. No PDA derivation on the
path (`UpdateRewardContext` has none), so the barrier changes nothing here: the three VERIFIED
verdicts should reproduce unchanged. Keep the rules verbatim. No `partial` entry is needed.

### `reward_not_capturable_by_just_in_time_deposit`: mapping insufficient

* The accounting rule is sound, its verdict is real and it should stay.
* It cannot be the property's only rule, for the reason in point 3: its reward is unconstrained in
  time. The handler-level rule is the one that states the attack, and it is feasible to attempt
  now: the round-1 attempts ran on 16 accounts per array with a 25-minute job limit
  (`global_timeout: 1500`), and the exact-length array and the 60-minute limit both postdate them.
  It must be attempted in round 2.
* The `partial` entry is accurate about the handlers but must be rewritten after round 2 either
  way (it cites two timeouts that no longer close the question).
* Marking: kind right, text to change (point 8).

### `slash_only_by_slash_admin`: rules accepted as written

Both conjuncts at the handler, nothing assumed. Both checks precede the derivation in
`SlashContext::load`/`validate` (`Signer::try_from` in `load`, `require_eq!` on `slash_admin` first
in `validate`), so the old spurious success could not hide a missing check and the new stand-in
does not touch them. Keep verbatim; reconfirm the sanity verdicts in round 2 (point 2).

### `slash_removes_exactly_the_amount`: strict rules right; markings, companions and `partial` are stale

* The three strict handler rules are the property as stated. Keep them verbatim.
* With the well-formed derivation every success of `process_slash` passes `vault_process_slash`
  (`assets := assets - amount`, shares untouched) and the transfer stand-in (destination
  `+ amount` when the keys differ). I expect all three to VERIFY in round 2; that is a prediction,
  not a verdict.
* The two `_unchanged_or_` rules existed only because of the old summary. Once the strict rules
  verify they are strictly implied and must go, with their `property_rules` entries.
* The two `vault_process_slash` rules are sound and cheap; they may stay as supporting rules or go.
  If they stay, `property_rules` keeps them and the commentary keeps their declared subject.
* `partial` ("only shares unchanged is VERIFIED as stated ...", "Not established by any rule: that
  a successful process_slash of a non-zero amount does decrease ...") must be removed if the strict
  rules verify: nothing is then partial.

## Blocking feedback

1. **`reward_not_capturable_by_just_in_time_deposit` needs its handler-level rule back.**
   Re-add a rule that calls `crate::processor::process_deposit`,
   `crate::processor::process_update_reward` and `crate::processor::process_redeem_shares` on one
   set of accounts and asserts that the depositor's assets token account holds no more after the
   sequence than before it (the body the commentary records for job 1 / job 2), on the
   exact-length array: `crate::certora_handler_accounts!(process_deposit)` (8 accounts);
   `process_update_reward` takes the first two of the same array; the redemption takes the same
   accounts with positions 4 and 6 exchanged (clones as in job 1, or an in-place exchange of the two
   array elements after the booking; either is acceptable, say which).
   Requirements: (a) assume only what the property states (`vault_solvent`, `pre_shares > 0`) or,
   in the pinned form, shares 8 / assets 10 / deposit 4, a state that satisfies both; leave every
   token balance free; (b) `clog!` before the first call the balance of account 1 and the recorded
   assets, so the counterexample shows the unbooked reward that was there before the deposit;
   (c) submit it alone with `--rule` so it has the whole 60 minutes; try the pinned form first (its
   two `mul_div_floor` calls have constant factors, and a violation of it is a violation of the
   property), the general form only if the pinned one finishes with budget to spare.
   If it comes back VIOLATED: read the counterexample, check which account keys coincide (a
   counterexample that needs the depositor's assets account to be the vault's own is the `deposits`
   finding and is excluded for a successful sequence by the redemption's `SelfTransfer` guard;
   confirm that from the trace), mark THIS rule `genuine issue` with the pre-state including the
   unbooked balance, and map the property to it first and to the accounting rule second.
   If it times out again at 60 minutes: remove it from the module, record the job link, the limit
   and the array used in `partial`, and apply Blocking 2.
2. **The marking of `rule_jit_deposit_cannot_capture_reward_accounting` must say what the rule
   shows.** If the accounting rule remains the only VIOLATED rule of the property, rewrite `reason`
   and `pre_state` so that they separate (i) what the counterexample establishes: on the program's
   accounting functions, a reward booked between a deposit and the redemption of the shares it
   minted is paid out pro rata to those shares (8/10, deposit 4, booking to 84, redeem 3 pays 22);
   from (ii) what makes it a capture and is read from the code, not proved: the reward can already
   be in the vault assets account when the deposit is made, because `process_deposit` neither reads
   nor books that balance and `process_update_reward` is permissionless and books whatever account
   1 holds (`rule_update_reward_assets_equal_vault_assets_account_balance`). State also that the
   same accounting trace describes a reward that arrives after the deposit, which is ordinary
   yield, and that the rule cannot tell the two apart. `partial` gets the same sentence. If the
   handler-level rule of Blocking 1 is VIOLATED, the accounting rule's marking may simply refer to
   it.
3. **Remove what rests on the old PDA summary.** Delete the `expected_failures` entries of
   `rule_slash_assets_decrease_by_amount` and `rule_slash_destination_receives_amount` before the
   round-2 run and re-run both rules unchanged. If they VERIFY (with the sanity check passing):
   delete `rule_slash_assets_unchanged_or_decrease_by_amount` and
   `rule_slash_destination_unchanged_or_receives_amount` and their `property_rules` entries, delete
   the `partial` entry of `slash_removes_exactly_the_amount`, and delete the two comment blocks in
   the module that explain the spurious success ("Why two strict rules are VIOLATED in this build
   ...", and "then four rules that stand BESIDE ..."). If either is still VIOLATED: it is a new
   counterexample against a different build; read it from scratch (call trace, whether the
   transfer's log line is present, the keys of accounts 1 and 2) and do not reuse the old reason.

## For round 2 regardless of the verdict

* **Verdicts the barrier does not touch** (no derivation on the path; expect identical results):
  the three `update_reward` rules, `rule_jit_deposit_cannot_capture_reward_accounting`
  (no accounts at all), the two `vault_process_slash` rules.
* **Verdicts whose assertion the barrier cannot break but whose sanity must be re-read**:
  `rule_slash_authority_is_signer`, `rule_slash_authority_is_slash_admin`,
  `rule_slash_shares_unchanged`. The new stand-in's behaviours are a subset of the old summary's,
  so the assertions hold a fortiori; the round-1 sanity verdict may have rested on the spurious
  path. A SANITY_FAILED here in round 2 would mean no real success of `process_slash` is reachable
  in the model and would need its own diagnosis before any slash verdict is believed.
* **Markings the barrier invalidates**: both `prover limitation` markings (Blocking 3).
* **Rules that existed only because of the old summary**: the two `_unchanged_or_` companions
  (Blocking 3). The diagnostic probe of job 4 stays out.
* **Rules dropped only for the old limits that come back**: the handler-level sequence rule
  (`rule_jit_deposit_cannot_capture_reward_handlers_pinned` first, then
  `rule_jit_deposit_cannot_capture_reward_handlers`), Blocking 1. No other rule of this module was
  dropped for time.
* **Exact-length arrays.** `process_update_reward` reads accounts 0-1 and `process_slash` accounts
  0-5 through `next_account_info`; neither reads past them. Moving the handler rules to
  `certora_handler_accounts!(process_update_reward)` / `(process_slash)` changes no verdict's
  meaning (the ten further accounts of the 16-array are never read) and frees solver time for the
  sequence rule. If the rules move, the module's header comment ("16 nondeterministic accounts")
  and the commentary's "Shape" paragraph must say so.
* **Stale text to correct in the commentary**: "`Pubkey::create_program_address` is summarized ...
  This is what the two prover limitation failures below come from", the whole section "The two
  violations are a limitation of the model", "Requests for the barrier" (now granted: cite
  `invariants/pda.rs` and the last entry of `source_edits.json` instead), and the "Summaries"
  paragraph (the derivation is now a `mock_fn` stand-in, to be listed with its cost).
* The round-2 module will carry verdicts no judge has seen (the strict slash rules against the new
  build, the handler-level sequence rule). It needs a review of its own.

## Commentary notes (what the report must say beside a verdict)

Commentary 1: `update_reward_books_the_vault_balance`, first conjunct. The VERIFIED verdict is
about the build in which `spl_token_account_amount` is the cvlr-solana accessor. In the shipped
source that function returns `Ok(0)`, so the shipped `process_update_reward` books 0, not the
balance, and succeeds only when the recorded assets are 0. Say this at the property, not only in
the general paragraph.

Commentary 2: `slash_only_by_slash_admin`. "The vault" is account 0 as passed; `VaultInfo` checks
neither the account's owner nor a discriminator. The rule establishes that the signer is the
`slash_admin` of whatever account 0 holds. That account 0 is a vault of this program is the
`protocol` property `vault_account_owned_by_program`, whose rule for `process_slash` is VIOLATED
there. Cite it by name.

Commentary 3: `slash_removes_exactly_the_amount`. "The vault assets account" is account 1 as
passed. `SlashContext` ties it to the vault only through the PDA check, which the stand-in accepts
or refuses for any account, so no rule here shows that the source of the transfer is the vault's
recorded assets account (`protocol`: `rule_own_accounts_process_slash_vault_assets`). The case the
property excludes, destination equal to the vault assets account, is not harmless and is reported
elsewhere: recorded assets fall and no token moves (`protocol`:
`rule_assets_track_tokens_process_slash`). Cite both. The destination verdict is about the build
with the transfer stand-in; the shipped transfer is an empty stub.

Commentary 4: `reward_not_capturable_by_just_in_time_deposit`. State beside the finding what the
exploit requires: one unprivileged signer; no authority the vault records; the Token program
behaving to specification; and a reward present in the vault assets account before it is booked,
which the README describes as the design. State that it is NOT a rounding effect and cite the rule
that proves the no-reward case instead of the hand argument: `redemption`:
`rule_deposit_then_redeem_gives_no_profit_accounting_deposit` (VERIFIED: deposit then immediate
redemption on the same accounting functions pays no more than the deposit took). State the
shipped-stub caveat as the commentary already does.

Commentary 5: name the rules of other units the sequence's glue is left to (point 4 above), with
their verdicts, instead of "belong to other components"; note that the deposit side is VIOLATED
only for the vault's own assets account as the source.

Commentary 6: model limit, once for the module: two account positions holding the same key share
no data in the model. It matters to no assertion here (the destination rule compares keys, as the
stand-in does), but the report should not read "account 1" and "account 2" as distinct accounts
whenever their keys differ only.

Commentary 7: the four functions the prover treated as external (`Rc::drop_slow_*`,
`drop_in_place<Signer>`, `drop_in_place<AccountInfo>`) are destructors of `AccountInfo` clones; the
commentary's argument that no rule reads what they would write, and that the vault's `RefMut` is
released by analyzed code (the post-state borrow would otherwise panic on every path), is sound.
Keep it.
