VERDICT: ACCEPT

# protocol: judge review, round 2

Reviewed: `programs/vault/src/certora/specs/protocol.rs` as it is on disk (1072 lines, 67 rules, sha256
`ecae6763994a25192c15cde3bcd4245800e8ba2861bc5a76b9ac01733e0c0ef6`, the value the commentary records), against
`certora/properties/protocol.properties.json` (9 properties).

Also read: `judge.md` and `cvlr.md` in full, the reference `README.md`, `properties.md`; all of `lib.rs`,
`state.rs`, `errors.rs`, `constants.rs`, `instruction.rs`, `utils/`, `operations/`, `processor/` (including the
uncompiled `collect_fee.rs`), `loaders/`; `specs/invariants.rs`, `invariants/{cpi,pda,support}.rs`;
`source_edits.json`, `dependency_moves.json`; the design README ("No dilution", "Inflation attack");
`protocol.status.json`, `protocol.commentary.md`, `protocol.judge-round1.md`, the "ROUND 2" section of the
generator's brief; the round-2 verdicts of `deposits` and `redemption` (for how the shared findings are
labelled there); cvlr-solana 0.4.7 `src/token.rs`; spl-token 3.5.0 and 4.0.3 `processor.rs`
(`process_transfer`).

What I checked against the prover's own output, myself:

* **J2, the recorded `last_full_job`** (`2783f67a…`): `wait` prints FINISHED. Rule names compared by script:
  the job lists 67 rules; the module's macro invocations give 67; `property_rules` maps 67 (none twice);
  `last_full_job.verdicts` has 67; the four sets are equal. 48 VERIFIED, 19 VIOLATED, no TIMEOUT, no
  SANITY_FAILED; the job's verdicts equal `status.json` entry by entry. The 19 non-VERIFIED rules are exactly
  the 19 keys of `expected_failures`.
* **The job is about the code on disk.** In the job's submission archive
  (`.certora_internal/2783f67a….zip`) `protocol.rs` has the sha256 above, and every other `.rs` and `.txt`
  under `programs/vault/src` is byte-identical to disk except the three other units' modules
  (`fee_deposits.rs`, `redemption.rs`, `vault_maintenance.rs`), which are behind their own cargo features and
  are not in this unit's build. Conf: `rule_sanity: basic`, `loop_iter: 2`, no `optimistic_loop`,
  `global_timeout: 3600`, one summaries file (the setup's starting configuration; it names no function of the
  program; `summaries/protocol.txt` does not exist).
* **All 19 counterexamples** read with `cex`. Every value quoted in `expected_failures` and in the commentary
  is what the prover printed. None has an `Imprecision detected` line; every logged boolean is 0 or 1; every
  handler-level trace through a handler that makes a CPI contains that handler's CPI lines (the round-1 false
  success is gone, see point 8).
* **J1** (`b7eecc11…`): FINISHED; the two handler-level rounding-loss rules that are not in the module are
  VIOLATED there, as `status.json` says.
* **`vault_solvent` on this round's shared code** (`2c3643c9…`): FINISHED, seven steps VERIFIED.

Why ACCEPT: every rule has the program's code at the bottom, every assumption is the property's own
hypothesis, the proved invariant, or a declared assumption on a rule that fails anyway; the strict rules are
all present; every round-1 blocking item was carried out and I could confirm each against the job; the last
full run is clean. What remains is wording for the report, given as `Commentary:` notes.

## judge.md points 1-9

### 1. What code is under test: no issue

* 44 handler rules call `crate::processor::process_{deposit,deposit_exact,deposit_with_fee,
  deposit_with_fee_exact,redeem_shares,update_reward,slash}` (the program has no entrypoint; these are its
  top-level functions) on `crate::certora_handler_accounts!`, whose lengths (8 / 8 / 9 / 9 / 8 / 2 / 6) and
  positions I checked against the five `load` functions (mint 3 or 4; other end of the transfer 4, 5, 6, 2;
  authority 5, 6, 5; fee account 2; token program 7, 8, 5).
* 7 validation rules call `crate::loaders::{DepositContext,DepositWithFeeContext,RedeemSharesContext,
  SlashContext}::load`. Program code. Each handler's first statement is `<Context>::load(accounts)?` on the
  caller's slice (read in all five handler files), `load` writes no account, and the condition is read before
  the call, so "a successful `load` implies C" gives "a successful handler implies C". Declared subject, cost
  stated in `partial`. Accepted as the properties' rules; a handler-level restatement would add nothing but
  solver time.
* 16 accounting rules call `crate::operations::vault_*` on a havoced `Vault`, and the rounding-loss rules
  measure with the program's own `Vault::convert_shares_to_assets`. Program code, declared, cost stated. In
  round 2 only `deposit_rounding_loss_bounded` rests on them alone (point 4).
* Functions the module defines: the predicate `no_assets_without_shares` (two getters) and macros. The shared
  `vault_of` is the expression of `VaultInfo::get`. No state transition is reimplemented.
* `mock_fn` token stand-ins (`invariants/cpi.rs`): each calls an effect-preserving cvlr-solana model
  (`spl_token_2022_transfer`, `spl_mint_to`, `spl_burn`, `spl_token_account_get_amount`) with the amount and
  accounts the program passed, so a rule over a balance or the supply is not hollow and is about the
  program's choice of amount and account, not about the model's arithmetic. The one constraint the stand-ins
  add (source balance >= amount, also for equal keys) has its source in the Token program:
  `process_transfer` returns `InsufficientFunds` before it looks at the keys (read in spl-token 3.5.0, which
  the workspace pins, and in 4.0.3). The model checks no owner, authority or mint and treats equal keys as a
  no-op: point 8.
* `mock_fn` PDA stand-ins (`invariants/pda.rs`): a stand-in for a hash; `Ok(arbitrary)` or
  `Err(InvalidSeeds)`, a superset of the real outcomes. No VERIFIED assertion rests on which address is
  derived. It is why one rule cannot be proved (point 8, failure 8).
* Verification-only code already in the program: `utils/guards.rs` (same success set; every rule is
  success-implies, none asserts `is_err()`); `utils/math.rs` `math_certora` (differs from native only on a
  zero divisor; the extra successes are no-ops, the assertions hold over the larger set, and no counterexample
  of J2 crosses a zero divisor: I checked the logged totals of all 19).
* Functions the prover left external (`Rc::drop_slow_*`, `drop_in_place<Signer>`,
  `drop_in_place<AccountInfo>`): destructors; no rule reads a reference count; no VERIFIED rule is cut off by
  them (no SANITY_FAILED, and the violated rules' traces run to the assertion after the post-state reads).
* Two positions with one key share no data. I went through the pairs again for the rules that read position
  1 or the mint position; the only pair the program does not reject and the Token program does not refuse is
  fee account == vault assets account in the fee deposits, declared in `partial` (see the property).

### 2. Vacuity and over-assumption: no issue

Every `cvlr_assume!`, by kind, checked rule by rule:
* The property's own hypothesis: `pre_shares == pre_supply`, `pre_assets <= pre_balance`,
  `no_assets_without_shares` ("if it holds before ... it holds after"); `vault_solvent` in
  `share_price_never_decreases` and `deposit_rounding_loss_bounded` ("for a solvent vault"), which is also
  the proved shared invariant.
* `reachable_state` (`vault_solvent` on the pre-state): on exactly 15 instantiations, and all 15 are VIOLATED
  in J2 (I matched the macro arguments against the verdicts). On a failing rule it can only remove
  counterexamples. Every VERIFIED instance of the same macros is `any_state`.
* One balance per key: on three failing rules only; a declared bare assumption with its three parts in the
  commentary; true of every on-chain state.
* `distinct_keys`: on three companions, a declared narrowing of the call; the strict rule stands beside each
  and fails on exactly the excluded case.
* Implicit pruning (vault data >= 226 bytes, token account >= 165, mint >= 82): the handler makes the same
  reads on the same accounts on every successful path the rule keeps.

No lemma, no assumed arithmetic fact. `rule_sanity: basic` and no SANITY_FAILED among the 48 VERIFIED rules,
on the build with the PDA stand-in, so the sanity verdicts of the rules through `process_deposit`,
`process_deposit_exact` and `process_slash` now count (the round-1 judge's reservation is settled).

### 3. Assertion weaker than the property: no issue beyond what `partial` declares

Equality for the supply; `<=` for backing; an exact-integer equality for movement; the cross-multiplied
price inequality over `NativeInt`s built from `u64`s (no product can wrap); `redeemable + 1 >= assets_in`,
whose one-atom tolerance is in the property text and in the README ("the loss ... is limited to 1 atom"); a
failed conversion counts as 0, the stricter reading. No other tolerance. No rule was weakened to pass: I
recomputed by hand why each VERIFIED arithmetic rule holds (plain and fee deposit: `t*S >= A*floor(t*S/A)`;
redemption: `floor(s*A/S)*S <= A*s`; exact deposit rounding: `q*A >= floor(q*A/S)*S`), and the instances
that hold only because `vault_deposit_assets_with_fee_exact` writes nothing are named as such in the
commentary. The opposite direction (a false property made to pass): two places, both declared, see the
properties `recorded_assets_track_token_movement` and `deposit_rounding_loss_bounded`.

### 4. Coverage: no issue

All nine titles are in `property_rules`; every handler each property names has a rule, or is covered through
its context's `load` rule with that said in `partial`. No skip. Nothing is left to another unit except
`vault_solvent`, whose seven steps I read as VERIFIED. `partial` exists for the seven properties with
something unestablished; the two without (`recorded_shares_equal_mint_supply`,
`vault_account_owned_by_program`) have nothing unestablished beyond their markings.

`deposit_rounding_loss_bounded` is on the accounting functions only. I accept that gap, as the round-1 judge
did, and do not ask for a third attempt: the two non-exact handler rules ran in J1 and failed the same way
(so nothing is hidden by leaving them out), and for the exact deposits the handler adds one hand-off of two
`VaultEffect` fields to the CPIs, which the VERIFIED handler rules `rule_assets_track_tokens_process_deposit_exact`
and `rule_shares_equal_mint_supply_process_deposit_exact` tie to the token amounts. `partial` says what the
level costs.

### 5. Loops: no issue

`loop_iter` 2, `optimistic_loop` off, no trip-count assumption, no unwinding violation in any trace.

### 6. Satisfy rules and probes: none, none needed

No `cvlr_satisfy!` in the module; all nine properties are success-implies or preservation. Nothing to
declare about witnesses. The availability consequence quoted in failure 6 ("deposits can no longer succeed")
is argued from the code here; see the Commentary note on where it is shown by probes.

### 7. `clog!` discipline: no issue

The round-1 gaps are closed: the token macros log recorded shares, recorded assets and `fee_bps` before the
call, `handler_implies!` logs the recorded totals, and each asserted boolean is bound, logged and then
asserted as the same value. All 19 counterexamples were legible without another run.

### 8. Expected failures: I agree with all 19 markings and their kinds

| rule(s) | recorded | my decision |
|---|---|---|
| `shares_equal_mint_supply`, `assets_track_tokens` at `process_deposit_with_fee_exact` | genuine | genuine. Recomputed: 13 / 14, `fee_bps` 127, amount 6 gives fee 0, 5 shares for 5 assets, supply 18 against 13 recorded. Any depositor, recorded accounts, the Token program only does what it is asked. |
| `assets_backed`, `assets_track_tokens` at `process_deposit` | genuine | BOTH, kind stands; see below. |
| `assets_track_tokens` at `process_slash` | genuine | genuine, low. The vault's own authority; a funded self-transfer is a no-op the Token program accepts (it returns `Ok` after its checks); needs the recorded slash admin. |
| share price at `process_deposit_exact` and `vault_deposit_assets_exact` | genuine | genuine. 2 / 3, amount 2: 1 share for 1 asset, 8 < 9. 8 / 12, amount 14: 9 shares for 13, 200 < 204. Any depositor. |
| rounding loss at `vault_deposit_assets`, `vault_deposit_assets_with_fee` | genuine | genuine and documented by the README. 8 / 13, amount 3: loss 2. 2 / 9, `fee_bps` 1250, amount 8: loss 2. |
| `no_assets_without_shares` at `process_update_reward` | genuine | genuine. Not a degenerate point: zero shares is the property's subject and its text names the consequence. |
| `rule_own_accounts_process_slash_assets_mint` | genuine | BOTH: no comparison at all in `SlashContext`; harm depends on the CPI the stub stands for; trusted slash admin. |
| `rule_own_accounts_process_slash_vault_assets` | prover limitation | prover limitation; see below. |
| seven `rule_vault_owned_by_program_*` | genuine | BOTH, one root cause; see the Commentary note on what survives the runtime. |

**The self-transfer at `process_deposit`.** The program lacks a guard its four siblings have (the
`require_ne!` is commented out in `processor/deposit.rs`), and it is a comparison with a key the vault
records, so it is the program's to make. The books diverging from the tokens additionally needs the Token
program to accept a transfer out of the vault's token account on the depositor's authority. Both markings
say both, name the two Token-program conditions, and quote counterexamples whose source is funded (3 / 3,
balance 3, amount 1; 0 / 0, balance 1, amount 1: read in J2). I keep `genuine issue`: the violation is not
only the model's, because it would survive a faithful authority check (a caller who is SPL owner or delegate
of the vault's token account, which the program neither records nor constrains and no instruction creates);
that was the orchestrator's own reason for declining the check. My brief says exactly one rule should carry
the missing guard as the genuine issue. Here two do, one per property, by the round-1 judge's explicit
decision and the generator's round-2 brief; in the `deposits` unit the same root cause is one
`genuine issue` rule and three `prover limitation` rules. Both labellings disclose the same two conditions,
and each strict rule here has its VERIFIED companion and its `partial` sentence, so nothing a reader needs
is missing. I do not hold the unit open for two `kind` strings; the Commentary note below says how the
report must count them. If the orchestrator wants one convention across units, it is a change to those two
strings and to no rule.

**`rule_own_accounts_process_slash_vault_assets`.** The J2 counterexample now reaches
`transferring assets from vault` (round 1's did not). The kind is right: the program does make an identity
check here (the PDA check), the stand-in makes its outcome arbitrary, and whether the PDA is the recorded
key is fixed when the vault is created, which no instruction does. No companion is possible in the
generator's files (a rule cannot observe or constrain the stand-in's result; the deterministic derivation
was declined). `partial` (b) says "NOT established". Marking a rule with a verdict this way is what the
round-2 brief asked for.

**Pre-states.** Each marking's account of how its state is reached is right against the code as verified:
first deposit into an empty vault (equal-price branch), a plain token transfer, the permissionless
`process_update_reward` (`UpdateRewardContext` checks only the recorded key). All start solvent. See the
Commentary note on what that account rests on in the shipped source.

### 9. Rule granularity: no issue

One rule per handler or context from one macro per property; the slash's roles are split. The multi-condition
`load` rules are all VERIFIED and log each condition by name.

## Per property

**recorded_shares_equal_mint_supply.** Five handler rules, the text's hypothesis and assertion. Four VERIFIED
with nothing else assumed; `process_deposit_with_fee_exact` VIOLATED, genuine. "Its shares mint" is tied to
`vault.shares_mint` by the VERIFIED `rule_own_accounts_*_context_load`. No `partial` needed.

**recorded_assets_backed_by_vault_token_account.** Seven handler rules and one companion. Six strict rules
VERIFIED with only the hypothesis; `process_deposit` VIOLATED (BOTH), its companion VERIFIED. `partial` is
accurate, including the slash's account being whatever the PDA check accepts and the missing base case.

**recorded_assets_track_token_movement.** Six strict rules and two companions. Three strict VERIFIED with no
assumption, three VIOLATED and rightly marked, both companions VERIFIED. `partial` states that for a vault
whose recorded fee account is its assets account the property is false by the code and that the VERIFIED
fee-deposit rule cannot show it. Accepted as a declared gap: the model cannot express it, the rule was not
shaped to avoid it, and the mapping says so.

**share_price_never_decreases.** Six handler rules (now the property's rules) and six accounting rules.
Five of each VERIFIED, the exact deposit VIOLATED at both levels (genuine). `partial` says what the two
VERIFIED rules at `process_deposit_with_fee_exact` do not mean.

**deposit_rounding_loss_bounded.** Four accounting rules; the exact two VERIFIED (loss 0 by the algebra
above), the non-exact two VIOLATED (genuine, documented). Tolerance sourced. Level accepted (point 4).
`partial` is truthful, including that J1's handler-level failures are not module verdicts.

**no_assets_without_shares.** Seven handler steps and six accounting steps. All VERIFIED except the reward
step (genuine). The VERIFIED steps assume only the predicate. The writer list is complete (`mint_shares`,
`burn_shares`, `add_token`, `del_token`). `partial`: preservation only, and one step fails, so it is not an
invariant of the program.

**user_fund_movements_require_signer.** Three `load` rules, VERIFIED, nothing assumed; `Signer` is the
program's own type. Covers the five handlers. `partial` says the CPI's authority is not observable.

**handlers_accept_only_the_vaults_own_accounts.** Every role of every handler has a rule. Five VERIFIED; the
slash's mint VIOLATED (BOTH); the slash's vault assets account VIOLATED (prover limitation). `partial` (a),
(b), (c) is what round 1 asked for.

**vault_account_owned_by_program.** Seven handler rules, all VIOLATED on real paths, all `genuine issue`
with the per-handler statement of what the runtime does. One root cause.

## Round-1 feedback: item by item

| item | status |
|---|---|
| 1. Re-derive the two slash markings from a real path | done. Both rules still VIOLATED; both J2 traces contain `transferring assets from vault`; `reason` and `pre_state` are J2's; the first names `invariants/pda.rs`. Of the 16 handler-level counterexamples, the 14 through a handler that makes a CPI contain its CPI lines, and the 2 through `process_update_reward` show the handler and its validation (I read all 16). |
| 2. Companions and handler-level rules back | done. Three `..._distinct_accounts` in the module, mapped, VERIFIED. Six share-price and seven no-assets handler rules in the module, all with a verdict, accounting rules beside them. |
| 3. `partial` for `handlers_accept_only_the_vaults_own_accounts` | done, with (c) added. |
| 4. Authority and funds in the two `process_deposit` markings; a funded counterexample | done. |
| 5. Log the totals; `vault_solvent` on the failing instances only; quote round-2 counterexamples | done; verified instances left without it. |
| 6. Shared `certora_handler_accounts!`; stale text | done. One module comment ("the slowest rules of the module") is inexact; the commentary says so and gives the measurements. |
| "For round 2": sanity verdicts on the new build; the limitation marking kept; J8 | done (point 2; failure 8). |
| Commentary 1 to 6 | carried, each where it applies. |

Rebuttals: none filed, none needed. Where I differ from the round-1 judge: nowhere on a verdict or a kind.

## Blocking feedback

None. The module, the markings, `partial`, the settings and the absence of summaries stand as they are.

## Notes for the report

Commentary: The self-transfer at `process_deposit` (failure 2) is ONE finding, the same as the `deposits`
unit's `rule_deposit_rejects_vault_assets_account_as_source_process_deposit`. State it as BOTH: the handler
lacks a guard its four siblings have, and books credited for nothing additionally need the Token program to
accept a transfer out of the vault's token account on the caller's authority, which it does only for that
account's SPL owner or delegate. It must not read as "anyone can credit the vault for free". Say that the two
rules here are labelled `genuine issue` while the consequence rules of the same cause in `deposits` are
labelled `prover limitation`, and that both mean the same thing: for a vault whose token account the caller
has no SPL authority over, the two properties are not shown violated on chain. The workspace pins spl-token
3.5.0; the order of checks quoted from 4.0.3 is the same there.

Commentary: Every pre-state with fewer recorded shares than assets (the supply counterexample of failure 1,
failures 3, 4, 5) and failure 6 itself are reached through `process_update_reward` reading the vault's token
balance. In the verified build that read is the stand-in; in the shipped source `spl_token_account_amount`
is a stub that returns 0, with which the handler books nothing. Say beside each that the finding is about
the program as its comments intend it, and that without a booked reward a vault that starts with equal
totals keeps them equal and never rounds.

Commentary: The seven `vault_account_owned_by_program` failures are one finding (no owner check in
`VaultInfo::try_from`). On chain: the three writing deposits are stopped by the runtime, not by the program;
for `process_redeem_shares`, `process_slash` and `process_update_reward` the only forged-vault calls the
runtime lets through are a redemption or slash of 0 and a reward call with nothing to book, which move no
token, so the sentence "what a non-writing call can move depends on the authority the stubbed CPIs sign
with" applies in substance only to `process_deposit_with_fee_exact`, the one handler that moves tokens
without writing the vault.

Commentary: Beside the VERIFIED `rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee_exact` say
that it measures the loss at the recorded price only, and that the handler's depositor is not protected:
the shares it receives are not recorded (failure 1). Worked from the code, not a prover result: into an
empty vault, `process_deposit_with_fee_exact(100)` moves 100 tokens and mints 100 shares while the books
stay 0 / 0, and `process_redeem_shares(100)` then fails in `Vault::burn_shares`. For `process_deposit_exact`
say that the one-atom bound is established on `vault_deposit_assets_exact`, and reaches the token amounts by
composition with two VERIFIED handler rules, not by one rule. J1's two handler-level failures are evidence
from a side job, not verdicts of the module.

Commentary: `rule_own_accounts_process_slash_vault_assets` is neither a finding nor a verification. Report
"not established", with the observation from the code: `SlashContext` checks the account against the PDA
only and never against `vault.vault_assets_account`; the two agree only in a vault created with the recorded
key equal to that PDA.

Commentary: Count once across units: the exact deposit lowering the share price (failure 4; `deposits`
finding 2) and the reward booked on a vault without shares (failure 6; `deposits` finding 3). That deposits
are then blocked is shown by unreachable probes with reached controls in the `deposits` unit for
`process_deposit` and `process_deposit_exact`; for `process_deposit_with_fee` it is read from the code here.

Commentary: Failure 3 (slash into the vault's own account) and failure 7 (the slash's mint) need the recorded
slash admin, who can already take the vault's assets; present them as missing validation, not as a way to
take value.

Commentary: The commentary speaks of three counterexamples through `process_update_reward`; J2 has two
(`rule_no_assets_without_shares_process_update_reward`, `rule_vault_owned_by_program_process_update_reward`);
`rule_own_accounts_process_update_reward` is VERIFIED.

Commentary: Every VERIFIED rule through `process_deposit`, `process_deposit_exact` or `process_slash` holds
for whichever account the PDA check accepts, and every token-level verdict is about the program's wiring to
the cvlr-solana token models. The three `invariant` properties and `vault_solvent` are preservation only:
no instruction creates a vault.
