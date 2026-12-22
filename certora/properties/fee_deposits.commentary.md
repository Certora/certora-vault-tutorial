# fee_deposits: commentary (round 2)

Module: `programs/vault/src/certora/specs/fee_deposits.rs`,
sha256 `46b10168d77090b34e6a9360c51582444842878500b5abebc4a97b682d4573b2`, unchanged since the last
job was submitted.
Last job, a full run of exactly that module (job 6):
https://prover.certora.com/output/60724/9e22bf1f0a6140ac954a18e4c094b141?anonymousKey=06f0823dd73adf1c287357aa4b04610b79ccca97
It gave every one of the 47 rules a verdict: 32 VERIFIED, 15 VIOLATED, no TIMEOUT, no
SANITY_FAILED. Every VERIFIED rule passed the vacuity check (`rule_sanity: basic`).

Built with `--features certora,certora_unit_fee_deposits`, cvlr 0.6.4 / cvlr-solana 0.4.7.
Settings: `loop_iter` 2, `optimistic_loop` off (the unit's default conf, unchanged). No summary
file was written. No program source, shared file or other component's file was touched.

`vault_solvent`, where this unit assumes it, rests on the orchestrator's re-run on the current
shared code, read once before hand-over: all seven steps VERIFIED
(`rule_vault_solvent_process_deposit`, `_process_deposit_exact`, `_process_deposit_with_fee`,
`_process_deposit_with_fee_exact`, `_process_redeem_shares`, `_process_slash`,
`_process_update_reward`), job
https://prover.certora.com/output/60724/2c3643c9803e46768de08f42feabb304?anonymousKey=ec9f6a78fba2b43e59f5e51854a40152f5ebd35f

## What every token-balance statement of this unit is about

Every statement below about a token balance or a mint supply is about the cvlr-solana token model
that `cvlr::mock_fn` puts in place of the program's CPI helpers (`invariants/cpi.rs`). In the
shipped source those helpers (`processor/spl_token_utils.rs`) are empty stubs that move nothing,
so the model is the only definition of what a CPI does here: a handler-level verdict says "the
program asks the token model to move X from A to B", not what the deployed binary moves. The model
performs none of the Token program's checks (owner, authority and signer, mint match), except that
a transfer assumes its source holds the amount, also when source and destination have equal keys.

The accounts are in disjoint memory and their keys may coincide. One account passed in two
positions exists only as two balances under one key, where the chain has one balance. So a
handler-level verdict covers pairwise-distinct token accounts. Two configurations the chain admits
are not represented:

* the vault's fee account being its own assets account (a choice of the vault's creator);
* the fee account being the depositor's assets account (a choice of the caller, who must own the
  fee account or be its delegate). This one has its own rules, the `_aliased` half of a case split; there the
  model's two balances were re-derived for the chain by hand (the one account falls by the net
  amount and receives nothing).

## Result in one paragraph

47 rules, 27 at the handlers and 20 at accounting functions. Every property about the two fee
handlers now has handler-level rules at both. VERIFIED at the handlers:
`fee_deposit_conserves_assets` and `fee_never_exceeds_configured_rate` at both;
`fee_deposit_total_cost_bounded` ("at most" at both, "exactly" at `process_deposit_with_fee` for a
fee account that is not the depositor's account); `fee_not_below_configured_rate` at
`process_deposit_with_fee` (same case); `fee_deposit_mints_for_net_assets_only` at
`process_deposit_with_fee` (both clauses) and its empty-vault clause at
`process_deposit_with_fee_exact`; of `zero_fee_rate_matches_plain_deposit`, "no fee transferred"
at both and the recorded-state comparison at `process_deposit_with_fee`. Both probes of
`fee_deposit_can_succeed` are reached, and `collected_fee_paid_once` is VERIFIED at its accounting
function. The 15 violations are four defects of the program (the exact fee deposit is never
recorded; the fee rounds to zero; the two fee paths apply the rate to different bases; the exact
path floors the assets taken) and the aliased half of the case split on the fee account's key, an
observation without a victim. All 15 counterexamples were read and recomputed from the source.

## Verdicts (last full job, job 6)

"H" drives a handler `crate::processor::process_deposit_with_fee` (`wf`) or
`crate::processor::process_deposit_with_fee_exact` (`wfe`); "A" drives an accounting function
`crate::operations::vault_deposit_assets_with_fee` (`wf`) or
`crate::operations::vault_deposit_assets_with_fee_exact` (`wfe`).

| rule | drives | assumes | verdict |
|---|---|---|---|
| `rule_fee_deposit_conserves_assets_with_fee` | H wf | three keys pairwise distinct (property text) | VERIFIED |
| `rule_fee_deposit_conserves_assets_with_fee_exact` | H wfe | three keys pairwise distinct (property text) | VERIFIED |
| `rule_fee_deposit_cost_exactly_amount_with_fee` | H wf | fee key != depositor key (case split) | VERIFIED |
| `rule_fee_deposit_cost_exactly_amount_with_fee_aliased` | H wf | fee key == depositor key, depositor holds >= amount; failing-rule pair | VIOLATED |
| `rule_fee_deposit_cost_at_most_amount_with_fee` | H wf | nothing | VERIFIED |
| `rule_fee_deposit_cost_at_most_amount_with_fee_exact` | H wfe | nothing | VERIFIED |
| `rule_fee_deposit_accounting_cost_exactly_amount_with_fee` | A wf | nothing | VERIFIED |
| `rule_fee_deposit_accounting_cost_at_most_amount_with_fee_exact` | A wfe | nothing | VERIFIED |
| `rule_fee_never_exceeds_rate_with_fee` | H wf | nothing | VERIFIED |
| `rule_fee_never_exceeds_rate_with_fee_exact` | H wfe | nothing | VERIFIED |
| `rule_fee_accounting_never_exceeds_rate_with_fee` | A wf | nothing | VERIFIED |
| `rule_fee_accounting_never_exceeds_rate_with_fee_exact` | A wfe | nothing | VERIFIED |
| `rule_fee_not_below_rate_with_fee` | H wf | fee key != depositor key (case split) | VERIFIED |
| `rule_fee_not_below_rate_with_fee_aliased` | H wf | fee key == depositor key, depositor holds >= amount; failing-rule pair | VIOLATED |
| `rule_fee_not_below_rate_with_fee_exact` | H wfe | fee key != depositor key; failing-rule pair | VIOLATED |
| `rule_fee_not_below_rate_with_fee_exact_aliased` | H wfe | fee key == depositor key, depositor holds >= amount; failing-rule pair | VIOLATED |
| `rule_fee_accounting_not_below_rate_with_fee` | A wf | nothing | VERIFIED |
| `rule_fee_accounting_not_below_rate_with_fee_exact` | A wfe | `vault_solvent` (failing rule) | VIOLATED |
| `rule_fee_accounting_exact_path_fee_is_floor_of_rate_on_net` | A wfe | `vault_solvent` | VERIFIED |
| `rule_fee_charged_when_rate_set_with_fee` | H wf | `fee_bps > 0` (property text); fee key != depositor key; failing-rule pair | VIOLATED |
| `rule_fee_charged_when_rate_set_with_fee_aliased` | H wf | `fee_bps > 0`; fee key == depositor key, depositor holds >= amount; failing-rule pair | VIOLATED |
| `rule_fee_charged_when_rate_set_with_fee_exact` | H wfe | `fee_bps > 0`; fee key != depositor key; failing-rule pair | VIOLATED |
| `rule_fee_charged_when_rate_set_with_fee_exact_aliased` | H wfe | `fee_bps > 0`; fee key == depositor key, depositor holds >= amount; failing-rule pair | VIOLATED |
| `rule_fee_accounting_charged_when_rate_set_with_fee` | A wf | `fee_bps > 0`; `vault_solvent` (failing rule) | VIOLATED |
| `rule_fee_accounting_charged_when_rate_set_with_fee_exact` | A wfe | `fee_bps > 0`; `vault_solvent` (failing rule) | VIOLATED |
| `rule_fee_deposit_mints_proportionally_with_fee` | H wf | `vault_solvent` (property text) | VERIFIED |
| `rule_fee_deposit_mints_proportionally_with_fee_exact` | H wfe | `vault_solvent` (property text); fee key != vault assets key (failing rule) | VIOLATED |
| `rule_fee_deposit_mints_one_to_one_on_empty_vault_with_fee` | H wf | recorded shares 0, assets 0 (property text) | VERIFIED |
| `rule_fee_deposit_mints_one_to_one_on_empty_vault_with_fee_exact` | H wfe | recorded shares 0, assets 0 (property text) | VERIFIED |
| `rule_fee_deposit_accounting_mints_proportionally_with_fee` | A wf | `vault_solvent` (property text) | VERIFIED |
| `rule_fee_deposit_accounting_mints_proportionally_with_fee_exact` | A wfe | `vault_solvent` (property text) | VIOLATED |
| `rule_fee_deposit_accounting_exact_path_mint_excess_below_one_atom` | A wfe | `vault_solvent` | VERIFIED |
| `rule_fee_deposit_accounting_mints_one_to_one_on_empty_vault_with_fee` | A wf | shares 0, assets 0 (property text) | VERIFIED |
| `rule_fee_deposit_accounting_mints_one_to_one_on_empty_vault_with_fee_exact` | A wfe | shares 0, assets 0 (property text) | VERIFIED |
| `rule_zero_fee_rate_transfers_no_fee_with_fee` | H wf | `fee_bps == 0` (property text) | VERIFIED |
| `rule_zero_fee_rate_transfers_no_fee_with_fee_exact` | H wfe | `fee_bps == 0` (property text) | VERIFIED |
| `rule_zero_fee_rate_matches_plain_deposit_with_fee` | H wf against `crate::operations::vault_deposit_assets` | `fee_bps == 0`; the second vault records the same shares and assets | VERIFIED |
| `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact` | H wfe against `crate::operations::vault_deposit_assets_exact` | `fee_bps == 0`; same shares and assets; `vault_solvent` (failing rule) | VIOLATED |
| `rule_zero_fee_rate_accounting_charges_no_fee_with_fee` | A wf | `fee_bps == 0` | VERIFIED |
| `rule_zero_fee_rate_accounting_charges_no_fee_with_fee_exact` | A wfe | `fee_bps == 0` | VERIFIED |
| `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee` | A wf against `crate::operations::vault_deposit_assets` | `fee_bps == 0`; same shares and assets | VERIFIED |
| `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact` | A wfe against `crate::operations::vault_deposit_assets_exact` | `fee_bps == 0`; same shares and assets | VIOLATED |
| `rule_fee_deposit_can_succeed_with_fee` (probe) | H wf | the pinned pre-state | VERIFIED = reached |
| `rule_fee_deposit_can_succeed_with_fee_exact` (probe) | H wfe | the pinned pre-state | VERIFIED = reached |
| `rule_fee_deposit_can_succeed_control` (control) | no program function: the probes' pre-state only | the pinned pre-state | VERIFIED = reached |
| `rule_collected_fee_paid_in_full_and_cleared` | `crate::operations::vault_collect_fee` | nothing | VERIFIED |
| `rule_collected_fee_repeat_pays_zero` | `crate::operations::vault_collect_fee` (twice) | nothing | VERIFIED |

"Failing-rule pair" is the two assumptions a handler rule carries when its statement fails,
described under "Assumptions".

## How the round-1 judge's points were addressed

Blocking feedback:

1. Every handler-level rule builds its accounts with `crate::certora_handler_accounts!(<handler>)`
   (nine accounts) and ends with `core::mem::forget(account_array)`. The final full run returned a
   verdict for every rule.
2. `rule_fee_deposit_conserves_assets_{with_fee,with_fee_exact}` run the property's own form
   (the three keys pairwise distinct) and are VERIFIED. They log the three key equalities. The
   unassumed form (`..._any_keys_...`) was run beside them in job 1 and timed out (path count
   about 2^16, 10 % and 28 % proved at the 60-minute limit); it "did not also finish", so it is
   not in the module.
3. `rule_fee_deposit_cost_at_most_amount_with_fee_exact` is back, with no assumption. VERIFIED.
4. The aliasing point is separated: the rule that carries the property assumes the fee account's
   key differs from the depositor's assets account's key (`fee_account_case!(distinct, ...)`).
   `rule_fee_deposit_cost_exactly_amount_with_fee` and `rule_fee_not_below_rate_with_fee` are
   VERIFIED, as the judge expected. `rule_fee_not_below_rate_with_fee_exact` and the two
   `rule_fee_charged_when_rate_set_*` rules are VIOLATED with all three token accounts distinct in
   the counterexample (`fee_is_user: 0`, `fee_is_vault: 0`) and the fee actually received shown.
5. One aliased-case rule per statement that uses the split (five rules, `_aliased`): the two keys
   assumed equal and the depositor's account assumed to hold at least `amount`, the property's
   formula unchanged. All five VIOLATED and marked as the judge's item 5 says (who must act, what
   the Token program must accept, that nobody but the caller is affected). The orchestrator
   decided not to amend the property texts. Note on the two `charged_when_rate_set` aliased rules:
   their counterexamples happen to have a computed fee of 0 (the rounding defect), which the
   markings say; the self-transfer with a positive computed fee is what the other three aliased
   counterexamples show.
6. New handler-level rules for what round 1 proved only on the `VaultEffect`:
   `rule_fee_never_exceeds_rate_{with_fee,with_fee_exact}` (no assumption, no case split),
   `rule_fee_deposit_mints_proportionally_with_fee`,
   `rule_fee_deposit_mints_one_to_one_on_empty_vault_{with_fee,with_fee_exact}`,
   `rule_zero_fee_rate_matches_plain_deposit_with_fee`. All VERIFIED. The accounting rules stay
   beside them.
7. The size of two defects is now given by rules at the accounting layer, both VERIFIED:
   `rule_fee_deposit_accounting_exact_path_mint_excess_below_one_atom` (`shares_to_user *
   assets_before <= (assets_to_vault + 1) * shares_before`) and
   `rule_fee_accounting_exact_path_fee_is_floor_of_rate_on_net` (`assets_to_fee * 10000 <=
   assets_to_vault * fee_bps < (assets_to_fee + 1) * 10000`). Both are mapped as
   characterizations of a defect, not as the property. The reason of the rate-base defect is
   reworded (an inconsistency between the two paths against the property's definition).
8. `partial` says, for every property with a handler-level rule, what the account model covers and
   names the two configurations it does not represent.
9. No `prover limitation` entry exists: every rule has a verdict.
   `rule_fee_deposit_mints_proportionally_with_fee_exact` is VIOLATED in the full run and is a
   `genuine issue` entry with its own counterexample; its reachability argument rests on the
   recorded shares and assets only and says that the token-side values are arbitrary. The probes
   are recorded as reached.

Point 7 of the review (`clog!`): the conservation rules log the three key equalities. The nine
failing handler rules that read token accounts log the key equalities their case rests on
(`fee_is_user`, `fee_is_vault`) and, where the fee account's gain is read, the depositor's balance
before and after. See "Rebuttals" for the one rule the point names that does not log `user_pre`.

"For round 2 regardless": the 16 accounting rules and the two `collected_fee` rules are kept
verbatim and re-earned their verdicts (unchanged); the probes, their pinned pre-state and the
control are kept (only the account array changed); the measurement conventions are kept. The two
"link" formulations of round 1 did not return: item 6's direct rules have verdicts.

## The rules, per property

Common to every handler rule: the accounts are `crate::certora_handler_accounts!(<handler>)`, the
handler is called with `.unwrap()` (the probes excepted), `core::mem::forget(account_array)` is the
last line. Account positions (`DepositWithFeeContext::load`): 0 vault, 1 vault assets account,
2 vault fee account, 3 assets mint, 4 shares mint, 5 depositor's assets account, 6 authority
(signer), 7 depositor's shares account, 8 token program. Token amounts are read with
`cvlr_solana::token::spl_token_account_get_amount`, the supply with `spl_mint_get_supply`, the
vault's recorded fields with the shared `vault_of`. Differences are stated as sums over
`NativeInt` or, where the property's wording presupposes a direction ("received", "minted",
"entered"), after an assertion of that direction, so that a balance moving the wrong way is a
violation and not a pruned path.

Assumptions no handler rule writes but all have, by pruning: the accounts a rule reads have at
least 165 bytes of data (82 for the mint, 226 for the vault), since the accessor panics otherwise;
the accessors assume the amount read fits `u64`. No `data_len`, owner, signer or lamports
assumption is written anywhere.

### fee_deposit_total_cost_bounded

* `rule_fee_deposit_cost_exactly_amount_with_fee`: `user_pre == user_post + amount` after
  `process_deposit_with_fee`, for a fee account whose key differs from the depositor's assets
  account's key. VERIFIED: the property's "exactly amount" clause at the handler for every
  depositor who is not the fee recipient.
* `rule_fee_deposit_cost_exactly_amount_with_fee_aliased`: the other half. VIOLATED: the
  aliasing observation below.
* `rule_fee_deposit_cost_at_most_amount_{with_fee,with_fee_exact}`: `user_pre <= user_post +
  amount`. No assumption, no case split. Both VERIFIED.
* `rule_fee_deposit_accounting_cost_exactly_amount_with_fee`: `assets_to_vault + assets_to_fee ==
  amount`. `rule_fee_deposit_accounting_cost_at_most_amount_with_fee_exact`: `<= amount`. No
  assumption. Both VERIFIED.

### fee_deposit_conserves_assets

* `rule_fee_deposit_conserves_assets_{with_fee,with_fee_exact}`: `user_post <= user_pre`,
  `vault_post >= vault_pre`, `fee_post >= fee_pre`, and `user_pre + vault_pre + fee_pre ==
  user_post + vault_post + fee_post`. Assumes the property's hypothesis, the three keys pairwise
  distinct; of the three inequalities the program enforces one itself (`SelfTransfer`). Both
  VERIFIED. What they test of the program is which accounts and amounts it passes to the two
  modelled transfers; each single modelled transfer preserves the sum by construction.

### fee_never_exceeds_configured_rate

* `rule_fee_never_exceeds_rate_{with_fee,with_fee_exact}`: with `fee` the fee account's gain and
  `assets_to_vault` the vault assets account's gain (both asserted non-negative first), `fee *
  10000 <= (assets_to_vault + fee) * fee_bps`. No assumption and no key comparison. Both VERIFIED.
* `rule_fee_accounting_never_exceeds_rate_{with_fee,with_fee_exact}`: the same on the returned
  effect. No assumption. Both VERIFIED.

### fee_not_below_configured_rate

* `rule_fee_not_below_rate_with_fee`: `(fee + 1) * 10000 > (assets_to_vault + fee) * fee_bps` on
  the two accounts' gains, for a fee account whose key differs from the depositor's. VERIFIED.
* `rule_fee_not_below_rate_with_fee_aliased`: the other half. VIOLATED: the aliasing observation.
* `rule_fee_not_below_rate_with_fee_exact` (distinct keys) and `..._exact_aliased`: VIOLATED; the
  rate-base defect, and in the aliased rule also the self-transfer.
* `rule_fee_accounting_not_below_rate_with_fee`: VERIFIED, no assumption.
  `rule_fee_accounting_not_below_rate_with_fee_exact`: VIOLATED, the rate-base defect.
* `rule_fee_accounting_exact_path_fee_is_floor_of_rate_on_net`: not a property of the batch; what
  the exact path charges is exactly the floor of the rate on the net amount. VERIFIED.

### fee_charged_whenever_rate_is_set

* `rule_fee_charged_when_rate_set_{with_fee,with_fee_exact}` (distinct keys) and their `_aliased`
  halves: assume `fee_bps > 0`; if the shares mint's supply went up, the fee account's amount went
  up. All four VIOLATED: the fee rounds to zero.
* `rule_fee_accounting_charged_when_rate_set_{with_fee,with_fee_exact}`: if `shares_to_user > 0`
  then `assets_to_fee > 0`. Both VIOLATED: the same defect.

### fee_deposit_mints_for_net_assets_only

* `rule_fee_deposit_mints_proportionally_{with_fee,with_fee_exact}`: with `minted` the supply's
  gain and `assets_to_vault` the vault assets account's gain (both asserted non-negative first),
  `minted * assets_before <= assets_to_vault * shares_before`; `vault_solvent` assumed as the
  property says. VERIFIED for `process_deposit_with_fee`; VIOLATED for
  `process_deposit_with_fee_exact` (the flooring defect).
* `rule_fee_deposit_mints_one_to_one_on_empty_vault_{with_fee,with_fee_exact}`: recorded shares 0
  and assets 0 assumed (the property's case); the supply's gain equals the vault assets account's
  gain. Both VERIFIED.
* The four accounting rules of the same two statements: as at the handlers (VERIFIED, VIOLATED,
  VERIFIED, VERIFIED).
* `rule_fee_deposit_accounting_exact_path_mint_excess_below_one_atom`: not a property of the
  batch; the size of the flooring defect. VERIFIED.

### zero_fee_rate_matches_plain_deposit

Which way, and what it costs: the fee side is the handler on the accounts (and, beside it, the fee
accounting function); the plain side is the plain deposit's accounting function
(`vault_deposit_assets` for `process_deposit`, `vault_deposit_assets_exact` for
`process_deposit_exact`) on a second, arbitrary `Vault` assumed to record the same shares and
assets. `process_deposit` and `process_deposit_exact` are not run as handlers: each one's only
write to the vault is that accounting call. Their account validation, PDA checks and CPIs are
outside, as is the question whether one side succeeds whenever the other does: both calls are
`.unwrap()`ed and a failing call is pruned, not observed.

* `rule_zero_fee_rate_matches_plain_deposit_with_fee`: the vault account's recorded shares and
  assets after `process_deposit_with_fee` equal the second vault's after `vault_deposit_assets`.
  Assumes `fee_bps == 0`. VERIFIED.
* `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact`: the same for
  `process_deposit_with_fee_exact` and `vault_deposit_assets_exact`. VIOLATED: the exact fee
  deposit is never recorded.
* `rule_zero_fee_rate_accounting_matches_plain_deposit_{with_fee,with_fee_exact}`: the comparison
  between the accounting functions. VERIFIED, VIOLATED (same defect).
* `rule_zero_fee_rate_transfers_no_fee_{with_fee,with_fee_exact}`: assumes `fee_bps == 0`; the fee
  account's token amount is unchanged by the handler. Both VERIFIED. No key assumption: see
  `partial` for the two configurations in which the model proves this for a balance the chain does
  not have.
* `rule_zero_fee_rate_accounting_charges_no_fee_{with_fee,with_fee_exact}`: `assets_to_fee == 0`.
  Both VERIFIED.

### fee_deposit_can_succeed

* `rule_fee_deposit_can_succeed_{with_fee,with_fee_exact}`: reachability probes. Pre-state pinned
  to one instance of what the property names: recorded shares 1_000_000, assets 2_000_000
  (solvent, outstanding shares), `fee_bps` 100, `amount` 10_000 (the property's four conditions are
  also written as assumptions; they are true of the pinned values). The handler is called without
  `.unwrap()`, then `cvlr_satisfy!(result.is_ok() && supply_post > supply_pre)`.
* `rule_fee_deposit_can_succeed_control`: the same pre-state macro, `cvlr_satisfy!(true)` in place
  of the call.
* How to read the statuses: for these three rules VERIFIED means "reached". Both probes and the
  control are reached in the last full run.
* What a reached probe shows: one success each, for the pinned pre-state, of the program's own
  validation and arithmetic (fee 100, net 9_900, 4_950 shares; no zero divisor). The path goes
  through the token CPI stand-ins, which perform none of the Token program's checks, and through
  `spl_token::check_program_account`; no PDA derivation is on it (`DepositWithFeeContext` has no
  `check_vault`). It says nothing about other inputs or about the Token program accepting the
  three CPIs.

### collected_fee_paid_once

Checked at `crate::operations::vault_collect_fee` on an arbitrary `Vault`: the handler
`process_collect_fee` (`processor/collect_fee.rs`) is not declared in `processor/mod.rs` and is
not in the build.

* `rule_collected_fee_paid_in_full_and_cleared`: `effect.assets_to_user == fee_amount_before`,
  `fee_amount` afterwards 0, shares and assets unchanged. No assumption. VERIFIED.
* `rule_collected_fee_repeat_pays_zero`: a second call right after the first returns
  `assets_to_user == 0` and changes neither shares nor assets. No assumption. VERIFIED.
* Outside these rules: the handler's admin check (`vault.admin == authority`), its account
  validation and the transfer of the paid amount.
* An observation that is not one of this unit's properties: no function of the program ever
  increases `fee_amount` (`vault_deposit_assets_with_fee` sends the fee to the fee account and
  does not accrue it), so what `vault_collect_fee` pays is whatever the vault was created with.

## Assumptions, and what is behind each

* **Property hypotheses**, each stated by the property's own text: `fee_bps > 0`, `fee_bps == 0`,
  the empty vault (shares 0, assets 0), "a solvent vault" (`vault_solvent`, next item), the three
  accounts pairwise distinct (conservation).
* **`vault_solvent` on the pre-state** (`crate::certora::specs::invariants::vault_solvent`,
  called, never restated). Behind it: the seven step rules of `invariant_rules.rs` listed at the
  top, all VERIFIED in the re-run cited there (no base case: no instruction creates a vault). It
  is assumed where the property says "solvent vault" (the `mints_proportionally` rules, the
  probes), in the two characterization rules (which accompany rules that assume it), and in the
  rules whose statement fails, so that the counterexample starts from a state the invariant
  admits. One failing rule does not assume it:
  `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact` assumes nothing on the
  vault (kept verbatim from round 1; its counterexample, 8 shares over 12 assets, is solvent). No
  VERIFIED rule that carries a property assumes it unless the property's text states it.
* **The case split on the fee account's key** (`fee_account_case!`). `distinct`: the fee account's
  key differs from the depositor's assets account's key. `aliased`: the two keys are equal, and
  the depositor's account holds at least `amount` (the Token program's own funds check, which it
  also makes on a transfer of an account to itself; the transfer stand-in makes it per leg, and
  the rule writes it out so that the counterexample's pre-state reads as one the chain accepts).
  The two halves together are every call. The split is used only where the assertion reads the fee
  account's gain as a lower bound or the depositor's exact loss.
* **The failing-rule pair** (`counterexample_from_represented_state!`), in the nine handler rules
  whose statement fails and that read token accounts (the tenth failing handler rule,
  `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact`, reads only the vault account and
  assumes only `vault_solvent`): `vault_solvent`, and the fee account's key
  differing from the vault assets account's key. The second keeps the counterexample out of the
  configuration "the fee account is the vault assets account", where the model's two balances are
  not what the chain has (there a "fee received" of 0 in the model would be a gain of the net
  amount on chain). Both only remove counterexamples; the rules stay violated, and every
  counterexample logs `fee_is_vault: 0`.
* **"The same vault"** in the comparison rules: the second, arbitrary `Vault` is assumed to record
  the same shares and assets as the first. These are the only fields `vault_deposit_assets` and
  `vault_deposit_assets_exact` read.
* **Pinned probe values**, above.
* No bare assumption (one with nothing behind it) is made.

## The verified build, where a verdict touches it

* `require*!` guards panic under `certora`: every assertion rule is "success implies". No rule
  asserts `is_err()`.
* `mul_div_floor` is the program's `math_certora` version; on a zero divisor it returns 0 where the
  native one returns `Err(MathOverflow)`. Among the executions this unit's rules cover, that is
  reached only on the exact path: `vault_deposit_assets_with_fee_exact` on a vault with `shares ==
  0 < assets` (`convert_shares_to_assets(0)` divides by `shares`; a solvent, reachable state: the
  empty vault after a donation and `process_update_reward`) or, in rules without `vault_solvent`,
  with `assets == 0 < shares`. On those executions the verified build returns an all-zero effect
  (no shares, no assets, no fee), `process_deposit_with_fee_exact` succeeds having moved nothing,
  and the native program fails. So the VERIFIED rules for the exact path, at the accounting
  function and at the handler, hold on a superset of the native program's successes. No
  counterexample of this unit goes through a zero divisor (each has `shares == assets` or both
  non-zero), and the probes pin 1_000_000 / 2_000_000. `vault_deposit_assets_with_fee` cannot
  succeed there in either build: zero shares make `mint_shares` fail.
* PDA derivation plays no part: `DepositWithFeeContext` has no `check_vault`, and the plain
  deposits appear only as accounting functions. Nothing in this unit rested on the old
  `create_program_address` summary or rests on the new stand-in of `invariants/pda.rs`.
* The transfer stand-in's funds check on equal keys (`invariants/cpi.rs`) is on the path of the
  five `_aliased` rules; their counterexamples have a funded source (`user_funds` is logged in
  each and is at least `amount`).

## Two sentences of the module's header comment that are broader than the rules

The module was not edited after the last full run, so its header comment stands as that job ran
it. Two of its summarizing sentences are true of all but one rule each; the rules' own comments
and the table above are exact:

* "A handler rule whose statement fails carries two more assumptions": true of nine of the ten;
  `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact` reads no token account and assumes
  only `vault_solvent` (as its own comment says).
* "An accounting rule whose statement fails assumes `vault_solvent`": true of four of the five;
  `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact` assumes nothing on the
  vault.

## Summaries

None. No `programs/vault/src/certora/summaries/fee_deposits.txt` was written.

## Functions the prover treated as external

Printed by `wait` for every job of this round:

* `alloc::rc::Rc<T,A>::drop_slow_0`, `alloc::rc::Rc<T,A>::drop_slow_1`
* `core::ptr::drop_in_place<certora_vault::loaders::utils::Signer>`
* `core::ptr::drop_in_place<solana_program::account_info::AccountInfo>`

The same four as in `invariant_rules`: destructors of the `AccountInfo` clones the handler's
context struct holds. No rule reads a reference count and none of them writes account data. The
`RefMut<Vault>` the handler takes is released by analysed code: the rules that read the vault after
the handler (`rule_zero_fee_rate_matches_plain_deposit_*`) reach their assertions and pass the
vacuity check.

## Expected failures

15 rules are VIOLATED in the last full run. All counterexamples below are from that job (job 6)
and were recomputed by hand from the source. None shows an `Imprecision detected` line.

Reachability of the pre-states, for all of them. No instruction creates a vault or changes
`fee_bps`, so the fee rate in each counterexample is one the vault's creator configured
(`fee_in_bps` accepts 0 to 10000). A vault recording shares 0 and assets 0 is the vault as created;
`shares == assets == k` is that vault after `process_deposit(k)`; fewer shares than assets is that
vault after tokens were sent to the vault assets account and the permissionless
`process_update_reward` recorded them. All are solvent. The fee handlers' guards
(`DepositWithFeeContext::load`: the vault's `validate`, the four recorded keys, the signer flag,
the token program id; then `vault_assets_account.key != user_assets_account.key`) depend on neither
the amount nor the vault's shares, assets or fee rate, and in every handler-level counterexample
they were passed by the handler itself. The mint supply and the token balances before a call are
arbitrary in a counterexample: no rule or invariant of this unit ties them to the recorded shares
and assets, and no violation depends on them.

Who acts, in the four defects: the caller is any depositor. The program requires account 6 to be a
signer and checks nothing else about it; it is not an authority the vault records. Accounts 1 to 4
must equal the vault's recorded keys; accounts 5 and 7 are the caller's choice. No external
program has to misbehave: the token model moves exactly the amounts the program asks for.

### 1. The exact fee deposit is never recorded

Rules: `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact` (handler),
`rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact` (accounting).
`vault_deposit_assets_with_fee_exact` computes the effect and returns it without calling
`Vault::mint_shares` or `Vault::add_token`; `process_deposit_with_fee_exact` then transfers the
assets and mints the shares. Counterexamples: handler, vault recording 0 and 0, `fee_bps` 0, amount
1: both transfers and the mint run, the recorded state is still 0 and 0, the plain exact deposit
records 1 and 1; accounting, shares 8, assets 12, amount 9: unchanged against 14 and 21.

The defect is independent of `fee_bps`: the function has no write to the vault at all. The rules
assume `fee_bps == 0` only because the property under which it surfaced does. Its consequence is
stated by this unit by reading only: after such a deposit the shares mint's supply exceeds the
vault's recorded `shares` and the vault assets account holds unrecorded assets (which the
permissionless `process_update_reward` then books as a reward for the existing shares). The rules
that state that consequence are in the `protocol` unit:
`rule_shares_equal_mint_supply_process_deposit_with_fee_exact` and
`rule_assets_track_tokens_process_deposit_with_fee_exact`. Any depositor.

### 2. The fee rounds to zero

Rules: `rule_fee_charged_when_rate_set_with_fee`, `..._with_fee_exact` (handlers, distinct
accounts), `rule_fee_accounting_charged_when_rate_set_with_fee`, `..._with_fee_exact`
(accounting); also what the counterexamples of the two `charged` `_aliased` rules show.
`FeeBps::apply` floors, so the fee is 0 when `amount * fee_bps < 10000` (on the exact path, when
`assets_to_vault * fee_bps < 10000`), and shares are still minted. This is the README's own stated
property failing ("fee_bps > 0 implies fee > 0", for any successful execution). Counterexamples:
handler, vault 6 and 6, `fee_bps` 7, amount 5: supply 4 -> 9, vault assets account 13 -> 18,
depositor 15 -> 10, fee account 3 -> 3, the three accounts distinct; exact handler, vault 10 and
10, `fee_bps` 11, amount 5: supply 4 -> 9, fee account 3 -> 3; accounting, shares 8, assets 12,
`fee_bps` 6, amount 4: 2 shares, fee 0; shares 4, assets 5, `fee_bps` 3, amount 6 (exact): 4
shares, fee 0. Any depositor, by depositing less than `10000 / fee_bps` at a time. Severity
depends on the token's unit value: the amounts that escape the fee are below `10000 / fee_bps`
atoms per call.

### 3. The two fee paths apply the rate to different bases

Rules: `rule_fee_not_below_rate_with_fee_exact` (handler, distinct accounts),
`rule_fee_accounting_not_below_rate_with_fee_exact` (accounting); characterized by
`rule_fee_accounting_exact_path_fee_is_floor_of_rate_on_net` (VERIFIED).
`vault_deposit_assets_with_fee_exact` returns `assets_to_fee = floor(assets_to_vault * fee_bps /
10000)`: the rate on the net amount. The property defines the rate on the depositor's total
payment, which is what `process_deposit_with_fee` charges. For the same assets entering the vault,
the exact path charges `r * net` and the other path `r * net / (1 - r)`. What is established is
that inconsistency, measured against the property's definition. The README does not say which base
the exact path should use; the code comment at that line reads "compute fee based on actual use",
and the component model (`certora/analysis/application.json`) describes the variant as "The
'exact' variant charges the fee on the assets actually taken". A reader can judge intent from
those. Counterexamples: handler, vault 2^64 - 5 and 2^64 - 5, `fee_bps` 6667, amount 5, three
distinct accounts: vault assets account gains 2, fee account gains 1, depositor 7 -> 4; the rate
on the total payment of 3 is 2 (`20000` is not `> 20001`); accounting, empty vault, `fee_bps`
5000, amount 15: `assets_to_vault` 8, `assets_to_fee` 4, where `process_deposit_with_fee` charges
7 on a gross 15 for the same 8 net assets. Any depositor.

### 4. The exact path floors the assets taken

Rules: `rule_fee_deposit_mints_proportionally_with_fee_exact` (handler),
`rule_fee_deposit_accounting_mints_proportionally_with_fee_exact` (accounting); characterized by
`rule_fee_deposit_accounting_exact_path_mint_excess_below_one_atom` (VERIFIED). `assets_to_vault =
convert_shares_to_assets(shares_to_user)` floors, so `minted * assets_before` can exceed
`assets_to_vault * shares_before`: the direction the README's no-dilution relation forbids, and the
property's text has no tolerance. The size is given by the characterization rule: the excess is
below one asset atom's worth (`minted * assets_before <= (assets_to_vault + 1) * shares_before`),
the README's own bound for the exact deposit ("limits rounding to 1 atom"). Counterexamples:
handler, vault 2^63 - 1 and 2^63, `fee_bps` 5000, amount 3: supply gains 1, vault assets account
gains 1 (`2^63` is not `<= 2^63 - 1`), fee account distinct from the vault assets account;
accounting, shares 9, assets 10, `fee_bps` 7, amount 5: 4 shares for 4 assets (`40` is not `<=
36`). Any depositor.

### The aliased half of the case split: a missing guard, no victim

Rules: `rule_fee_deposit_cost_exactly_amount_with_fee_aliased`,
`rule_fee_not_below_rate_with_fee_aliased`, `rule_fee_not_below_rate_with_fee_exact_aliased`,
`rule_fee_charged_when_rate_set_with_fee_aliased`,
`rule_fee_charged_when_rate_set_with_fee_exact_aliased`.

What is true of the program: both fee handlers refuse a depositor's assets account equal to the
vault assets account and have no such guard for the vault's fee account
(`vault_fee_account.key != user_assets_account.key`). When the two are the same account the fee leg
is a transfer of the account to itself. The chain behaves as the model does: the Token program
validates such a transfer (funds, authority) and then moves nothing.

Who can do it: the Token program accepts the two transfers out of the vault's recorded fee account
only from that account's owner or delegate (the token model does not make that check). So the only
party that can is the fee recipient, or its delegate. What it achieves is paying its own fee to
itself: the vault receives the net amount and mints for the net amount exactly as in an ordinary
deposit, and no other party's balance differs. The harm the properties state ("the depositor pays
more than it authorised", "the fee recipient collects less") does not occur: payer and payee are
one token account. It is not a way for a depositor to avoid the fee.

Counterexamples (each with the depositor's account holding at least `amount`, the fee account's
key different from the vault assets account's):

* cost, vault 4 and 4, `fee_bps` 5000, amount 5, balance 12: fee 2, net 3; the account goes
  12 -> 9, not 12 -> 7.
* `not_below`, vault 0 and 0, `fee_bps` 1, amount 20000, balance 20000: computed fee 2; vault
  assets account 0 -> 19998, the fee position 0 -> 0, the depositor's position 20000 -> 2.
* `not_below` exact, vault 2 and 2, `fee_bps` 7143, amount 7, balance 10: `assets_to_vault` 2,
  computed fee 1; the fee position 1 -> 1. Fails for both reasons: nothing is received, and the
  computed fee of 1 is itself below the rate on the total (defect 3).
* `charged`, vault 0 and 0, `fee_bps` 2078, amount 1, balance 1, and `charged` exact, vault 4 and
  4, `fee_bps` 6, amount 15, balance 152: in both the computed fee is 0 (defect 2), so these two
  counterexamples show the rounding defect in the aliased half, not the self-transfer. In this
  half the statement fails for every share-minting call whatever the computed fee, because the fee
  position never gains; the three counterexamples above show that with a positive computed fee.

In these counterexamples the model shows two balances under one key (for example a fee position of
`0xfffffffffffffe55` beside a depositor's position of 1). The chain has one account; its balance is
the depositor's position, which is the one the handler debits.

## Rebuttals to the round-1 judge

None of the blocking items is rebutted. One detail of point 7 (`clog!`) is implemented narrower
than written, with this evidence:

* Point 7 asks that `rule_fee_not_below_rate_*` log `user_pre`. The three `not_below` rules that
  can produce a counterexample do (the failing distinct rule and both aliased rules log the
  depositor's balance before and after, and the key equalities). The VERIFIED
  `rule_fee_not_below_rate_with_fee` does not read the depositor's account. Evidence: in job 1 that
  rule carried the two extra reads and a `fee_is_vault` comparison (rule text in the job's
  sources); its assertion took 2903 s and its vacuity check did not finish before the 60-minute
  limit, so the rule ended without a verdict. Without them the same rule verified in 256 to 804 s
  in jobs 2, 3, 4 and 6 (assertion 30 to 61 s). The reason given for the log, a counterexample in
  an equal-key configuration, does not arise for this rule: it assumes the two keys differ.

## Jobs

| # | kind | link | time | outcome |
|---|---|---|---|---|
| 1 | `--rule`, 31 rules: all 29 handler-level rules of the first round-2 design and the 2 new accounting rules | https://prover.certora.com/output/60724/c2cea03ab54f48fc809db9581faa12e3?anonymousKey=5de93f5070a1301c5eb79efa6b466b08a2a8f7ea | 60 min (limit) | 14 VERIFIED, 10 VIOLATED, 7 TIMEOUT. The timeouts: the two unassumed conservation rules and the two `never_exceeds` rules (which then compared two keys for logging) did not finish their assertions; `conserves_assets_with_fee`, `cost_at_most_amount_with_fee_exact` and `not_below_rate_with_fee` had their assertions VERIFIED and only the vacuity check cut by the limit |
| 2 | `--rule`, 11 rules: the slow rules with `vault_solvent` assumed, without the logging-only reads and comparisons; `never_exceeds` with and without the case split | https://prover.certora.com/output/60724/ae3af8f7ef874e1daec9006f90ed0b0e?anonymousKey=52fb4926684603ff369fbadc1941c795a53900ff | 23 min | 11 VERIFIED |
| 3 | `--rule`, 8 rules: the same rules with no `vault_solvent` (the forms handed over) | https://prover.certora.com/output/60724/850c3eff5b3943c1a96c057f6bda7f4f?anonymousKey=684526ac54bcd12b6913060121bdca8312a10a33 | 16 min | 8 VERIFIED |
| 4 | full run, 47 rules | https://prover.certora.com/output/60724/8c9570ec67a343988c10fd30bf6694b2?anonymousKey=0162d0ad14acdbaa5aaa3439e0c9090a9af5bb00 | 20 min | 32 VERIFIED, 15 VIOLATED. Reading the counterexamples showed that the failing handler rules did not log whether the fee account is the vault assets account; the failing-rule pair and the depositor's balance were added to the nine failing handler rules that read token accounts after this job |
| 5 | `--rule`, the 9 changed failing handler rules | https://prover.certora.com/output/60724/3564ef0ea3d14430ba21a6092d313f1d?anonymousKey=a83ce5d37cb492e804bb571e2366f9158fe91c7b | 8 min | 9 VIOLATED |
| 6 | full run, 47 rules, the module as handed over (sha256 `46b10168…`) | https://prover.certora.com/output/60724/9e22bf1f0a6140ac954a18e4c094b141?anonymousKey=06f0823dd73adf1c287357aa4b04610b79ccca97 | 42 min | 32 VERIFIED, 15 VIOLATED: every rule has a verdict |

Used this round: 6 jobs of 8, 172 prover minutes of 480 (as `prover-cli --budget` counts them; the
unit's total over both rounds is 12 jobs, 289 minutes). Two full runs, the last job is one of
them. No `--unsat-core` job: no rule was SANITY_FAILED in any job.

What the timeouts of job 1 were, and what was done about each (one lever after the first timeout,
none timed out twice):

* The two unassumed conservation rules: removed (the judge's "keep only if it also finishes").
* The two `never_exceeds` rules: the two key comparisons made only for logging were removed.
  VERIFIED in job 2 (there with `vault_solvent` assumed) and, with no assumption, in jobs 3, 4
  and 6.
* The three rules whose vacuity check was cut: unchanged in statement (`not_below` lost its
  logging-only reads, see "Rebuttals"); VERIFIED in job 2 (there with `vault_solvent` assumed)
  and, as handed over, in jobs 3, 4 and 6.

Jobs 2 and 3 measured whether `vault_solvent` was needed to make the slow rules finish. It was not:
the rules verified without it in job 3, so the handed-over forms assume nothing on the vault.

Solver time on these handlers is not stable from run to run: job 4 and job 6 ran the same 38
unchanged rules (and 9 failing rules with one more assumption and more logging) in 20 and 42
minutes. In job 6 the four slowest rules (the two conservation rules,
`cost_at_most_amount_with_fee_exact`, `never_exceeds_rate_with_fee_exact`) finished between 39
and 41.5 minutes.

## Requests for the barrier

None that blocks this unit. Two notes:

1. A full run of this module took 20 minutes once and 42 minutes once. It fits the 60-minute
   limit with 18 minutes to spare in the slower run. If a later re-run is cut at 60 minutes, the
   remedy is the one the round-1 judge named: split the unit's handler rules over two rule
   modules (for example by handler; the `process_deposit_with_fee_exact` rules are the slow ones).
2. For whoever maintains shared invariants: a predicate relating the vault's recorded `shares` to
   the shares mint's supply, or its recorded `assets` to the vault assets account's balance, would
   not be preserved by `process_deposit_with_fee_exact` (defect 1 above).


## Orchestrator note (barrier after round 2)

After this module's round-2 full run (https://prover.certora.com/output/60724/9e22bf1f0a6140ac954a18e4c094b141?anonymousKey=06f0823dd73adf1c287357aa4b04610b79ccca97) and its judge's ACCEPT, the barrier changed one shared
file: `invariants/pda.rs` now returns only `Ok(arbitrary address)` (see its header and the last
entry of `certora/analysis/source_edits.json`). The module itself is unchanged. It was re-run in
full against the new shared code:

https://prover.certora.com/output/60724/7d61be6ca14a49aeac18a448bf93d0a0?anonymousKey=e4d58ab655e4b84aaa54228e844280cc3a2e1966

FINISHED; every rule has the same verdict as in the round-2 full run (compared rule by rule:
47 rules, no difference). `status.json` records this job as `last_full_job`. Where the
text above says a witness or a check "crosses the PDA stand-in", read the stand-in as it is now:
it returns an arbitrary address and never fails.
