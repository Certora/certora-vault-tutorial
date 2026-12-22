VERDICT: REJECT

# protocol: judge review, round 1

Reviewed: `programs/vault/src/certora/specs/protocol.rs` (806 lines, 52 rules, read from disk),
against `certora/properties/protocol.properties.json` (9 properties). Also read in full:
`judge.md`, `cvlr.md`, the reference `README.md`, `properties.md`, `author.md` ("State invariants",
"When a rule should fail"); `lib.rs`, `state.rs`, `errors.rs`, `constants.rs`, `instruction.rs`,
`utils/`, `operations/`, `processor/` (including the uncompiled `collect_fee.rs`), `loaders/`;
`specs/invariants.rs`, `invariants/{cpi,pda,support}.rs`, `specs/invariant_rules.rs` and its status
and judge verdict; `source_edits.json`, `dependency_moves.json`, `phase4_classes.md`, the repository
`README.md`, `application.json`; `protocol.status.json`, `protocol.commentary.md`; cvlr-solana 0.4.7
`token.rs`, cvlr-mathint 0.6.4 (`muldiv`), cvlr-nondet 0.6.4 (`alloc_mut_ref_havoced`), spl-token
4.0.3 `processor.rs` (`process_transfer`). Job J4 (`c50fb359...`) read with `certora-cvlr wait`:
FINISHED, 34 VERIFIED / 18 VIOLATED, identical to `status.json`. Eight counterexamples of J4 read
with `certora-cvlr cex`. The extended module of J8 was read from its submission archive.

Why REJECT, in one paragraph: the module is honest and well built (no harness-written code under
test, no hidden assumption, every property mapped, every failure explained with who acts), and most
of its markings are right. But it cannot be accepted as it stands, because (1) two expected-failure
markings quote counterexamples that are a false success of the old PDA summary, which the author
did not notice; (2) rules the author itself showed to be needed and feasible were removed only for
the 25-minute limit, leaving claims in `status.json` that rest on rules not in the module; (3) one
property has an unestablished part and no `partial` entry. All three need the module or the status
file changed, which under judge.md is blocking. None of it is a reason to distrust the findings.

## judge.md points

### 1. What code is under test: no issue with authorship; three declared narrowings, one to undo

* Handler rules (32): `crate::processor::process_*`, defined in `processor/*.rs`. The program has
  no entrypoint, so these are its top-level functions.
* Validation rules (7, `load_implies!`): `crate::loaders::{DepositContext,DepositWithFeeContext,
  RedeemSharesContext,SlashContext}::load`. Program code. Each handler's first statement is
  `<Context>::load(accounts)?` (checked in all five handler files), so "a successful `load` implies
  C" does give "a successful handler implies C". Declared subject and cost are in the commentary.
  Accepted as the properties' rules.
* Accounting rules (16): `crate::operations::vault_*` on a havoced `Vault`, and the program's own
  `Vault::convert_shares_to_assets` as the measure in the rounding-loss rules. Program code;
  declared, cost stated. See point 4 for which of them must get a handler-level rule in round 2.
* Functions the module defines: `no_assets_without_shares` (a predicate over two getters) and
  macros. `vault_of` (shared) is the same expression as `VaultInfo::get`. No state transition is
  reimplemented. No issue.
* Verification-only code already in the program, weighed:
  * `utils/guards.rs`: `require*!` panics instead of returning `Err`. Same success set; every rule
    is success-implies; no rule asserts `is_err()`. No issue.
  * `utils/math.rs` `math_certora`: equal to the native versions except on a zero divisor (0 instead
    of `Err`). I checked each driven function: for a solvent vault the only zero divisor is
    `shares == 0 < assets` in `convert_shares_to_assets`; the extra successes are `redeem(0)` and a
    `deposit_with_fee_exact` that computes 0 shares, both no-ops. Assertions hold over the larger
    success set, so no VERIFIED verdict is affected. It matters for counterexamples only (point 7).
  * `processor/spl_token_utils.rs`: the shipped CPIs are EMPTY STUBS; `mock_fn` points them at
    `invariants/cpi.rs`, built on the cvlr-solana token models. The directions and amounts are
    right (`from_user`: user -> vault; `mint_shares`: supply and destination up; `burn`: both
    down; `from_vault`: vault -> destination; `spl_token_account_amount`: the balance). The rules
    that read balances or supply assert a relation between the program's books and what the
    program asked the CPI to move, so they are about the program's choice of amount and accounts,
    not about the stand-in's arithmetic. Accepted, with the caveat the report must carry (see
    Commentary 1). Two things the model does that the Token program does not, both on a transfer
    between equal keys: it checks no authority, and it does not check that the source holds
    `amount` (spl-token 4.0.3 `process_transfer` returns `InsufficientFunds` and runs
    `validate_owner` BEFORE the self-transfer early return). Point 8 uses this.
  * `state.rs` PDA stand-ins (`invariants/pda.rs`, barrier): each derivation returns an arbitrary
    well-formed result. Over-approximation; sound for assertions; no rule can establish which
    account the PDA check accepts.
* Account model: one `cvlr_new_account_info()` per position; equal keys never share data. I went
  through every pair of positions for every handler. The only pair where the real runtime would
  behave differently AND the Token program would not refuse the call is fee account == vault
  assets account in the two fee deposits (declared in `partial`; see the property section). Every
  other equal-key pair is either rejected by the program (`SelfTransfer`, `assets_mint !=
  shares_mint`), refused by the Token program (mint mismatch, a mint used as a token account), or
  a self-transfer the model treats as a no-op like the Token program does.

### 2. Vacuity and over-assumption: no issue

Every `cvlr_assume!` in the module is one of: the property's own induction hypothesis
(`pre_shares == pre_supply`, `pre_assets <= pre_balance`, `no_assets_without_shares`), stated in
the property text ("if it holds before ... it holds after"); or `vault_solvent`, which is both in
the property text ("for a solvent vault") and the proved shared invariant (seven VERIFIED steps,
accepted, no expected failure among them, no base case because nothing creates a `Vault`). There
is no key, owner, signer, length or balance assumption. The implicit pruning (account data shorter
than 165 / 82 / 226 bytes; a source short of funds; an overflow in the model) removes only
executions the real call fails on. No lemma is used. All 34 VERIFIED rules passed the sanity check
in J4; see "For round 2" on why the sanity verdicts of the rules through `process_deposit`,
`process_deposit_exact` and `process_slash` have to be read again.

### 3. Assertion weaker than the property: two green rules that say less than they seem to

Assertions match the property texts: equality for the supply, `<=` for backing, an exact-integer
equality for movement, the cross-multiplied price inequality, `redeemable + 1 >= assets_in` (the
one-atom tolerance is in the property text and in the README, "the loss ... is limited to 1
atom"). No rule was weakened to pass; the strict rules are present where they fail. Two things:

* `rule_assets_track_tokens_process_deposit_with_fee` is VERIFIED, and on chain the property is
  false for a vault whose recorded fee account IS its assets account: the fee then lands in the
  vault's token account and is not recorded. The model cannot show it (two positions never share
  data) and the program does not reject that configuration. `partial` says the first half. Accepted
  as a declared gap; Commentary 3 says what the report must add.
* At `process_deposit_with_fee_exact` three rules are VERIFIED only because the accounting function
  writes nothing: `rule_share_price_never_decreases_vault_deposit_assets_with_fee_exact`,
  `rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee_exact`,
  `rule_no_assets_without_shares_vault_deposit_assets_with_fee_exact`. The commentary says so for
  the second only. Commentary 4.

### 4. Coverage: one missing `partial` entry; handler-level rules owed where they are feasible

All nine titles are in `property_rules`; every handler each property names has a rule (checked
handler by handler, and account index by account index against the `load` functions: mint 3 / 4,
other end of the transfer 4 / 5 / 6 / 2, authority 5 / 6 / 5). No skip. No part is left to another
unit except `vault_solvent`, whose steps I can see.

* Missing: `handlers_accept_only_the_vaults_own_accounts` has no `partial` entry although one of
  its parts (the vault assets account at `process_slash`) is not established, and five handlers
  plus the slash's token program are shown on `load` only. Blocking item 3.
* `share_price_never_decreases` and `no_assets_without_shares` are mapped to accounting-function
  rules only because of the 25-minute limit. The author's own jobs show the handler-level rules
  finish (J5: six `no_assets_without_shares` steps VERIFIED at 5 to 20 solver seconds; J6: all six
  share-price rules got a verdict). Both properties are about what a successful HANDLER does. With
  the 60-minute limit they must be attempted. Blocking item 2.
* `deposit_rounding_loss_bounded` on the accounting functions: gap accepted. The quantities are
  the two amounts the handler hands to the CPIs, one line of code away from the token amounts, and
  the handler-level rules of the two exact deposits timed out at 31 % and 10 % of splits. The
  `partial` entry is adequate. Not required again.
* `user_fund_movements_require_signer` on `load`: accepted. The remaining gap (that the CPI is made
  under the same account) is not observable while the stand-ins ignore the authority; `partial`
  says so. A matter for the shared `cpi.rs`, not for this module.

### 5. Loops: no issue

`loop_iter` 2, `optimistic_loop` off, no trip-count assumption. The only loop near a rule is the
drop of the account array, avoided with `core::mem::forget` and explained.

### 6. Satisfy rules and probes: none, and none needed

No `cvlr_satisfy!` in the module. No property here claims that a call is possible; all nine are
success-implies or invariants. Nothing to declare about witnesses.

### 7. `clog!` discipline: two gaps that cost a counterexample its meaning

Every asserted value is logged before its assertion. Two gaps, both about reading a failure:

* The token-consistency rules do not log the vault's other total or `fee_bps`. The J4
  counterexample of `rule_shares_equal_mint_supply_process_deposit_with_fee_exact` (shares 3 =
  supply 3, amount 6, supply 18) can only be shown to start insolvent by arithmetic (15 shares for
  at most 6 assets needs `assets <= 1`).
* `handler_implies!` logs only the boolean. The counterexamples of
  `rule_vault_owned_by_program_process_redeem_shares` (`redeem(0)`) and
  `..._process_deposit_with_fee_exact` cannot be told apart from a success that exists only in the
  verified build (the zero-divisor no-ops of point 1). The author says as much. Blocking item 5.

### 8. Expected failures: 16 of 18 markings hold; two rest on a false success; kinds decided

I checked each marking against the code, and eight against the counterexample itself.

**Two counterexamples are not the program's.** In J4:

* `rule_own_accounts_process_slash_vault_assets`: trace is `process_slash` -> `SlashContext::load`
  -> `validate`, then the assertion. There is NO `transferring assets from vault` line.
* `rule_vault_owned_by_program_process_slash` (`amount 1`): the same, no transfer line.

`rule_own_accounts_process_slash_assets_mint`, same job and handler, does show the line, and the
stand-in logs it before anything else. So in those two counterexamples the handler "succeeded"
without ever reaching its CPI: this is exactly the false success of the old
`create_program_address` summary that the barrier removed. The commentary says every
counterexample was read; this was not seen. The defects behind them are still visible in the code
(`VaultInfo::try_from` compares no owner; `SlashContext::validate` has no recorded-key
comparison), and I expect both rules to stay VIOLATED on real paths. But a marking must describe a
counterexample the program can produce. Blocking item 1.

**Kinds, decided:**

| rule(s) | author | my decision |
|---|---|---|
| `shares_equal_mint_supply` and `assets_track_tokens` at `process_deposit_with_fee_exact` | genuine | genuine. `vault_deposit_assets_with_fee_exact` never calls `mint_shares` / `add_token`. Any depositor, recorded accounts, no authority, the Token program only does what it is asked. State-independent. The J4 supply counterexample starts insolvent (excluded by the proved invariant): the marking says so and gives J1's reachable one; round 2 must produce a reachable one itself (item 5). |
| `assets_backed`, `assets_track_tokens` at `process_deposit` | genuine | BOTH, and the report must say both. The program lacks a guard its four siblings have (commented-out `require_ne!`): that is the program's. The books diverging from the tokens additionally needs the Token program to accept a transfer OUT of the vault's token account authorised by the depositor's signer; it refuses unless that signer is the account's SPL owner or delegate, and the source's comments name a PDA as that owner. It also needs `balance >= amount`, which the model skips for equal keys: the J4 `assets_backed` counterexample (balance 0, amount 1) is refused on chain for insufficient funds as well. Kind stays `genuine issue` for the missing guard; the marking is right to state the condition, and must add the funds condition. |
| `assets_track_tokens` at `process_slash` | genuine | genuine, low: needs the recorded `slash_admin` to name the vault's own account as destination. No external program has to misbehave (the vault's own authority; a funded self-transfer is a no-op). The marking says who acts. |
| `share_price_never_decreases` at `vault_deposit_assets_exact` | genuine | genuine. Checked by hand: 8 / 12, amount 14 -> 9 shares for floor(13.5) = 13 assets -> 17 / 25, 200 < 204. Reachable as described (deposit 8, donate 4, permissionless reward, exact deposit). Any depositor. The unused `convert_shares_to_assets_ceil` shows the intended rounding. |
| `deposit_rounding_loss_bounded` at `vault_deposit_assets`, `vault_deposit_assets_with_fee` | genuine | genuine, and DOCUMENTED: the README describes this attack and offers the exact deposit as the mitigation. Both counterexamples checked by hand (loss 2 atoms each) and both pre-states are reachable as described. Commentary 5. |
| `no_assets_without_shares` at `process_update_reward` | genuine | genuine. 0 / 0 vault, a plain token transfer, the permissionless reward: afterwards every plain, exact and fee deposit computes 0 shares and is refused. Anyone can do it; only the slash admin can undo it. Not a degenerate point: zero shares is the property's subject. |
| `rule_own_accounts_process_slash_assets_mint` | genuine | BOTH. The program lacks the comparison every other context has: the program's. Harm needs more: a plain `Transfer` ignores the mint, a `TransferChecked` refuses a wrong one, and the caller is the trusted `slash_admin`. Real path in J4 (transfer line present). |
| `rule_own_accounts_process_slash_vault_assets` | prover limitation | prover limitation, kept, but the reason must be rewritten: it now rests on the stand-in of `invariants/pda.rs`, not on the setup summary, and the J4 counterexample is void (above). What stays true from the code: the slash context has no recorded-key comparison and relies on "recorded key == PDA of the recorded bump", a fact fixed when the vault is created, which no instruction does or checks. |
| seven `rule_vault_owned_by_program_*` | genuine | BOTH, per handler. The owner check is the program's own to make and no handler makes it. On chain the runtime refuses an instruction that changes the data of an account the program does not own. Every success of `process_deposit`, `process_deposit_exact` and `process_deposit_with_fee` writes `shares` and `assets` (both guarded `> 0`), so for those three the guarantee holds on chain through the runtime, not through the program. It does not hold for `process_deposit_with_fee_exact` (never writes the vault) nor for the calls of redeem, slash and reward that change nothing. What such a call can then move depends on the signer seeds of the stubbed CPIs, which the source does not contain. The markings say this. |

No marking is on a degenerate point of a formula. No counterexample has an imprecision line or an
out-of-type narrow value (the logged booleans are 0 / 1). Opposite direction (a property that does
not hold, made to pass): the two cases of point 3, both declared or to be stated.

### 9. Rule granularity: no issue

One rule per handler or per context from one macro per property; the slash's roles are split so
each has a verdict. The combined token rules that timed out in J2 were split, correctly.

## Per property

**recorded_shares_equal_mint_supply.** Five handler rules; assertion and hypothesis as the text.
"Its shares mint" is the account in the shares-mint position, which each of the five handlers
requires to be `vault.shares_mint` (`rule_own_accounts_*_context_load`). Four VERIFIED, one
VIOLATED and rightly marked. No `partial` needed. Fix the counterexample's reachability (item 5).

**recorded_assets_backed_by_vault_token_account.** Seven handler rules. Six VERIFIED;
`process_deposit` VIOLATED (BOTH, above). The `partial` entry is accurate; its last sentence must
name the PDA stand-in. The companion for distinct keys must come back (item 2).

**recorded_assets_track_token_movement.** Six handler rules, no assumption. Three VERIFIED, three
VIOLATED and rightly marked. Same `partial`, same companion need for `process_deposit` and
`process_slash`. See Commentary 3 for the fee-account case.

**share_price_never_decreases.** Six accounting rules; five VERIFIED, the exact deposit VIOLATED
(genuine). The assertion is the text's. Handler-level rules must be attempted (item 2).

**deposit_rounding_loss_bounded.** Four accounting rules; the two exact VERIFIED (I checked the
algebra: the loss is in fact 0), the two non-exact VIOLATED (genuine, documented). Tolerance
sourced. Accounting level accepted with the `partial` as written.

**no_assets_without_shares.** Six accounting steps VERIFIED (checked by hand, including the
insolvent pre-states the rule does not exclude), the reward step on the handler VIOLATED
(genuine). The writer list is complete (`mint_shares`, `burn_shares`, `add_token`, `del_token`;
`with_fee_exact` stepped although it writes nothing). Handler-level steps must come back (item 2).

**user_fund_movements_require_signer.** Three `load` rules, all VERIFIED; `Signer::try_from`
panics on a non-signer and the three contexts use it for the authority. Covers the five handlers.
`partial` adequate.

**handlers_accept_only_the_vaults_own_accounts.** Every role of every handler has a rule. Five
VERIFIED, slash's mint VIOLATED (BOTH), slash's vault assets VIOLATED (prover limitation, to be
re-read). `partial` entry missing (item 3).

**vault_account_owned_by_program.** Seven handler rules, all VIOLATED, all rightly `genuine issue`
with the "both" statement; the slash one to be re-derived from a real counterexample (item 1).

## Blocking feedback

1. **Re-derive the two markings whose counterexample is a false success.**
   `rule_own_accounts_process_slash_vault_assets` and `rule_vault_owned_by_program_process_slash`:
   after the round 2 full run, read each counterexample again and check that its trace reaches
   `transferring assets from vault`. Write `reason` and `pre_state` from that counterexample. For
   the first, name the stand-in (`invariants/pda.rs`: an arbitrary derived address) as the cause,
   not the setup summary of `Pubkey::create_program_address`. If either rule comes back VERIFIED,
   remove its marking. Apply the same trace check (the handler's CPI lines are present) to every
   other handler-level counterexample before it is quoted.

2. **Bring back the rules that were removed only for the 25-minute limit** (source in J8's archive,
   `.certora_internal/abdd2c84a8dd4b76baa3044d26ece67f.zip`):
   * Required: `rule_assets_backed_process_deposit_distinct_accounts`,
     `rule_assets_track_tokens_process_deposit_distinct_accounts`,
     `rule_assets_track_tokens_process_slash_distinct_accounts`. Today `status.json` says "with the
     two keys different the rule holds" on the strength of rules that are not in the module. Keep
     the strict rules beside them, marked as now; map the companions under the same properties and
     state their one assumption about the call in the commentary.
   * Required attempt: the six `rule_share_price_never_decreases_process_*` and the six
     `rule_no_assets_without_shares_process_*` handler rules. Time them first in a `--rule` job
     under the 60-minute limit. Those that finish with margin go into the module and become the
     property's rules (the accounting rules may stay beside them: they cost seconds and give the
     readable counterexample); for any that does not, keep the accounting rule as the property's
     rule and name the timeout in `partial`. Do not hand over a module whose full run cannot finish:
     if the full module does not fit one 60-minute job, drop the slowest handler-level rule and say
     which.
   * Not required: handler-level rounding-loss, signer and recorded-account rules.

3. **Add a `partial` entry for `handlers_accept_only_the_vaults_own_accounts`**: (a) for the five
   deposit / redeem handlers and the slash's token program the conditions are shown on
   `<Context>::load`, the handler's first statement; (b) that `process_slash` takes the recorded
   vault assets account is NOT established: the slash context compares the account only with the
   PDA derivation, which the stand-in leaves arbitrary, and never with
   `vault.vault_assets_account`.

4. **State the Token program's two conditions in the two `process_deposit` self-transfer
   markings**: authority (already there) and `balance >= amount` (missing). Quote a counterexample
   in which the vault's balance covers the amount, or say that the J4 one does not.

5. **Make the failing rules' counterexamples readable and reachable.**
   * In the token-consistency macros log the vault's `num_shares`, `num_assets` and `fee_bps`
     before the call; in `handler_implies!` log `num_shares` and `num_assets`, so a success that
     crosses a zero divisor (verified build only) can be recognised and named.
   * For the instances marked expected-to-fail, assume `vault_solvent` on the pre-state (it is
     proved; name the seven steps), so the prover's counterexample starts from a state the
     invariant admits. Leave the VERIFIED instances without it: they do not need it and are
     stronger without. Quote the round 2 counterexample in each marking, not J1's or J3's.

6. **Housekeeping that changes what a reader takes from the module**: use the shared
   `crate::certora_handler_accounts!` instead of the local `handler_accounts!`; correct the module
   doc and the commentary where they say a job is capped at 25 minutes and where they describe the
   PDA derivation as the setup's summary.

## For round 2 regardless of the verdict

* **Invalidated by the PDA change:** the two counterexamples of item 1. Possibly also the
  counterexample of any VIOLATED rule through `process_deposit`, `process_deposit_exact` or
  `process_slash` that I did not read; the six I read through those handlers besides the two above
  show real paths (CPI lines present, or the totals move).
* **Not invalidated:** no VERIFIED verdict. The old summary only added behaviours (a no-op
  "success"), and an assertion that held over the larger set holds over the smaller. But the
  SANITY verdicts of the VERIFIED rules through `process_deposit`, `process_deposit_exact` and
  `process_slash` were obtained while that false success existed and could have been satisfied by
  it alone. Round 2's vacuity checks are the first that count for them: read them.
* **The `prover limitation` marking** does not go away with the new stand-in: the derived address
  is still arbitrary and independent per call, so no rule can assume "the recorded key is the PDA"
  and prove the rest. The author's request 4 (a deterministic derivation) was not granted; the
  part stays unestablished and is reported as such.
* **Made possible by the barrier:** the 60-minute limit and the shared exact-length macro are what
  make item 2 affordable. Round 1 timing: J4 (52 rules) 11 minutes, J5 2, J6 26 with the two heavy
  rounding rules, J7 9.
* **For the orchestrator, not the generator** (shared `invariants/cpi.rs`): on a transfer between
  equal keys the model checks neither the authority nor the funds, and the Token program checks
  both first. Requiring `amount <= balance of the source` before the model's no-op would be
  faithful and would remove unreal counterexamples in every unit. An authority condition cannot be
  stated without knowing who the SPL owner of the vault's token account is.
* The author's handling of J8 (restoring the module to the source of the last complete full run and
  saying so) was the right call and is not held against the module.

## Commentary notes

Commentary 1: The report must say that every verdict about token balances or the mint supply is
about the program with its token CPIs replaced by the cvlr-solana models: the shipped CPI functions
are empty stubs (and `spl_token_account_amount` returns 0), so the stand-ins are the only
definition of what a CPI does. The findings are about the program as its comments intend it.

Commentary 2: For the `process_deposit` self-transfer and for the missing owner check, present the
finding as "the program lacks its own guard" and state separately what an exploit additionally
needs (the Token program's authority and funds checks; the runtime's write rule; the CPI signer
seeds that are not in the source). For `process_deposit`, `process_deposit_exact` and
`process_deposit_with_fee` say that the runtime, not the program, is what stops a forged vault.

Commentary 3: Beside the VERIFIED `rule_assets_track_tokens_process_deposit_with_fee`, say that it
does not cover a vault whose recorded fee account is its assets account, that by the code the
property is false there (the fee arrives in the vault's token account unrecorded and is later
booked as reward), and that `DepositWithFeeContext` does not reject that configuration. It is the
vault creator's configuration, a trusted party.

Commentary 4: Beside the three VERIFIED rules at `vault_deposit_assets_with_fee_exact` (share
price, rounding loss, no assets without shares), say that they hold because that function writes
nothing, and that the real backing of a share IS diluted there: shares are minted that the vault
does not count, a holder of them may be unable to redeem at all (`burn_shares` underflows when the
minted shares exceed the recorded ones), and the first redeemers are paid from assets that back
the others. That is finding 1, not a verification.

Commentary 5: Present the rounding loss of the two non-exact deposits as the inflation attack the
README itself documents, with the exact deposit as its stated mitigation (VERIFIED), and present
the share-price failure of the exact deposit next to it: the mitigation rounds the assets it takes
down, in the depositor's favour, which is what dilutes the existing holders.

Commentary 6: `no_assets_without_shares` and `vault_solvent` have no base case because no
instruction creates a `Vault`; the report must say the induction proves preservation only.
