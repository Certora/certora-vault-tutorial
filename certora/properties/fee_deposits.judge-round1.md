VERDICT: REJECT

# fee_deposits: judge review, round 1

Reviewed: `programs/vault/src/certora/specs/fee_deposits.rs` as it is on disk (sha256
`7264cd54150e6f47…`, byte-identical to the copy job 6 submitted, checked against
`.certora_internal/26_12_21_23_08_23_…/.certora_sources/…/fee_deposits.rs`), against
`certora/properties/fee_deposits.properties.json`.
Also read: all of `lib.rs`, `state.rs`, `errors.rs`, `constants.rs`, `utils/`, `operations/`,
`processor/` (incl. the unbuilt `collect_fee.rs`), `loaders/`; `specs/invariants.rs`,
`invariants/{cpi,pda,support}.rs`; `source_edits.json`, `dependency_moves.json`, the end of
`phase4_classes.md`, `application.json` (the `fee_deposits` component); `README.md`; the status
file and the commentary; `judge.md`, `cvlr.md`, the reference `README.md`, `author.md` ("When a
rule should fail"); cvlr-solana 0.4.7 `token.rs` and `layout.rs`, cvlr-mathint 0.6.4
`nativeint_u64.rs` (`muldiv` returns 0 on a zero divisor), spl-token 3.5.0 `processor.rs`
(self-transfer handling); job 6's conf; and the results of jobs 2, 4, 5 and 6 with
`certora-cvlr wait` / `cex`.

What I confirmed from the prover, not from the commentary: the 33 verdicts of job 6 are exactly
those in `status.json` (14 VERIFIED, 11 VIOLATED, 8 TIMEOUT); jobs 2, 4 and 5 gave what the
commentary's table says (both probes and the control VERIFIED in job 2; `cost_at_most_amount_with_fee`
VERIFIED in job 4; the two `transfers_no_fee` rules VERIFIED and
`mints_proportionally_with_fee_exact` VIOLATED in job 5); and all 11 counterexamples of job 6 show
the values the markings quote. I recomputed each by hand from the source and each is what the code
computes. Conf of job 6: `rule_sanity: basic`, `loop_iter: 2`, `optimistic_loop: false`, only the
setup's default summaries file, no unit summary.

Why REJECT, in one paragraph: nothing in the module is unsound and no rule drives harness-written
code, but the module does not yet demonstrate its batch. One property has no verdict at all
(`fee_deposit_conserves_assets`), one handler-level rule the property text needs was removed for
the old time limit (`cost_at_most_amount_with_fee_exact`), three properties whose text is about the
token accounts are established only on the `VaultEffect` although a handler-level rule is now
feasible, four handler-level counterexamples ride on a key coincidence that is not the defect they
are marked for, one of the five "defects" is a harmless aliasing point reported as a finding, and
`partial` does not say that duplicated accounts are outside the account model for the verified
handler rules. Each needs the module, a marking or `partial` changed, which is blocking by
judge.md's own rule. Round 2 happens for every unit anyway; this is what it must fix and keep.

## judge.md points

**1. What code is under test — no issue with authorship; two caveats for the report.**
Every rule bottoms out in the program's code. Handler layer: `crate::processor::process_deposit_with_fee`,
`crate::processor::process_deposit_with_fee_exact` (both defined in `processor/*.rs`, exported by
`processor/mod.rs`; the program has no entrypoint). Accounting layer:
`crate::operations::vault_deposit_assets_with_fee`, `…_with_fee_exact`, `vault_deposit_assets`,
`vault_deposit_assets_exact`, `vault_collect_fee`. The module defines no `fn` besides the rules;
its three macros (`recorded!`, `arbitrary_vault_and_amount!`, `can_succeed_pre_state!`) read
fields and write assumptions and hold no program logic; `BPS = 10_000` restates the literal the
property texts themselves contain. The shared `vault_of` is the same expression as
`VaultInfo::get`. `rule_fee_deposit_can_succeed_control` drives no program function and is
declared as a control. The accounting layer is legitimate narrowing with a declared subject per
rule and a stated cost ("What the accounting layer costs" in the commentary: `load`, the
`SelfTransfer` guard and the three CPIs are outside; the hand-off of the effect to the CPIs is
read, not proved). Accepted as narrowing; whether it is *enough* is point 3/4.
Stand-ins and munges, weighed:
* `cvlr::mock_fn` on the token CPIs -> `invariants/cpi.rs`. They call the effect-preserving
  cvlr-solana models (`spl_token_2022_transfer`, `spl_mint_to`), so the balances and the supply the
  handler rules assert over do move (judge.md's "find what moves it" is satisfied). Argument order
  checked: `spl_transfer_assets_from_user(amount, dst, user, …)` -> `transfer(user, dst, authority,
  amount)`; `spl_mint_shares` -> `spl_mint_to(mint, user_shares, mint, amount)`. Caveat 1: the
  shipped CPI functions are EMPTY STUBS (`Ok(())`), so the model is the only definition of what a
  CPI does; every token-balance statement of this unit is "the program asks the token model to
  move X from A to B", not a statement about the deployed binary, in which nothing moves.
  `Commentary:` below. No rule asserts over arithmetic a stand-in computes; the conservation rules
  assert a sum that each single modelled transfer preserves by construction, so what they test of
  the program is which accounts and amounts it passes to the two transfers. That is the property.
* `utils/guards.rs` (`require*!` panics): every assertion rule is success-implies, none asserts
  `is_err()`; same success set as native.
* `utils/math.rs` `math_certora`: same value and failures as native except on a zero divisor
  (0 instead of `Err`). Checked where it is reached here: `vault_deposit_assets_with_fee_exact`
  with `shares == 0 < assets` (and `assets == 0 < shares` in the rules without `vault_solvent`),
  giving an all-zero effect where native fails. A superset of successes: safe for the VERIFIED
  assertion rules. None of the 11 counterexamples goes through it (checked value by value) and the
  probes pin 1_000_000 / 2_000_000. No issue.
* PDA stand-in (`invariants/pda.rs`) and the old `create_program_address` summary: NOT on any
  path of this unit. `DepositWithFeeContext` holds the vault assets account and the shares mint as
  plain `AccountInfo`s and never calls `check_vault`; the plain-deposit side of the comparison
  rules is run as `vault_deposit_assets(_exact)`, not as a handler. Confirmed in
  `loaders/vault_with_fee_loaders.rs`.
* Functions the prover treated as external (`Rc::drop_slow_*`, `drop_in_place<Signer>`,
  `drop_in_place<AccountInfo>`): destructors of clones; none writes account data; the rules that
  read accounts after the handler reach their assertions. Same finding as the accepted
  `invariant_rules` review. No issue.
* No `summarize_for_prover`, `early_panic`, `swap_*`, `redirect_module` or narrowing munge.
Caveat 2 (the account model, belongs to point 3): accounts are in disjoint memory and their keys
may coincide, so "one account in two positions" exists only as two balances under one key. The
chain has one balance there. See point 3.

**2. Vacuity and over-assumption — no issue.**
Assumptions written: (a) `vault_solvent` on the pre-state: the proved shared invariant, called not
restated; assumed where the property says "solvent vault" and, otherwise, only in rules whose
statement fails, to keep their counterexamples inside the invariant. It narrows a failing rule,
never makes a rule pass (job 3 ran three of them without it and they failed too). It rests on the
seven step rules of `invariant_rules`, which re-run in round 2; if one of those changes verdict
this unit's use changes with it. (b) Property hypotheses `fee_bps > 0`, `fee_bps == 0`, the empty
vault: all in the property texts. (c) "The same vault" = same recorded shares and assets on a
second `Vault`: those are the only fields the plain accounting functions read (checked). (d) The
probes' pinned values. No lemma, no arithmetic fact assumed, no `data_len`/key/owner/signer
assumption. Implicit pruning comes from the models and matches the Token program: source balance
below the amount (`cvlr_assume!(src_amount >= amount)`, chain: `InsufficientFunds`), destination
or supply overflow (panic, chain: `Overflow`), account data shorter than 165/82 bytes. All
VERIFIED rules passed `rule_sanity: basic`. I checked by hand that every VERIFIED statement is true
of the code (fee `= floor(amt*bps/1e4)`, `net + fee == amt`; exact: `a2v <= net`,
`fee = floor(a2v*bps/1e4) <= floor(amt*bps/1e4)`; proportionality of `floor(net*S/A)`; the empty
vault takes the `shares == assets` branch), so no green verdict is suspicious.

**3. Assertion weaker than the property — FINDINGS (blocking).**
* The assertions that exist match the property formulas term by term; no tolerance is introduced
  that the property text lacks (`+ 1` in `fee_not_below…` is the text's own). No strict statement
  was replaced by a weaker one: "exactly amount" is present and failing; "at most amount" is the
  text's own second clause; the conservation rule had its distinctness assumptions REMOVED, which
  strengthens it.
* But three properties whose words are about token accounts ("the fee received by the fee
  account", "shares minted", "decreases the depositor's assets account") are established only
  for the returned `VaultEffect`, or not at all, at one or both handlers:
  `fee_never_exceeds_configured_rate` (no handler rule exists), `fee_deposit_mints_for_net_assets_only`
  (no handler rule for `process_deposit_with_fee`; none for the empty-vault clause),
  `fee_deposit_total_cost_bounded` (no handler rule for `process_deposit_with_fee_exact`),
  `fee_not_below_configured_rate` and the "exactly amount" clause (no handler rule shows either
  holds when the fee account is not the depositor's account). `partial` says so honestly; with the
  9-account array and the 60-minute limit the reason ("one handler rule takes ten minutes of a
  25-minute job") no longer holds, so the gap is not acceptable for round 2 without a new attempt.
* The account model and duplicated accounts. The handler-level VERIFIED verdicts
  (`cost_at_most_amount_with_fee`, the two `transfers_no_fee` rules, and conservation if it
  verifies) hold for the chain only where the token accounts the rule reads are pairwise distinct.
  With equal keys the model keeps two balances and the chain one, so e.g.
  `rule_zero_fee_rate_transfers_no_fee_*` (`fee_post == fee_pre`) is false on chain when the fee
  account is the vault assets account (it gains the net amount) or the depositor's account (it
  falls by the net amount), and the model proves it there anyway. The commentary knows this
  ("no verdict of this unit is about that configuration") but `partial` states it only for
  `fee_never_exceeds_configured_rate`. It must be stated for every property that has a handler-level
  rule. This is a case left out by the model, not by the property's words (only
  `fee_deposit_conserves_assets` states distinctness).

**4. Coverage — FINDINGS (blocking).**
All nine titles appear in `property_rules`. Not covered to the standard the round-2 harness
allows: `fee_deposit_conserves_assets` (two rules, no verdict in jobs 1, 4, 6: nothing
established); `fee_deposit_total_cost_bounded` at `process_deposit_with_fee_exact` (the handler
rule was removed after two timeouts under the old limit: it must come back);
`fee_never_exceeds_configured_rate` at both handlers. Accepted as declared:
`zero_fee_rate_matches_plain_deposit` representing `process_deposit` / `process_deposit_exact` by
their accounting functions (each handler's only write to the vault is that call; running two
handlers on two account arrays in one rule is not a reasonable demand) with "both sides succeed"
stated; `collected_fee_paid_once` at `vault_collect_fee` (the property text itself says so and the
handler is not in the build). Parts the commentary leaves to others ("recorded shares = supply"
after defect 5) are visible in `protocol` (`rule_shares_equal_mint_supply_process_deposit_with_fee_exact`,
`rule_assets_track_tokens_*`); nothing of this unit's own properties is delegated.

**5. Loops — no issue.** `loop_iter` 2, no `optimistic_loop`, no trip-count assumption; the two
handlers have no loop of their own (account iteration is straight-line `next_account_info`).

**6. Satisfy rules — no issue in shape; no verdict in the last job.**
`fee_deposit_can_succeed` is an existence claim; the probes call without `.unwrap()` and
`cvlr_satisfy!(ok && supply_post > supply_pre)`; the control shares the pre-state macro and is
reached in every job. The witness path crosses the token stand-ins (declared in `partial` and the
commentary), no PDA derivation (checked) and no zero divisor (pinned 1_000_000 / 2_000_000; I
recomputed fee 100 / 99, net 9_900, 4_950 shares). Because the shipped CPI functions are
unconditional `Ok(())`, the stand-ins admit no success the program's own code lacks; what the real
Token program accepts is outside, and `partial` says that. Accepted. Both probes are TIMEOUT in
the last full job, correctly described as "no answer, not unreachable".

**7. `clog!` discipline — minor finding, to fix while the module is open.**
Every assertion's operands are logged. Missing: the conservation rules log no key equalities
(`FEE == USER`, `FEE == VAULT_ASSETS`), and `rule_fee_not_below_rate_*` does not log `user_pre`;
both matter because a counterexample in an equal-key configuration is specific to the model and
has to be re-derived for the chain by hand (as the author did for defect 1). No assertion reads an
enum discriminant or a bitfield; narrow reads (`fee_account_is_depositors`) are computed booleans
logged as 0/1. No `Imprecision detected` line in any of the 11 counterexamples.

**8. Expected failures — FINDINGS (blocking for defect 1 and for the confounded counterexamples).**
The author read every counterexample; the values are the program's; every pre-state is solvent
and reachable as described (checked: `process_deposit(k)` on the empty vault gives `k/k`; a
donation to the vault assets account plus the permissionless `process_update_reward` gives
`shares < assets`; no instruction writes `fee_bps`; the fee handlers' guards read neither the
amount nor shares/assets/fee rate). Each marking says who acts. My own classification:
* Defect 3, fee rounds to zero (4 rules) — `genuine issue`, agreed. `floor(amount*bps/1e4) == 0`
  for `amount*bps < 10000` while shares are minted; the README states `fee_bps > 0 => fee > 0`
  for any successful execution. Not a degenerate point: a non-zero deposit mints shares and pays
  nothing. Any depositor.
* Defect 5, the exact fee deposit is never recorded (2 rules) — `genuine issue`, agreed, and the
  most serious of the five: `vault_deposit_assets_with_fee_exact` calls neither `mint_shares` nor
  `add_token`, the handler still transfers and mints. Independent of `fee_bps == 0`. Any depositor.
* Defect 4, the exact path floors the assets taken (1 accounting rule; handler rule VIOLATED in
  job 5) — `genuine issue`, agreed: `a2v = floor(m*A/S)` lets `m*A > a2v*S` (9/10, amount 5: 4
  shares for 4 assets), which is the direction the README's no-dilution relation forbids. The
  property text has no tolerance, so the rule is right to be strict. The claim "by less than one
  asset atom per call" is by reading only; see blocking item 7.
* Defect 2, the exact path applies the rate to the net amount (2 rules) — the violation is real
  and reachable by any depositor, and it is the program's arithmetic, not the model's. I keep
  `genuine issue` but the marking overstates what is known: the README does not say which base the
  rate applies to on the exact path, the code comment says "compute fee based on actual use", and
  the component model (`application.json`) describes the exact variant as charging "on the assets
  actually taken". What is established is an INCONSISTENCY between the two fee paths (for the same
  assets entering the vault, `process_deposit_with_fee_exact` charges `r*net` and
  `process_deposit_with_fee` charges `r*net/(1-r)`), measured against the property's own
  definition (rate on the total payment). The reason must say that. Also: the handler-level
  counterexample of `rule_fee_not_below_rate_with_fee_exact` has `fee_account_is_depositors = 1`,
  so the fee it measures is 0 because of the self-transfer, not because of this defect (the author
  says so and points to the accounting values 7 and 3, which I confirmed fail on their own). A
  handler-level marking should not need that argument: blocking item 4.
* Defect 1, the fee leg can be a self-transfer (`rule_fee_deposit_cost_exactly_amount_with_fee`,
  `rule_fee_not_below_rate_with_fee`) — I DISAGREE with `genuine issue` as worded. What is true:
  the program lacks a guard of its own (`vault_fee_account.key != user_assets_account.key`; it has
  the same guard for the vault assets account), and the chain behaves as the model does: spl-token
  3.5.0 `process_transfer` fully validates a self-transfer (balance, authority) and then moves
  nothing. So this is BOTH: a missing program guard, AND a path that needs the Token program to
  accept the two transfers out of the vault's recorded fee account, which it does only for that
  account's owner or delegate. The only party that can do it is therefore the fee recipient (or
  its delegate), and what it achieves is paying the fee to itself: the vault receives the net
  amount and mints for the net amount exactly as in an ordinary deposit, and no other balance
  differs. That is a degenerate point of the two formulas (payer and payee are one token account,
  nothing is owed to anyone else), not a defect with a victim; the stated harm of
  `fee_deposit_total_cost_bounded` ("the depositor pays more than it authorised") does not occur,
  the depositor pays less, to itself. Do the texts cover the point? Literally yes:
  `fee_deposit_conserves_assets` states "pairwise distinct", these two properties do not. So the
  rule is right to fail there and wrong to be the property's only handler-level rule: the
  property must be carried by a rule for distinct accounts (expected to verify) and the aliased
  case kept as a separate, explicitly harmless observation. Further, the first counterexample
  (balance 5, amount 12, fee 9) is not one the chain produces: the Token program's balance check on
  the self-transfer (2 < 9) refuses it; the marking admits this and argues the neighbouring case
  by hand. The rule should exclude it instead. Blocking items 4 and 5.
* The eight `prover limitation` entries are timeouts under the old limit, described as "not a
  refutation and not a proof". They assert nothing false, but they are not verdicts, and six of
  them have a real verdict when not starved. None may survive round 2 as written.
* Opposite direction (a false property made to pass): none found. I looked for it in each VERIFIED
  rule, in particular the accounting rules under the zero-divisor path and the
  `transfers_no_fee` rules under equal keys (the latter is the model gap of point 3, to be
  declared, not a mis-formulated rule).

**9. Granularity — no issue.** One rule per handler or accounting function through macros, one
verdict each; the multi-assert rules (conservation: three directions and the sum; collection:
paid, cleared, shares, assets) assert parts of one statement, and the trace shows which assert
failed.

## Per property

**fee_deposit_total_cost_bounded.** "Exactly amount" at `process_deposit_with_fee`: VIOLATED only
at the fee-account = depositor-account point (defect 1, see point 8); no handler rule shows it
holds otherwise. "At most amount": handler rule for `process_deposit_with_fee` is sound (VERIFIED
in job 4, timeout in job 6); the one for `process_deposit_with_fee_exact` is missing. The two
accounting rules are true and correctly scoped. `partial` is accurate for round 1 and not
acceptable as the end state.

**fee_deposit_conserves_assets.** Rules are correctly stated (stronger than the text, which
allows distinctness to be assumed). No verdict in any job; nothing established; `partial` says so.
Must get a verdict.

**fee_never_exceeds_configured_rate.** Both accounting rules VERIFIED and true (no assumption).
No handler-level rule exists although the text is about what the fee account receives. The
handler rule of the sibling property with the same shape of assertion finished in about ten
minutes on 16 accounts; a handler rule must be attempted.

**fee_not_below_configured_rate.** `process_deposit_with_fee`: accounting rule VERIFIED; handler
rule VIOLATED by the aliasing point only. `process_deposit_with_fee_exact`: VIOLATED at both
layers by defect 2; the handler counterexample is confounded by the aliasing.

**fee_charged_whenever_rate_is_set.** Four rules, all VIOLATED, defect 3, agreed. Both
handler-level counterexamples have `fee_account_is_depositors = 1`; the computed fee is 0 in both
(12*4/10000), so the finding stands, but as written the handler rule would also fail with a
correct fee whenever the keys coincide. Same fix as above.

**fee_deposit_mints_for_net_assets_only.** Accounting: proportional bound VERIFIED for
`with_fee`, VIOLATED for `with_fee_exact` (defect 4); empty-vault equality VERIFIED for both.
Handler: only the exact proportional rule exists (VIOLATED in job 5, timeout in job 6); nothing at
the handler for `process_deposit_with_fee` and nothing for the empty-vault clause.

**zero_fee_rate_matches_plain_deposit.** Accounting comparisons: VERIFIED for `with_fee`,
VIOLATED for `with_fee_exact` (defect 5). Handler: the exact comparison VIOLATED (defect 5); "no
fee transferred" VERIFIED for both handlers in job 5 (timeouts in job 6), valid for distinct
accounts only (point 3). Missing: the recorded-state comparison at the handler
`process_deposit_with_fee`. The representation of the plain handlers by their accounting
functions and the "where both succeed" limit are accepted as declared.

**fee_deposit_can_succeed.** Sound probes and control; reached in job 2; no verdict in the last
full job. Accepted in shape; needs its verdicts in a full run.

**collected_fee_paid_once.** Both rules VERIFIED, true, on the function the property names.
`partial` is right about what is outside (admin check, validation, the transfer). The commentary's
observation that no code ever increases `fee_amount` is worth keeping.

## Blocking feedback

1. **All handler-level rules: move to `crate::certora_handler_accounts!(process_deposit_with_fee)`
   / `(process_deposit_with_fee_exact)`** (a `Box<[AccountInfo; 9]>`; positions unchanged) in place
   of `Box::new(cvlr_deserialize_nondet_accounts())`. Then the final full run must return a
   verdict for every rule. A rule may end round 2 as a timeout only after it timed out on the
   9-account array under the 60-minute limit twice, once of them in a small `--rule` job, and its
   `partial` entry must name those jobs.
2. **`rule_fee_deposit_conserves_assets_{with_fee,with_fee_exact}`: get a verdict.** Run the
   property's own form first: assume the three keys pairwise distinct (the property text states
   it, so it needs nothing behind it), which removes the self-transfer branches of both modelled
   transfers. Keep the unassumed form only if it also finishes. Add `clog!` of the three key
   equalities.
3. **Restore `rule_fee_deposit_cost_at_most_amount_with_fee_exact`** (handler,
   `user_pre <= user_post + amount`, no assumption), removed only for the 25-minute limit.
4. **Separate the aliasing point from the properties it is not about.** For every handler-level
   rule whose assertion reads the fee account's gain or the depositor's exact loss
   (`cost_exactly_amount_with_fee`, `fee_not_below_rate_{with_fee,with_fee_exact}`,
   `fee_charged_when_rate_set_{with_fee,with_fee_exact}`, and the new rules of item 6), the rule
   that carries the property assumes `accounts[FEE_ACCOUNT].key != accounts[USER_ASSETS].key`,
   with the comment and `partial` saying that this is a case split whose other half is the rule of
   item 5. Expected then: `cost_exactly_amount_with_fee` and `fee_not_below_rate_with_fee` VERIFIED
   (the property finally established at the handler for every depositor who is not the fee
   recipient); `fee_not_below_rate_with_fee_exact` and the two `charged_when_rate_set` rules
   VIOLATED by defects 2 and 3 alone, with counterexamples that show the fee actually received.
   If one of the first two is VIOLATED instead, that is a new finding: read it.
5. **Defect 1 becomes one explicit aliased-case rule per affected statement, re-marked.** Keep a
   rule that assumes the two keys EQUAL, and `user_pre >= amount` (declared: the Token program's
   own balance check on a self-transfer, which the model's self-transfer skips), and asserts the
   property's formula; it stays VIOLATED. Its marking must say: the program lacks the guard
   `vault_fee_account != user_assets_account`; the path additionally needs the Token program to
   accept transfers out of the vault's recorded fee account, i.e. the caller is that account's
   owner or delegate; the effect is the fee recipient paying its own fee to itself; no other
   party's balance differs from an ordinary deposit of the net amount; the stated harm of the
   property does not occur. It must not be reported as "a depositor can avoid the fee". The
   pre-state must be one the chain accepts (balance at least `amount`). If the orchestrator
   instead amends the two property texts to state "the fee account distinct from the depositor's
   assets account" (as `fee_deposit_conserves_assets` already does, and as was done for
   `redeem_not_short_beyond_rounding`), drop the marking and keep the observation in the
   commentary only. Either way `status.json` must not carry it as a defect with a victim.
6. **Handler-level rules for what is proved only on the `VaultEffect`**, each with the fee
   account's and vault assets account's gains and the supply's gain measured as the existing
   handler rules measure them (direction asserted first):
   `fee_never_exceeds_configured_rate` at both handlers (`fee * 10000 <= (to_vault + fee) *
   fee_bps`, no assumption beyond item 4's split if it is used);
   `fee_deposit_mints_for_net_assets_only` at `process_deposit_with_fee` (proportional bound,
   `vault_solvent` assumed as the text says) and the empty-vault equality at both handlers
   (recorded shares 0 and assets 0 assumed: the `shares == assets` branch, no `muldiv`, so it
   should be cheap); `zero_fee_rate_matches_plain_deposit` recorded-state comparison at
   `process_deposit_with_fee` against `crate::operations::vault_deposit_assets` (the mirror of the
   existing exact rule). Keep the accounting rules beside them. If one of these times out as item 1
   defines, `partial` keeps today's wording plus the jobs.
7. **Give defects 2 and 4 their size by a rule, at the accounting layer (seconds each), or drop
   the size claims from the markings.** Defect 4: `shares_to_user * assets_before <=
   (assets_to_vault + 1) * shares_before` for `vault_deposit_assets_with_fee_exact` under
   `vault_solvent` (the one-atom bound is the README's: "limits rounding to 1 atom"); mapped as a
   characterization of the defect, not as the property. Defect 2:
   `assets_to_fee * 10000 <= assets_to_vault * fee_bps < (assets_to_fee + 1) * 10000` for the same
   function, i.e. the exact path charges exactly the floor of the rate on the net amount. And
   reword defect 2's reason as point 8 says (an inconsistency between the two paths against the
   property's definition; the README does not fix the base).
8. **`partial` for every property with a handler-level rule** must say that the account model keeps
   two balances for two positions with one key, so a handler-level verdict covers pairwise-distinct
   token accounts; name the two configurations the chain admits and the model does not represent
   (fee account = vault assets account, a choice of the vault's creator; fee account = depositor's
   account, item 5, where the model's balances were re-derived by hand).
9. **Markings after the round-2 full run:** no `prover limitation` entry for a rule that has a
   verdict; `rule_fee_deposit_mints_proportionally_with_fee_exact`, once VIOLATED in the full run,
   is a `genuine issue` entry for defect 4 with its own counterexample. Its reachability argument
   must rest on the recorded shares and assets only (solvent; a deposit, a donation and
   `process_update_reward` produce them): in the job-5 counterexample the mint supply (4) and the
   vault assets account (5) bear no relation to the recorded 17337155659 / 34674311320, no rule or
   invariant ties them, and the violation does not depend on them, so say that the token-side
   values are arbitrary and play no part. The probes are recorded as reached, not as failures.

## For round 2 regardless of the verdict

* **What the barrier changes invalidate.** Nothing in meaning from the PDA stand-in: no rule of
  this unit reaches `create_vault_*_address` (`DepositWithFeeContext` never calls `check_vault`;
  the plain deposits appear only as accounting functions), so no marking rested on the old summary
  and no companion rule exists because of it; the reached probes of job 2 did not cross it. All
  33 recorded verdicts are nevertheless of the previous build and are re-earned by the full run.
  `vault_solvent` is assumed here on the strength of `invariant_rules`, whose handlers
  `process_deposit` / `process_deposit_exact` / `process_slash` DO cross the changed derivation:
  this unit's use stands if those seven steps verify again.
* **What the new limit and the 9-account array make obsolete.** All eight `prover limitation`
  entries. Expected when not starved: `rule_fee_deposit_cost_at_most_amount_with_fee` VERIFIED
  (job 4), `rule_zero_fee_rate_transfers_no_fee_{with_fee,with_fee_exact}` VERIFIED (job 5),
  both probes reached (job 2), `rule_fee_deposit_mints_proportionally_with_fee_exact` VIOLATED
  (job 5); the two conservation rules have never had a verdict and are the ones to watch.
* **Rules dropped only for the 25-minute limit that should come back:**
  `rule_fee_deposit_cost_at_most_amount_with_fee_exact` (jobs 1, 4); a handler-level
  proportional-mint rule for `process_deposit_with_fee` (29 % when job 1 stopped, per the
  commentary); handler-level `fee_never_exceeds…` rules (job 1's design had one handler-level
  rule per property and handler, per the commentary). The two "link" formulations (jobs 2 and 4) need
  not return if item 6's direct rules have verdicts. The author's request 2 (stand-ins that record
  the amount of each CPI, so that one light rule per handler ties the token movements to the
  `VaultEffect`) is a sound design, a recording stand-in is among the kinds judge.md accepts, and
  it would replace most of item 6; it is a change to shared `invariants/cpi.rs`, so it is the
  orchestrator's to decide, not the generator's.
* **Keep as they are:** all 16 accounting rules and both `collected_fee` rules (re-run, expected
  unchanged); the probes, their pinned pre-state and the control; the measurement conventions
  (sums over `NativeInt`, direction asserted before a difference); the practice of assuming
  `vault_solvent` only in failing rules or where the text says "solvent".
* **Job planning.** Item 4 to 6 take the handler-level count from 14 to roughly 24. If one full
  job cannot hold them even on the 9-account array, the unit's handler rules should be split over
  two rule modules by the orchestrator rather than rules being dropped again.

## Notes for the report

Commentary: every token-balance and supply statement of this unit is about the cvlr-solana token
model that `cvlr::mock_fn` puts in place of the program's CPI helpers. In the shipped source those
helpers are empty stubs that move nothing, and the model performs none of the Token program's
checks. Say this once, prominently, not only under the probes.

Commentary: defect 5 (the exact fee deposit is never recorded) should lead the findings; say that
it is independent of `fee_bps`, that the property under which it surfaced assumes `fee_bps == 0`
only because its text does, and point to `protocol`'s `recorded_shares_equal_mint_supply` and
`recorded_assets_track_token_movement` rules for the consequence, which this unit states by
reading only.

Commentary: defect 2 is an inconsistency between the two fee paths measured against the
property's definition of the rate's base; quote the code comment ("compute fee based on actual
use") and the component model's description beside it so a reader can judge intent.

Commentary: defect 3 is the README's own stated property failing; give the threshold
(`amount * fee_bps < 10000`) and note that severity depends on the token's unit value.

Commentary: `fee_deposit_can_succeed` shows one success each, for the pinned pre-state, of the
program's own validation and arithmetic; it says nothing about other inputs or about the Token
program accepting the three CPIs.

Commentary: the VERIFIED accounting rules for `vault_deposit_assets_with_fee_exact` also cover
executions the native program rejects (zero divisor returning 0 in the verified build); keep the
commentary's paragraph on this.
