# fee_deposits: commentary (round 1)

Module: `programs/vault/src/certora/specs/fee_deposits.rs` (sha256 `7264cd54150e6f47…`, unchanged
since the last full job was submitted).
Built with `--features certora,certora_unit_fee_deposits`, cvlr 0.6.4 / cvlr-solana 0.4.7.
Settings: `loop_iter` 2, `optimistic_loop` off (the unit's default conf, unchanged). No summary file
was written. No program source, shared file or other component's file was touched.

## Result in one paragraph

33 rules. In the last full job: 14 VERIFIED, 11 VIOLATED, 8 TIMEOUT. The 11 violations are five
defects of the program, each read from its counterexample and marked expected-to-fail
`genuine issue`. The 8 timeouts are not verdicts: the last full job ran 14 handler-level rules
under one 25-minute job limit, which is about twice what one job finishes. Six of the eight had a
verdict in an earlier `--rule` job with the same rule text (4 VERIFIED, 1 VIOLATED, and the two
probes reached); the two conservation rules never produced a verdict in any job. I had used both
of my full runs by then, so the module is handed over exactly as the last full job ran it; see
"Requests for the barrier", item 1.

## Verdicts (last full job, job 6)

| rule | drives | last full job | earlier `--rule` job |
|---|---|---|---|
| `rule_fee_deposit_cost_exactly_amount_with_fee` | `crate::processor::process_deposit_with_fee` | VIOLATED | VIOLATED (1, 2) |
| `rule_fee_deposit_cost_at_most_amount_with_fee` | `crate::processor::process_deposit_with_fee` | TIMEOUT | VERIFIED (4), TIMEOUT (1) |
| `rule_fee_deposit_accounting_cost_exactly_amount_with_fee` | `crate::operations::vault_deposit_assets_with_fee` | VERIFIED | VERIFIED (3) |
| `rule_fee_deposit_accounting_cost_at_most_amount_with_fee_exact` | `crate::operations::vault_deposit_assets_with_fee_exact` | VERIFIED | VERIFIED (3) |
| `rule_fee_deposit_conserves_assets_with_fee` | `crate::processor::process_deposit_with_fee` | TIMEOUT | TIMEOUT (1, 4) |
| `rule_fee_deposit_conserves_assets_with_fee_exact` | `crate::processor::process_deposit_with_fee_exact` | TIMEOUT | TIMEOUT (1, 4) |
| `rule_fee_accounting_never_exceeds_rate_with_fee` | `crate::operations::vault_deposit_assets_with_fee` | VERIFIED | VERIFIED (3) |
| `rule_fee_accounting_never_exceeds_rate_with_fee_exact` | `crate::operations::vault_deposit_assets_with_fee_exact` | VERIFIED | VERIFIED (3) |
| `rule_fee_not_below_rate_with_fee` | `crate::processor::process_deposit_with_fee` | VIOLATED | VIOLATED (2) |
| `rule_fee_not_below_rate_with_fee_exact` | `crate::processor::process_deposit_with_fee_exact` | VIOLATED | VIOLATED (5) |
| `rule_fee_accounting_not_below_rate_with_fee` | `crate::operations::vault_deposit_assets_with_fee` | VERIFIED | VERIFIED (3) |
| `rule_fee_accounting_not_below_rate_with_fee_exact` | `crate::operations::vault_deposit_assets_with_fee_exact` | VIOLATED | VIOLATED (3, 4) |
| `rule_fee_charged_when_rate_set_with_fee` | `crate::processor::process_deposit_with_fee` | VIOLATED | VIOLATED (5) |
| `rule_fee_charged_when_rate_set_with_fee_exact` | `crate::processor::process_deposit_with_fee_exact` | VIOLATED | VIOLATED (5) |
| `rule_fee_accounting_charged_when_rate_set_with_fee` | `crate::operations::vault_deposit_assets_with_fee` | VIOLATED | VIOLATED (3, 4) |
| `rule_fee_accounting_charged_when_rate_set_with_fee_exact` | `crate::operations::vault_deposit_assets_with_fee_exact` | VIOLATED | VIOLATED (3, 4) |
| `rule_fee_deposit_mints_proportionally_with_fee_exact` | `crate::processor::process_deposit_with_fee_exact` | TIMEOUT | VIOLATED (5) |
| `rule_fee_deposit_accounting_mints_proportionally_with_fee` | `crate::operations::vault_deposit_assets_with_fee` | VERIFIED | VERIFIED (3) |
| `rule_fee_deposit_accounting_mints_proportionally_with_fee_exact` | `crate::operations::vault_deposit_assets_with_fee_exact` | VIOLATED | VIOLATED (3) |
| `rule_fee_deposit_accounting_mints_one_to_one_on_empty_vault_with_fee` | `crate::operations::vault_deposit_assets_with_fee` | VERIFIED | VERIFIED (3) |
| `rule_fee_deposit_accounting_mints_one_to_one_on_empty_vault_with_fee_exact` | `crate::operations::vault_deposit_assets_with_fee_exact` | VERIFIED | VERIFIED (3) |
| `rule_zero_fee_rate_transfers_no_fee_with_fee` | `crate::processor::process_deposit_with_fee` | TIMEOUT | VERIFIED (5) |
| `rule_zero_fee_rate_transfers_no_fee_with_fee_exact` | `crate::processor::process_deposit_with_fee_exact` | TIMEOUT | VERIFIED (5) |
| `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact` | `crate::processor::process_deposit_with_fee_exact` against `crate::operations::vault_deposit_assets_exact` | VIOLATED | VIOLATED (5) |
| `rule_zero_fee_rate_accounting_charges_no_fee_with_fee` | `crate::operations::vault_deposit_assets_with_fee` | VERIFIED | VERIFIED (3) |
| `rule_zero_fee_rate_accounting_charges_no_fee_with_fee_exact` | `crate::operations::vault_deposit_assets_with_fee_exact` | VERIFIED | VERIFIED (3) |
| `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee` | `crate::operations::vault_deposit_assets_with_fee` against `crate::operations::vault_deposit_assets` | VERIFIED | VERIFIED (3) |
| `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact` | `crate::operations::vault_deposit_assets_with_fee_exact` against `crate::operations::vault_deposit_assets_exact` | VIOLATED | VIOLATED (3) |
| `rule_fee_deposit_can_succeed_with_fee` (probe) | `crate::processor::process_deposit_with_fee` | TIMEOUT | VERIFIED = reached (2) |
| `rule_fee_deposit_can_succeed_with_fee_exact` (probe) | `crate::processor::process_deposit_with_fee_exact` | TIMEOUT | VERIFIED = reached (2) |
| `rule_fee_deposit_can_succeed_control` (control) | no program function: the probes' pre-state only | VERIFIED | VERIFIED (1, 2) |
| `rule_collected_fee_paid_in_full_and_cleared` | `crate::operations::vault_collect_fee` | VERIFIED | VERIFIED (1) |
| `rule_collected_fee_repeat_pays_zero` | `crate::operations::vault_collect_fee` (twice) | VERIFIED | VERIFIED (1) |

The rule text of every rule with an earlier verdict is the same in that job and in the last full
job, with two exceptions that change no statement: `rule_fee_deposit_cost_at_most_amount_with_fee`
was generated by a one-handler macro in job 4 and is written out as a function in job 6 (same
statements in the same order), and the three accounting rules of jobs 3 and 4 marked "(3, 4)"
gained the `vault_solvent` assumption between job 3 and job 4.

## Why two layers

A job of this unit stops after 25 minutes (`global_timeout: 1500` in the conf `prove` writes; not
mine to set). Measured on this module:

* a rule on an accounting function, with no accounts, takes 3 to 14 seconds, including the ones
  that need nonlinear reasoning (job 3: 16 such rules, 13 seconds for the whole job);
* a rule that runs a handler on the 16 nondeterministic accounts takes about 9 to 12 minutes when
  at most 7 of them are in the job, whatever it asserts: a probe whose arithmetic is all constants
  took 510 s, a violated rule 583 to 732 s, a verified one-balance rule 626 to 1162 s (jobs 2, 4,
  5);
* with 14 handler rules in one job the same rules took 1220 to 1426 s and eight did not finish
  (job 6); with 26 (job 1) one finished.

So the module proves the arithmetic of each property on the program's accounting function, and
uses the handler-level rules for what only the handler can show. Both layers call the program's
own code; nothing of the program is reimplemented in the module.

**What the accounting layer costs.** An accounting rule drives
`crate::operations::vault_deposit_assets_with_fee` or
`crate::operations::vault_deposit_assets_with_fee_exact` on an arbitrary `Vault`
(`impl Nondet for Vault` in `invariants/support.rs`, every field unconstrained) and asserts over
the `VaultEffect` it returns. Outside such a rule: the handler's account validation
(`DepositWithFeeContext::load`), its `SelfTransfer` guard, and the three CPIs. That the handler
passes `effect.assets_to_vault` to the transfer into the vault assets account, `effect.assets_to_fee`
to the transfer into the fee account and `effect.shares_to_user` to the mint is read from
`processor/deposit_with_fee.rs` and `processor/deposit_with_fee_exact.rs`; no rule proves it. Two
formulations of that link timed out and are not in the module:

* job 2, `rule_fee_deposit_handler_moves_what_accounting_computes_{with_fee,with_fee_exact}`: the
  handler on the accounts and the accounting function on a second `Vault` with the same shares,
  assets and fee rate, asserting that the four balances and the recorded state move by the returned
  effect. TIMEOUT, 0 % proved, path count about 2^13.
* job 4, `rule_fee_deposit_moves_what_vault_records_with_fee`: no second call; the vault assets
  account gains what the vault newly records as assets, the supply grows by what it newly records
  as shares, vault gain plus fee gain is `amount`. TIMEOUT, 10 % proved, path count about 2^12.

After two timed-out formulations I stopped restating it (see Requests, item 2).

## The rules, per property

Common to every handler rule: `Box::new(cvlr_deserialize_nondet_accounts())`, the handler called
with `.unwrap()` (the probes excepted), `core::mem::forget(account_array)` last. Account positions
(`DepositWithFeeContext::load`): 0 vault, 1 vault assets account, 2 vault fee account, 3 assets
mint, 4 shares mint, 5 depositor's assets account, 6 authority (signer), 7 depositor's shares
account, 8 token program. Token amounts are read with
`cvlr_solana::token::spl_token_account_get_amount`, the supply with `spl_mint_get_supply`, the
vault's recorded fields with the shared `vault_of`. Differences are stated as sums over `NativeInt`
or, where the property's wording presupposes a direction ("received", "minted", "entered"), after
an assertion of that direction, so that a balance moving the wrong way is a violation and not a
pruned path.

Assumptions no handler rule writes but all have, by pruning: the accounts the rule reads have at
least 165 bytes of data (82 for the mint), since the accessor panics otherwise. The handler's
stand-ins read the same accounts on every successful path, with one exception: when account 2 has
the same key as account 5 the transfer model skips the fee transfer, so there the rule's own read
of account 2 is what requires its 165 bytes. The accessors also assume the amount read fits `u64`.
No `data_len`, key, owner, signer or lamports assumption is written anywhere.

### fee_deposit_total_cost_bounded

* `rule_fee_deposit_cost_exactly_amount_with_fee`: `user_pre == user_post + amount` after
  `process_deposit_with_fee`. No assumption. VIOLATED: expected failure 1 below.
* `rule_fee_deposit_cost_at_most_amount_with_fee`: `user_pre <= user_post + amount` after
  `process_deposit_with_fee`. No assumption. TIMEOUT in job 6; VERIFIED in job 4.
* `rule_fee_deposit_accounting_cost_exactly_amount_with_fee`: `assets_to_vault + assets_to_fee ==
  amount` for `vault_deposit_assets_with_fee`. No assumption (any vault, solvent or not).
* `rule_fee_deposit_accounting_cost_at_most_amount_with_fee_exact`: `assets_to_vault +
  assets_to_fee <= amount` for `vault_deposit_assets_with_fee_exact`. No assumption.
* Not in the module: the handler-level "at most" rule for `process_deposit_with_fee_exact`
  (`rule_fee_deposit_cost_at_most_amount_with_fee_exact`), TIMEOUT in jobs 1 and 4 (10 % proved),
  closed after the second timeout.

### fee_deposit_conserves_assets

* `rule_fee_deposit_conserves_assets_{with_fee,with_fee_exact}`: `user_post <= user_pre`,
  `vault_post >= vault_pre`, `fee_post >= fee_pre`, and `user_pre + vault_pre + fee_pre ==
  user_post + vault_post + fee_post`. The property states this for the three accounts pairwise
  distinct. Job 1 ran the rule with those three key inequalities assumed (TIMEOUT, path count 2^10);
  after that timeout I removed the assumptions and the vault read (a lighter rule, and a stronger
  one: it is stated for every key configuration of the model) and it timed out again in job 4
  (10 % proved, path count 400) and in job 6. Closed: expected-to-fail `prover limitation`. Nothing
  about this property is established. It has no accounting-layer counterpart: it is about which
  accounts the handler's two transfers debit and credit.

### fee_never_exceeds_configured_rate

* `rule_fee_accounting_never_exceeds_rate_{with_fee,with_fee_exact}`: `assets_to_fee * 10000 <=
  (assets_to_vault + assets_to_fee) * fee_bps` for the returned effect. No assumption. Both
  VERIFIED. No handler-level rule (see "What the accounting layer costs").

### fee_not_below_configured_rate

* `rule_fee_not_below_rate_with_fee`: after `process_deposit_with_fee`, with `fee` the fee
  account's gain and `assets_to_vault` the vault assets account's gain (both asserted
  non-negative first): `(fee + 1) * 10000 > (assets_to_vault + fee) * fee_bps`. No assumption.
  VIOLATED: expected failure 1.
* `rule_fee_not_below_rate_with_fee_exact`: the same after `process_deposit_with_fee_exact`.
  Assumes `vault_solvent` on the pre-state. VIOLATED: expected failure 2.
* `rule_fee_accounting_not_below_rate_with_fee`: the inequality on the effect of
  `vault_deposit_assets_with_fee`. No assumption. VERIFIED.
* `rule_fee_accounting_not_below_rate_with_fee_exact`: the same for
  `vault_deposit_assets_with_fee_exact`. Assumes `vault_solvent`. VIOLATED: expected failure 2.

### fee_charged_whenever_rate_is_set

* `rule_fee_charged_when_rate_set_{with_fee,with_fee_exact}`: assumes `fee_bps > 0` (the
  property's hypothesis) and `vault_solvent`; after the handler, if the shares mint's supply went
  up, the fee account's amount went up. Both VIOLATED: expected failure 3.
* `rule_fee_accounting_charged_when_rate_set_{with_fee,with_fee_exact}`: assumes `fee_bps > 0` and
  `vault_solvent`; if `shares_to_user > 0` then `assets_to_fee > 0`. Both VIOLATED: expected
  failure 3.

### fee_deposit_mints_for_net_assets_only

* `rule_fee_deposit_accounting_mints_proportionally_{with_fee,with_fee_exact}`: assumes
  `vault_solvent` (the property says "into a solvent vault"); `shares_to_user * assets_before <=
  assets_to_vault * shares_before`. VERIFIED for `vault_deposit_assets_with_fee`; VIOLATED for
  `vault_deposit_assets_with_fee_exact`: expected failure 4.
* `rule_fee_deposit_accounting_mints_one_to_one_on_empty_vault_{with_fee,with_fee_exact}`: assumes
  recorded shares 0 and assets 0 (the property's own case); `shares_to_user == assets_to_vault`.
  Both VERIFIED.
* `rule_fee_deposit_mints_proportionally_with_fee_exact`: the proportional bound at the handler
  `process_deposit_with_fee_exact`, with `minted` the supply's gain and `assets_to_vault` the vault
  assets account's gain (both asserted non-negative first). Assumes `vault_solvent`. TIMEOUT in
  job 6; VIOLATED in job 5 (same defect as expected failure 4).
* No handler-level rule for `process_deposit_with_fee` (the statement holds at its accounting
  function; a handler-level rule of this shape with two balances and a nonlinear assertion was at
  29 % when job 1 stopped and was not retried).

### zero_fee_rate_matches_plain_deposit

Which way, and what it costs: the comparison is made between the accounting functions (two
arbitrary vaults assumed to record the same shares and assets; `fee_bps == 0` assumed on the fee
side), and for `process_deposit_with_fee_exact` also between the handler and the plain accounting
function. `process_deposit` and `process_deposit_exact` are not run: each one's only write to the
vault is its accounting call (`vault_deposit_assets`, `vault_deposit_assets_exact`), which is what
the rules run. Their account validation, PDA checks and CPIs are outside, as is the question
whether one side succeeds whenever the other does: both calls are `.unwrap()`ed, and the program's
`require*!` guards panic in the verified build, so a failing call is pruned, not observed.

* `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee`: after `vault_deposit_assets` on
  one vault and `vault_deposit_assets_with_fee` on the other, recorded shares and assets are equal.
  VERIFIED.
* `rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact`: the same for
  `vault_deposit_assets_exact` and `vault_deposit_assets_with_fee_exact`. VIOLATED: expected
  failure 5.
* `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact`: the handler
  `process_deposit_with_fee_exact` on the accounts, `vault_deposit_assets_exact` on a second vault
  with the same shares and assets; the vault account's recorded shares and assets afterwards equal
  the second vault's. Assumes `fee_bps == 0` and `vault_solvent`. VIOLATED: expected failure 5.
* `rule_zero_fee_rate_accounting_charges_no_fee_{with_fee,with_fee_exact}`: assumes `fee_bps ==
  0`; `assets_to_fee == 0`. Both VERIFIED.
* `rule_zero_fee_rate_transfers_no_fee_{with_fee,with_fee_exact}`: assumes `fee_bps == 0`; the fee
  account's token amount is unchanged by the handler. TIMEOUT in job 6; both VERIFIED in job 5.

### fee_deposit_can_succeed

* `rule_fee_deposit_can_succeed_{with_fee,with_fee_exact}`: reachability probes. Pre-state pinned
  to one instance of what the property names: recorded shares 1_000_000, assets 2_000_000 (solvent,
  outstanding shares), `fee_bps` 100, `amount` 10_000 (the property's four conditions are also
  written as assumptions; they are true of the pinned values). The handler is called without
  `.unwrap()`, then `cvlr_satisfy!(result.is_ok() && supply_post > supply_pre)`. Pinning narrows a
  `satisfy` in the safe direction (fewer candidate witnesses) and makes the witness one a reader can
  recompute: fee 100, net 9_900, 4_950 shares.
* `rule_fee_deposit_can_succeed_control`: the same pre-state macro, `cvlr_satisfy!(true)` in place
  of the call. Reached in every job (VERIFIED).
* How to read the statuses: for these three rules VERIFIED means "reached". Both probes were
  reached in job 2. In the last full job they are TIMEOUT, which is no answer, not "unreachable".
* What a reached probe rests on: the path goes through the token CPI stand-ins
  (`invariants/cpi.rs`), which perform none of the Token program's checks, and through
  `spl_token::check_program_account`. No PDA summary is on this path (`DepositWithFeeContext` has
  no `check_vault`). So the witness shows that the program's own validation and arithmetic admit a
  success on a zero-divisor-free path; that the Token program would accept the three CPIs is
  outside it.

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

* **`vault_solvent` on the pre-state** (`crate::certora::specs::invariants::vault_solvent`, called,
  not restated). Behind it: the seven step rules of `invariant_rules.rs`,
  `rule_vault_solvent_process_deposit`, `_process_deposit_exact`, `_process_deposit_with_fee`,
  `_process_deposit_with_fee_exact`, `_process_redeem_shares`, `_process_update_reward`,
  `_process_slash` (no base case: no instruction creates a vault). It is assumed in two kinds of
  rule: where the property says "solvent vault" (`mints_proportionally` rules, the probes), and in
  rules whose statement fails, so that the counterexample starts from a state the invariant admits
  (`rule_fee_not_below_rate_with_fee_exact`, `rule_fee_accounting_not_below_rate_with_fee_exact`,
  the four `charged_when_rate_set` rules, `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact`).
  Job 3 ran the three accounting rules among these without it: two of the three counterexamples
  then started from an insolvent vault (8 shares over 4 assets; 15 over 10), which is why it was
  added. No rule that is VERIFIED in any job needs it except the `mints_proportionally` one, where
  the property states it.
* **Property hypotheses**: `fee_bps > 0`, `fee_bps == 0`, the empty vault (shares 0, assets 0), as
  each property's text states them.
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
  reached only by `vault_deposit_assets_with_fee_exact` on a vault with `shares == 0 < assets`
  (`convert_shares_to_assets(0)` divides by `shares`) or, in the rules without `vault_solvent`,
  with `assets == 0 < shares`. On those executions the verified build returns an all-zero effect
  (no shares, no assets, no fee) and the native program fails. So the VERIFIED accounting rules for
  `vault_deposit_assets_with_fee_exact` hold on a superset of the native program's successes, and
  no counterexample of this unit goes through a zero divisor (each has `shares == assets` or both
  non-zero). `vault_deposit_assets_with_fee` cannot succeed there in either build: zero shares make
  `mint_shares` fail.
* Accounts: 16 accounts in disjoint memory whose keys may coincide. "The same account in two
  positions" exists only as equal keys with two separate balances. That matters in two places.
  (a) Fee account = depositor's assets account: the transfer model treats it as the self-transfer
  it is (nothing moves), which is also what the Token program does (spl-token 3.5.0 / 4.0.3
  `process_transfer` returns before moving anything when source and destination are the same
  account), except that the Token program checks the source balance against the amount first and
  the model does not. (b) Fee account = vault assets account: the model keeps two balances where
  the chain has one; no verdict of this unit is about that configuration, and `partial` says so
  for `fee_never_exceeds_configured_rate`.
* PDA derivation plays no part: `DepositWithFeeContext` has no `check_vault`.

## Summaries

None. No `programs/vault/src/certora/summaries/fee_deposits.txt` was written.

## Functions the prover treated as external

Printed by `wait` for every job that ran a handler rule:

* `alloc::rc::Rc<T,A>::drop_slow_0`, `alloc::rc::Rc<T,A>::drop_slow_1`
* `core::ptr::drop_in_place<certora_vault::loaders::utils::Signer>`
* `core::ptr::drop_in_place<solana_program::account_info::AccountInfo>`

The same four as in `invariant_rules`: destructors of the `AccountInfo` clones the handler's
context struct holds. No rule reads a reference count and none of them writes account data. The
`RefMut<Vault>` the handler takes is released by analysed code: the rules that read the vault
after the handler (`rule_zero_fee_rate_matches_plain_deposit_with_fee_exact`) reach their
assertions.

## Expected failures: the five defects

Reachability of the pre-states. No instruction creates a vault or changes `fee_bps`, so the fee
rate in each counterexample is one the vault's creator configured (`fee_in_bps` accepts 0 to
10000). A vault with `shares == assets == k` is an empty vault after `process_deposit(k)`; a vault
with fewer shares than assets (8 and 12, 9 and 10, 4 and 5) is that vault after tokens were sent to
the vault assets account and the permissionless `process_update_reward` recorded them; the empty
vault is the vault as created. All are solvent. The handlers' guards
(`DepositWithFeeContext::load`: the vault's `validate`, the four recorded keys, the signer flag,
the token program id; then `vault_assets_account.key != user_assets_account.key`) depend on
neither the amount nor the vault's shares, assets or fee rate, and in the handler-level
counterexamples they were passed by the handler itself.

Who acts, in all five: the caller is the depositor. The program requires account 6 to be a signer
and checks nothing else about it; it is not an authority the vault records. Accounts 1 to 4 must
equal the vault's recorded keys; accounts 5 and 7 are the caller's choice and are not checked by
the program. No external program has to misbehave: each counterexample uses the token model as the
Token program behaves (moving the amounts asked for).

1. **The fee leg can be a self-transfer** (`rule_fee_deposit_cost_exactly_amount_with_fee`,
   `rule_fee_not_below_rate_with_fee`). `process_deposit_with_fee` (and `_exact`) refuses a
   depositor's assets account equal to the vault assets account but not one equal to the vault's
   fee account. Counterexamples (job 6): shares 4, assets 4, `fee_bps` 7708, amount 12, accounts 2
   and 5 with equal keys, depositor's amount 5 -> 2 (the fee of 9 did not leave it); shares 3,
   assets 3, `fee_bps` 1875, amount 12, equal keys, vault assets account 14 -> 24, fee account
   6 -> 6. In the first, the modelled balance of 5 is less than the Token program's balance check
   on the fee leg would require; with a balance of at least 12 the same call succeeds on chain and
   the account falls by 3. Additional condition on who acts: the Token program lets only the owner
   or delegate of an account transfer out of it, so the caller must hold that authority over the
   vault's recorded fee account. The party that goes unpaid is the caller itself; no other
   account's balance differs from an ordinary deposit of the net amount. That the statement holds
   at `process_deposit_with_fee` for every other key configuration is shown only at the accounting
   function (`rule_fee_accounting_not_below_rate_with_fee`, VERIFIED), not by a handler rule.
2. **The exact path charges the rate on the net amount**
   (`rule_fee_accounting_not_below_rate_with_fee_exact`, `rule_fee_not_below_rate_with_fee_exact`).
   `vault_deposit_assets_with_fee_exact` returns `assets_to_fee = floor(assets_to_vault * fee_bps
   / 10000)`. Counterexample (job 6, accounting): empty vault, `fee_bps` 5000, amount 15:
   `assets_to_vault` 8, `assets_to_fee` 4; the rate on the total payment of 12 would be 6, and
   `process_deposit_with_fee` charges 7 on a gross 15 for the same 8 net assets. At the handler
   (job 6): shares 4, assets 4, `fee_bps` 4921, amount 12: vault assets account 14 -> 21, fee
   account 5 -> 5; here accounts 2 and 5 also have equal keys, and the accounting values of the
   same call (7 and 3) already fail the inequality (40000 is not > 49210). Any depositor.
3. **The fee rounds to zero** (the four `charged_when_rate_set` rules). `FeeBps::apply` floors, so
   the fee is 0 when `amount * fee_bps < 10000`, and shares are still minted. Counterexamples
   (job 6): accounting, shares 8, assets 12, `fee_bps` 6, amount 4: 2 shares, fee 0; shares 4,
   assets 5, `fee_bps` 3, amount 6 (exact): 4 shares, fee 0; handlers, shares 3, assets 3,
   `fee_bps` 4, amount 12: supply 14 -> 26, fee account 5 -> 5 (accounts 2 and 5 have equal keys
   in these two, and the computed fee is 0 regardless). The README states `fee_bps > 0` implies
   `fee > 0`. Any depositor, by depositing less than `10000 / fee_bps`.
4. **The exact path rounds the assets taken down**
   (`rule_fee_deposit_accounting_mints_proportionally_with_fee_exact`; at the handler in job 5,
   `rule_fee_deposit_mints_proportionally_with_fee_exact`). `assets_to_vault =
   convert_shares_to_assets(shares_to_user)` floors. Counterexample (job 6): shares 9, assets 10,
   `fee_bps` 7, amount 5: 4 shares for 4 assets, while 4 shares are worth 4.44 assets
   (`40 > 36`). The gap is below one asset atom per call. Any depositor.
5. **The exact fee deposit is never recorded**
   (`rule_zero_fee_rate_accounting_matches_plain_deposit_with_fee_exact`,
   `rule_zero_fee_rate_matches_plain_deposit_with_fee_exact`). `vault_deposit_assets_with_fee_exact`
   computes the effect and returns it without calling `Vault::mint_shares` or `Vault::add_token`;
   `process_deposit_with_fee_exact` then transfers the assets and mints the shares.
   Counterexamples (job 6): handler, shares 2, assets 2, `fee_bps` 0, amount 12: recorded state
   still 2 and 2, the plain exact deposit records 14 and 14; accounting, shares 8, assets 12,
   amount 9: unchanged against 14 and 21. The defect does not depend on `fee_bps == 0` (the
   function has no write at all); the rule assumes it because the property does. Consequence, by
   reading, not by a rule: after such a deposit the shares mint's supply exceeds the vault's
   recorded `shares` and the vault assets account holds unrecorded assets, so the README's
   consistency relation `shares = mint_supply` no longer holds. Any depositor.

The eight `prover limitation` entries are the eight TIMEOUT rules of job 6, described in the
status file; none of them is a finding.

## Jobs

| # | kind | link | outcome |
|---|---|---|---|
| 1 | full run, 29 rules (first design: one handler-level rule per property and handler) | https://prover.certora.com/output/60724/31347dc217474238b720cf86b71ee8bd?anonymousKey=e2e949799fb0fa31753f0d8de3033a33afd1170e | reached the 25-minute limit: 3 VERIFIED (the two `collected_fee` rules, the control), 1 VIOLATED (`cost_exactly_amount_with_fee`), 16 TIMEOUT, 9 rules not reported |
| 2 | `--rule`, 7 handler-level rules | https://prover.certora.com/output/60724/18b31af1fa0b4e4f8d6b0dad3141204f?anonymousKey=66423d409333c3af7250cba8a32e233633939768 | both probes and the control reached (VERIFIED), `cost_exactly_amount_with_fee` and `not_below_rate_with_fee` VIOLATED, the two link rules TIMEOUT (removed) |
| 3 | `--rule`, 16 accounting rules | https://prover.certora.com/output/60724/d6685d53eaba453e8950de5d631ad1d0?anonymousKey=219eba1a4cb02f2b33aef101fd5d444373f1d5bc | 11 VERIFIED, 5 VIOLATED, 13 seconds |
| 4 | `--rule`, 5 handler-level and 4 accounting rules | https://prover.certora.com/output/60724/af893134307844638ffaa050a76f4078?anonymousKey=efc5b675b7c9a6e2352b80963321e079d8690e7a | `cost_at_most_amount_with_fee` VERIFIED (1162 s); the 3 accounting rules with `vault_solvent` added VIOLATED; `records_its_effect` VERIFIED (a helper of the second link rule, removed with it); both conservation rules, `cost_at_most_amount_with_fee_exact` and the second link rule TIMEOUT |
| 5 | `--rule`, 7 handler-level rules | https://prover.certora.com/output/60724/a4fff8bed0b1426287f9bb06ef3917f9?anonymousKey=55ac1bdbfb131a0d4a0678ea9093feb9e871b9df | all 7 finished in 680 s: 5 VIOLATED (`charged_when_rate_set` x2, `not_below_rate_with_fee_exact`, `mints_proportionally_with_fee_exact`, `matches_plain_deposit_with_fee_exact`), 2 VERIFIED (`transfers_no_fee` x2) |
| 6 | full run, 33 rules, the module as handed over | https://prover.certora.com/output/60724/c7152c05b506455fb27d4d136e1e33a4?anonymousKey=a9930b575c52e22773f3bea6746d1c03d4062ecb | reached the 25-minute limit: 14 VERIFIED, 11 VIOLATED, 8 TIMEOUT |

Used: 6 jobs of 8, 117 prover minutes of 300 (as `prover-cli --budget` counts them), both full
runs. No `--unsat-core` job: no rule was SANITY_FAILED in any job. The last job is a full run.

Timed-out rules and the two-timeouts rule: the conservation rules (jobs 1, 4, then 6 as part of the
last full run) and `cost_at_most_amount_with_fee_exact` (jobs 1 and 4, removed) are closed. Each of
the other six TIMEOUT rules of job 6 has a verdict from a job in which it was not starved; I did
not resubmit them, because a job after job 6 could not have been a full run of the module.

## Requests for the barrier

1. **A full run of this module that fits.** One job finishes about 7 handler-level rules; the
   module has 14 (plus 19 that take seconds). Any one of these gives the six starved rules their
   verdicts in a full run: a longer `global_timeout` for this unit (about 50 minutes would have
   sufficed by the measurements above); or a third full run after removing the two conservation
   rules, which never finish and occupy two of the slots (12 handler-level rules would still be
   more than one job finished here, so a longer limit is the surer fix); or splitting the unit's
   handler-level rules over two rule modules. The rules and what they returned when not starved:
   `rule_fee_deposit_can_succeed_with_fee` and `_with_fee_exact` reached (job 2),
   `rule_fee_deposit_cost_at_most_amount_with_fee` VERIFIED (job 4),
   `rule_zero_fee_rate_transfers_no_fee_with_fee` and `_with_fee_exact` VERIFIED (job 5),
   `rule_fee_deposit_mints_proportionally_with_fee_exact` VIOLATED (job 5).
2. **A way to observe what a handler hands to its token CPIs.** The stand-ins in the shared
   `invariants/cpi.rs` receive the amounts (`effect.assets_to_vault`, `effect.assets_to_fee`,
   `effect.shares_to_user`). If they recorded the amount of each call where a rule can read it (or
   the program's accounting functions carried a `hook_on_exit` under the unit's feature), one light
   rule per handler could tie the token movements to the `VaultEffect`, and every statement this
   unit proves at the accounting layer would hold at the handler. Both formulations available to
   me without that (jobs 2 and 4) timed out.
3. **`fee_deposit_conserves_assets` has no verdict.** Its rule is the plain statement and does not
   finish in 25 minutes even with five handler rules in the job (job 4). With item 2 it reduces to
   a statement about the two recorded transfer amounts.
4. For whoever maintains shared invariants: a predicate relating the vault's recorded `shares` to
   the shares mint's supply would not be preserved by `process_deposit_with_fee_exact` (expected
   failure 5).
