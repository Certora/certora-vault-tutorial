VERDICT: REJECT

# redemption: judge review, round 1

Reviewed: `programs/vault/src/certora/specs/redemption.rs` (read from disk, mtime 22:36:39; `diff`
against the copy submitted with the last full job, `.certora_internal/26_12_21_22_37_00_…`, shows
no difference), against `certora/properties/redemption.properties.json` as it stands now (mtime
00:19, i.e. WITH the barrier's correction of `redeem_not_short_beyond_rounding`).

Also read: `judge.md`, `cvlr.md`, `README.md`, `properties.md`, `author.md` "When a rule should
fail", recipes K1, K2, K6; all of `lib.rs`, `state.rs`, `errors.rs`, `utils/`, `operations/`,
`processor/`, `loaders/`; `specs/invariants.rs`, `invariants/{cpi,pda,support}.rs`,
`invariant_rules.rs`, the relevant parts of `deposits.rs` and its status file;
`source_edits.json`, `dependency_moves.json`, the end of `phase4_classes.md`, `application.json`,
the README; cvlr-solana 0.4.7 `token.rs` and `layout.rs`, cvlr-mathint 0.6.4 `nativeint_u64.rs`;
`git diff` of the program source against HEAD; the last job's `run.conf`; and the job's results
with `certora-cvlr wait` and `certora-cvlr cex`.

Job 2a8b1f8d… is FINISHED; its 18 verdicts are the ones in `status.json` (16 VERIFIED, 2 VIOLATED).
Conf: `rule_sanity: basic`, `loop_iter: 2`, no `optimistic_loop`, one summaries file (the setup
defaults; `summaries/redemption.txt` does not exist). Both counterexamples read back as recorded:
`shares_before 0, assets_before 0, amount 0, assets_after 0, not_increased 1, paid 0`, first
assertion OK, second FAIL, no imprecision line.

Why REJECT, in one paragraph: the module is honest about whose code it drives and no rule is
hollow, but (1) its two expected-failure markings claim a `genuine issue` where the program does
nothing wrong, and the counterexample now lies outside the property's own text; the strict
handler-level rule for that property is missing and must come back; (2) the sequence property
`deposit_then_redeem_gives_no_profit` shows two VERIFIED rules while its deposit legs are tied to
the handlers by nothing, and one of those legs is known (deposits unit, and this author's own
observation 2) to fail under the same token model. Both need the module, the markings and the
status file changed, which makes them blocking.

## judge.md points

**1. What code is under test — no rule drives harness-written logic; two things owed.**

| rule | code at the bottom |
|---|---|
| `rule_redeem_pays_at_most_proportional_assets` | handler `crate::processor::process_redeem_shares` |
| `rule_redeem_pays_at_most_proportional_assets_accounting` | accounting fn `crate::operations::vault_redeem_shares` (declared narrowing) |
| `rule_redeem_not_short_beyond_rounding` | handler |
| `rule_redeem_not_short_beyond_rounding_accounting`, `…_shares_outstanding` | accounting fn (declared) |
| `rule_redeem_handler_applies_vault_redeem_shares` | handler AND accounting fn, both the program's |
| `rule_redeem_accounting_returns_what_it_records` | accounting fn |
| `rule_redeem_burns_exactly_amount`, `rule_redeem_pays_the_redeemer_the_recorded_decrease`, the two `rule_redeem_never_pays_into_*` | handler |
| `rule_redeem_can_exit_partial`, `…_full` | handler (probes); the two `_control` rules call nothing, as a control must |
| `rule_redeem_exit_accounting_never_errs` | accounting fn (declared) |
| `rule_deposit_then_redeem_gives_no_profit_accounting_deposit[_exact]` | accounting fns `vault_deposit_assets[_exact]` then `vault_redeem_shares` (declared) |

* The only `fn`s the module or the shared harness define that a rule calls are `vault_of` (the
  same expression as `VaultInfo::get`, a read, no transition) and `assume_exit_pre_state` (reads
  and four assumptions, each one the property's own words). Neither holds program logic.
* `model` in `rule_redeem_handler_applies_vault_redeem_shares` is a second `Vault` on which the
  PROGRAM's `vault_redeem_shares` runs; nothing is reimplemented. I checked that
  `vault_redeem_shares` reads and writes only `shares` and `assets` (`convert_shares_to_assets`,
  `burn_shares`, `del_token`, `check_invariant`), so "a `Vault` with the same two recorded
  amounts" does determine its result, and that it has no `require!` (all its refusals are
  returned `Err`), so the model call prunes nothing. The composition "handler success implies
  accounting `Ok` with the same post-state, and every accounting `Ok` satisfies X, hence X after
  every handler success" is sound for this function.
* Stand-ins, weighed:
  * Token CPIs (`mock_fn` -> `invariants/cpi.rs`, pre-existing in the tutorial; `git diff` shows
    only the path changed). They call the effect-preserving models `spl_burn` and
    `spl_token_2022_transfer`, so the token-balance rules are not hollow in judge.md's sense:
    something moves. But the functions they replace are EMPTY STUBS: in the shipped source no
    token moves at all. So `rule_redeem_burns_exactly_amount` and
    `rule_redeem_pays_the_redeemer_the_recorded_decrease` establish what the handler asks its CPI
    functions for (burn exactly `amount` from account 4 against mint 3; transfer exactly the
    recorded decrease from account 1 to account 6, on every successful path), as the model moves
    it. The commentary says this; see the `Commentary:` notes for where else it has to land.
  * `utils/guards.rs` (panic instead of `Err`): same success set; every assertion rule is
    "success implies" and no rule asserts `is_err()`. No issue.
  * `utils/math.rs` `math_certora`: equal to the native version for a non-zero divisor; on a zero
    divisor `NativeInt::muldiv` returns 0 (checked in `nativeint_u64.rs`: "division by zero yields
    0") where native returns `Err`. So the verified build's successes are a superset of the
    deployed program's, which is the safe direction for an assertion and the unsafe one for a
    probe. The probes pin `amount > 0`, which forces `shares_before > 0`: no witness crosses it.
  * PDA stand-in (`invariants/pda.rs`, added at the barrier): `RedeemSharesContext::load` /
    `validate` never call `check_vault` (the `VaultSharesMint` it builds only clones), so NO rule
    of this module crosses it.
* Owed: (a) every rule on an accounting function has a declared subject and a stated cost — done;
  (b) the deposit legs of `deposit_then_redeem_gives_no_profit` have no rule that reaches
  `process_deposit` / `process_deposit_exact` — blocking item B2.

**2. Vacuity and over-assumption — one change required (follows from B1), one small one (B3).**
* `vault_solvent` on the pre-state: only where the property text says "solvent vault"
  (properties 1, 4, 5), and it is the proved shared predicate (seven step rules, no base case,
  said so). No issue.
* `vault_assets_balance >= assets_before`, `shares_supply == shares_before`,
  `user_shares_balance == amount` in `assume_exit_pre_state`: each is the text of
  `redeem_can_exit`. No issue.
* `model.num_shares() == shares_before`, `model.num_assets() == assets_before`: they define an
  object the rule creates, not program state. No issue.
* `shares_before != 0 || assets_before == 0` (declared bare assumption) in the three
  `redeem_not_short_beyond_rounding` rules: with the corrected text the property's own
  precondition `shares_before > 0` implies it. The bare assumption must go and the precondition
  must be assumed instead (B1).
* The same bare assumption in `rule_redeem_exit_accounting_never_errs`: declared, with what it
  excludes. Its stated reason is not "the program cannot be in this state" (the commentary itself
  says the state is reachable) but "the two builds differ there". The property's own range gives
  the exclusion without any bare assumption: see B3.
* No lemma is applied anywhere, so nothing is assumed in a proof's name. The nonlinear
  inequalities are asserted directly; that is the weaker artifact judge.md describes, not an
  unsound one.
* All assertion rules passed `rule_sanity: basic` (no SANITY_FAILED in the job).

**3. Assertion weaker than the property — one finding (property 2), otherwise no issue.**
* Property 1: `paid` is the recorded decrease floored at zero; the floor loses nothing because
  `rule_redeem_pays_the_redeemer_the_recorded_decrease` asserts `assets_after <= assets_before`
  and the exact equality with the redeemer's balance for every successful call. The two
  handler-level rules together are the property (composition by hand of two rules over the same
  executions; trivial and sound). No tolerance is used.
* Property 2: the tolerance `+ 1` is the property text's. The handler-level rule as it stands
  does not state the property as now written (it lacks `shares_before > 0`) and fails at the point
  the text excludes; the rule that did state it at handler level was removed after two timeouts.
  See B1.
* Property 3: exact equalities over `NativeInt`; both readings of "the vault assets account
  itself" are asserted. No issue.
* Property 5: strict `paid <= taken`, no tolerance. What is weaker than the text is WHAT `taken`
  is: the accounting function's `assets_to_vault`, not what left the depositor. See B2.
* No rule was weakened until it passed. The literal rules of property 2 were kept failing; the
  companion was added beside them, not in their place.

**4. Coverage — all five titles are in `property_rules`; one `partial` reason not accepted.**
* `process_redeem_shares` is reached by handler-level rules for properties 1-4.
* Property 5 names `process_deposit` and `process_deposit_exact`; they are in `partial`. I accept
  the reason for dropping the direct two-handler rule in the form it had (2^26 / 2^28 paths, 0 %).
  I do not accept leaving the deposit legs untied: the author shows the tie shape verifies in
  minutes, did not attempt it for the deposit handlers, and deferred it to "the barrier". Parts
  left to another unit count only where a rule is visible, and in `deposits.rs` today the
  handler-to-accounting link does not exist, the assets-side token link exists only for
  `process_deposit` and is VIOLATED, and nothing token-level is in the module for
  `process_deposit_exact`. B2.

**5. Loops — no issue.** `loop_iter 2`, `optimistic_loop` off (checked in `run.conf`). No
assumption bounds a trip count. `core::mem::forget(account_array)` avoids the drop loop and is
explained.

**6. Satisfy rules — no issue with the shape; one declared limitation stands.**
The two probes call the handler without `.unwrap()` and satisfy `result.is_ok()`; each has a
control with identical assumptions (shared helper), reached; an assertion rule stands beside them;
`partial` says success was shown for one input per case. The witness path: no PDA derivation
(checked), no zero divisor (`amount > 0`), no summary; it does cross the two token stand-ins, which
cannot be avoided for a successful redeem, and `partial` says the Token program's acceptance of
the witness is not shown. That is the form judge.md accepts ("or for the mapping to say the
success was not shown"). The balances the models need are given by the property's pre-state, so
the witness does not rest on the models assuming an insufficient balance away. No probe is marked
expected-to-fail.

**7. `clog!` discipline — no issue.** Every value an assertion reads is logged before it. The
`Result` discriminants are bound to a `bool`, logged, and the same `bool` is asserted or satisfied
(`succeeded`, `model_ok`), as K2 asks. The key comparisons are `==` on `Pubkey`s (unaffected by
the ordering caveat), bound to a `bool` before the call and logged.

**8. Expected failures — both markings are wrong and must be withdrawn (B1).**
* The author did read the counterexample (my `cex` output equals the recorded values), the
  program can produce the values (the `shares == assets` branch of `convert_shares_to_assets`, no
  division, same path in the deployed build), the pre-state is reachable (a vault created empty,
  or after a full exit), and the marking says who acts (any signer, caller-chosen accounts, a
  burn and a transfer of 0). So the account is accurate.
* What it describes is not a defect. The marking's own reason says so: "not a short payment:
  nobody holds shares and nothing is owed". A rule marked `genuine issue` is a claim that the
  program is defective, and the report would list a redeem of 0 shares for 0 assets from an empty
  vault as an issue. It is a degenerate point of the formula (`shares_before` is a factor of the
  left side), and the property text as corrected at the barrier excludes it:
  "from a vault with outstanding shares (shares_before > 0)". Neither `genuine issue` nor
  `prover limitation` is right; the rules must assume the stated precondition and the two
  `expected_failures` entries must be deleted.
* The opposite direction (a property that does not hold, formulated so its rule passes):
  `deposit_then_redeem_gives_no_profit`. Under the same token model, `process_deposit` with
  `user_assets_account` equal to the vault's assets account (its `require_ne!` is commented out)
  takes nothing from anybody, mints shares and raises the recorded assets
  (`rule_deposit_takes_exactly_amount_process_deposit` and
  `rule_deposit_rejects_vault_assets_account_as_source_process_deposit`, both VIOLATED in the
  deposits unit); redeeming those shares into another account then pays out assets the deposit
  never took. The two rules here are VERIFIED because `taken` is the returned `assets_to_vault`.
  The author saw this (commentary, observation 2) but the `partial` entry only says the deposit
  legs are "not established here". Not a deliberate inversion; still a VERIFIED mapping over a
  known failing case, and it has to be made visible. B2.

**9. Rule granularity — no issue.** Macros are used for the rule families. Rules with several
assertions state one fact each (`not_increased` plus the inequality is one signed statement; the
three equalities of `handler_applies` are one "same post-state"). After B1 the two
`redeem_not_short_beyond_rounding_accounting*` rules become the same rule: keep one.

## Per property

### `redeem_pays_at_most_proportional_assets`
Demonstrated at handler level: `rule_redeem_pays_at_most_proportional_assets` (recorded decrease)
with `rule_redeem_pays_the_redeemer_the_recorded_decrease` (the redeemer's balance rises by
exactly that decrease). The accounting rule and `handler_applies` are a second, redundant
statement; harmless. Checked by hand that the bound is the floor's (`paid = floor(amount * A / S)`
or `amount` when `S == A`), so the verdict is not an accident of an assumption. The verified
build's one extra success (`S == 0 < A`, `amount == 0`, pays 0) satisfies the bound. Missing: a
`partial` entry saying that "paid to the redeemer" rests on the token model exactly as property 3
does (B4). Recorded verdicts: not affected in meaning by the barrier.

### `redeem_not_short_beyond_rounding`
The text now requires `shares_before > 0`. Against it:
* `rule_redeem_not_short_beyond_rounding` (handler) and `…_accounting` do not assume the
  precondition and are VIOLATED only at `shares_before == 0` — outside the text. Not a defect,
  not a finding; both markings go (B1).
* `…_accounting_shares_outstanding` states the property on the accounting function and is
  VERIFIED. I checked the algebra by hand, including the non-solvent case the text does not
  exclude.
* For the handler the property is currently reached only by a three-rule composition done by
  hand. The composition is sound (point 1), but the direct handler-level rule is the property as
  written, it timed out at the 25-minute limit on the 16-account array (path count 80, the same
  as its sibling of property 1, which verifies), and both of those conditions have changed. It
  is feasible to attempt and must be attempted (B1). If it verifies, the `partial` entry shrinks
  to the token-model sentence; if it does not, the composition stays as the declared fallback.

### `redeem_burns_exactly_and_pays_the_redeemer`
All three clauses have a handler-level rule with no assumption; all VERIFIED. `partial` states the
two real limits (equal keys never share data; the token models make none of the Token program's
checks). Accepted as is. One on-chain account in two positions (for example the same account as
shares and assets account) is refused on chain by the Token program's mint checks, which is the
Token program's business, not this program's; `Vault::validate` refuses `assets_mint ==
shares_mint`.

### `redeem_can_exit`
Two probes with reached controls, plus `rule_redeem_exit_accounting_never_errs` beside them.
Accepted with the existing `partial` text (one success per case; through the token stand-ins; the
assertion rule is on the accounting function). I checked the never-errs claim by hand for a
solvent vault and `amount <= shares`, and that none of `vault_redeem_shares`'s refusals is a
panicking `require!`, so nothing is pruned in that rule. One small change: B3.

### `deposit_then_redeem_gives_no_profit`
The two accounting rules are legitimate narrowing, declared, and VERIFIED; I checked both
inequalities by hand (`s*A <= a*S` for the plain deposit, `s*A < (t+1)*S` for the exact one) and
that a successful deposit leaves `shares > 0`, so the redeem never divides by zero. The redeem leg
is tied to the handler by three VERIFIED rules. The deposit legs are tied by nothing in this
module, and under the token model the property is false at handler level for `process_deposit`
with the vault's assets account as the source. Not accepted as it stands (B2).

## Blocking feedback

**B1. `rule_redeem_not_short_beyond_rounding` and `rule_redeem_not_short_beyond_rounding_accounting`:
withdraw the `genuine issue` markings and state the property as it is written.**
* What is wrong: both rules omit the property's precondition `shares_before > 0`, fail only at
  `shares_before == 0` (where the only successful redeem burns 0 and pays 0), and are marked as
  program defects. The handler-level rule that carried the precondition was removed.
* Fix:
  1. In `rule_redeem_not_short_beyond_rounding` (handler) replace
     `cvlr_assume!(shares_before != 0 || assets_before == 0)` by
     `cvlr_assume!(shares_before > 0)`, with a comment that it is the property's stated
     precondition. Do NOT add `vault_solvent`: the text does not name it and the accounting rule
     verifies without it. Keep both assertions as they are. Build the accounts with
     `crate::certora_handler_accounts!(process_redeem_shares)`.
  2. Keep ONE accounting rule with `shares_before > 0` (today's `…_shares_outstanding`); delete
     the other, and the bare assumption with it (it is implied).
  3. Delete both entries from `expected_failures`. After round 2 this property should have no
     expected failure at all.
  4. Run the handler-level rule (alone or with few other handler rules; this unit's handler rules
     are sensitive to job size). VERIFIED: the `partial` entry becomes the token-model sentence
     only. Not finished within the 60-minute job: handle it as the round-2 brief says for a
     timed-out rule, keep `rule_redeem_handler_applies_vault_redeem_shares`, and let `partial`
     say the handler-level statement is a hand composition of the three named rules. Never record
     a timeout as a pass.

**B2. `deposit_then_redeem_gives_no_profit`: the deposit legs must be established, or shown
failing, by rules that reach `process_deposit` and `process_deposit_exact`; the known failing
case must be in the mapping.**
* What is wrong: the property is about what two handlers take from and pay to a depositor. The
  module ties only the redeem leg to its handler. For the deposit legs nothing shows that the
  handler changes the recorded state as its accounting function does, that it takes exactly
  `assets_to_vault` from the depositor, or that the shares it credits are `shares_to_user`; and
  for `process_deposit` the second of these is known to fail under this very model.
* Fix (rules driving the program's handlers, on `crate::certora_handler_accounts!`; cite a rule
  of `deposits.rs` by exact name instead of writing it again only if it is in that module, with
  a verdict, when you hand over):
  1. Recorded-state link. Preferred, one attempt in a job of its own: the direct sequence in
     RECORDED terms only, per deposit handler — assume `vault_solvent`; read `(S0, A0)`; deposit
     handler `.unwrap()`; read `(S1, A1)`; assert `S1 >= S0`; `process_redeem_shares` on the same
     `AccountInfo`s with the two user token accounts in swapped positions, amount `S1 - S0`,
     `.unwrap()`; read `A2`; assert `A2 >= A0` (paid `A1 - A2` no larger than taken `A1 - A0`).
     No token balance is read, so it is lighter than the round-1 form, and it calls no model, so
     nothing is pruned. If it does not finish: `handler_applies` rules for
     (`process_deposit`, `vault_deposit_assets`) and (`process_deposit_exact`,
     `vault_deposit_assets_exact`) in the shape of the redeem one, with this caveat stated:
     in the verified build `mint_shares` / `add_token` refuse a zero amount by `panic!()`, so the
     model call prunes instead of returning `Err`, and `cvlr_assert!(model_ok)` cannot observe a
     handler success on which the separate call would have refused.
  2. Assets-side token link, one rule per deposit handler: after a successful call the
     depositor's assets account has fallen by exactly what the recorded assets rose by. For
     `process_deposit` expect VIOLATED when `user_assets_account` has the vault assets account's
     key. Read the counterexample; if that is what it shows, keep the rule failing and mark it,
     and say exactly this in the reason: it is BOTH. The program lacks a guard of its own that
     `process_deposit_exact`, both fee deposits and `process_redeem_shares` have (the
     `require_ne!` is commented out in `processor/deposit.rs`); and the harm additionally needs
     the Token program to accept a transfer from the vault's assets account to itself authorised
     by a key that is neither its owner nor its delegate, which SPL Token refuses (it validates
     the authority before its self-transfer return), while in the shipped source the CPI is an
     empty stub and nothing checks. Who acts: any signer; it chooses `user_assets_account`.
     I agree with the deposits unit's kind for it (`genuine issue`, because the missing check is
     the program's own), provided the reason carries the second half.
  3. Shares-side token link, one rule per deposit handler: the depositor's shares account rises
     by exactly what the recorded shares rose by (so "the shares just minted" is `S1 - S0`).
  4. `partial` for this property must then say, by rule name, which legs are established and
     which are not, and in any case this sentence: for `process_deposit` with the vault's assets
     account as the source the property is not established, and under the token model it is
     false (the deposit takes nothing, the redeem pays out), with the two conditions of item 2.
     The PDA stand-in is on the path of every deposit-handler rule: say that those verdicts hold
     for every outcome of the derivation and establish nothing about which address is accepted.

**B3. `rule_redeem_exit_accounting_never_errs`: use the property's range instead of a bare
assumption.** Replace `cvlr_assume!(shares_before != 0 || assets_before == 0)` by
`cvlr_assume!(amount > 0)`. The probes it stands beside already assume `amount > 0` (a probe and
its assertion rule share one pre-state), "a holder whose shares account holds `amount` shares" is
the text's range, and `0 < amount <= shares_before` implies the removed assumption. The rule then
rests on no state assumption whose only justification is a difference between the two builds.
Update the rule's doc comment, the commentary and the last sentence of the `partial` entry.

**B4. Status file.** Add a `partial` entry for `redeem_pays_at_most_proportional_assets` with the
token-model sentence that property 3 has (its "paid to the redeemer" is
`rule_redeem_pays_the_redeemer_the_recorded_decrease`, under the cvlr-solana token models, with
distinct accounts in disjoint memory). Update the module's header comment (it describes 16
accounts and the unrestricted property 2).

## For round 2 regardless of the verdict

* **Recorded verdicts.** All 18 predate the change of the verified build, so none closes the
  unit. In MEANING, the PDA stand-in changes nothing here: no rule of this module crosses the
  derivation, no marking rested on the old `create_program_address` summary, and no companion
  rule existed because of it. I expect the 16 VERIFIED verdicts to reproduce.
* **Invalidated by the barrier's text correction:** the two `expected_failures` entries, the
  `partial` entry of `redeem_not_short_beyond_rounding`, the "Expected failures" section of the
  commentary, and the comment block above the property-2 rules in the module.
* **Dropped for the 25-minute limit, must come back:** the handler-level
  `redeem_not_short_beyond_rounding` rule with `shares_before > 0` (TIMEOUT in jobs 1 and 3;
  B1). It is now the property's primary rule.
* **Dropped, one more attempt in a lighter form:** the handler-level deposit-then-redeem sequence
  (B2 item 1). The round-1 form also crossed the old PDA summary twice per deposit, whose
  malformed results added paths; do not assume the round-1 path count carries over, and do not
  spend more than one job on it.
* **Not needed back:** the single key-guard rule with both comparisons (the two split rules state
  the same thing), and the arithmetic rules that read token balances directly (the split into a
  recorded-state rule plus the token link is sound and should stay).
* **Exact-length accounts.** Move every handler-level rule to
  `crate::certora_handler_accounts!(process_redeem_shares)` (8 accounts). The handler reads
  exactly its first 8 accounts through `next_account_info` and nothing after, so what the
  exact-length array leaves out is calls with extra, unread accounts; say that once in the
  commentary. The probes and their controls move too, together.
* **`vault_solvent`.** Its step rules for `process_deposit`, `process_deposit_exact` and
  `process_slash` did cross the old PDA summary and are being re-run at the barrier. The
  commentary must cite the re-run's job, not the round-1 one. Every use of the predicate in this
  module is also the property's own stated precondition, so no verdict here changes meaning if a
  step were to fail; say so only if one does.
* **The 60-minute limit** changes no verdict's meaning. Keep heavy handler rules to a few per job.

## Commentary notes

Commentary: beside every statement about a token balance (properties 1 to 4), the report must say
that in the repository's source the token CPI functions are empty stubs: the shipped program
moves no token. Those verdicts are about the amounts and accounts the handler hands to its CPI
functions, as the cvlr-solana token models move them, and the models make none of the Token
program's checks.

Commentary: `process_redeem_shares` requires a signer at position 5 and compares it with nothing;
it does not check that the signer controls the user shares account, nor that either user account
belongs to the right mint. On chain those are the Token program's burn and transfer checks. Under
the model any signer can burn any account's shares and be paid. No rule of this module says whose
shares are burned, so property 3 must not be read as "only the holder can redeem its shares".

Commentary: the round-1 VIOLATED verdicts of the two `redeem_not_short_beyond_rounding` rules were
against the earlier, unrestricted text, at a point where nothing is owed. They are not findings
and must not appear in the report as issues.

Commentary: `redeem_can_exit` is shown as: one successful call exists per case, in the model, and
the accounting function never refuses a solvent exit. That the handler accepts EVERY such call is
not shown and cannot be with these tools (a refusing `require!` panics and is pruned). The state
`shares == 0 < assets`, in which the deployed redeem returns `Err` for every amount, has no holder
to lock in; the assets stranded there are the deposits unit's availability finding, not this
unit's.

Commentary: verdicts are about the build with feature `certora`: `require*!` panics instead of
returning `Err` (same successes), and `mul_div_floor` is `NativeInt::muldiv` (same result for a
non-zero divisor, 0 instead of `Err` for a zero one, so one extra success: a redeem of 0 shares
from a vault with no shares and positive assets, which changes nothing).

Commentary: `vault_solvent` has no base case because no instruction creates a `Vault`; every
"from a solvent vault" verdict reads "if the vault was created solvent".

Commentary: keep the paragraph on the four functions the prover treated as external (`Rc`
`drop_slow`, `drop_in_place` of `Signer` and `AccountInfo`): destructors that write no account
data, with the evidence that the handler's borrows are released by analyzed code.
