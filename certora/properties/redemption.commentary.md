# redemption: commentary (round 2)

Module: `programs/vault/src/certora/specs/redemption.rs`
sha256 of the module as handed over, and as checked by the last full job:
`340d9bf6cf4acab65dee8cd25daf97ca5ab46bce6db9d756427cb0943f985322`
Built with `--features certora,certora_unit_redemption`, cvlr 0.6.4 / cvlr-solana 0.4.7.
Settings: `loop_iter` 2, `optimistic_loop` off (the unit's default conf, unchanged).
Summaries: none (`programs/vault/src/certora/summaries/redemption.txt` was not written).

## Result

Last full job (round-2 job 3, no `--rule`, 22 rules, the module exactly as handed over):
https://prover.certora.com/output/60724/77508f55ef044f4993bfa389e270ddc3?anonymousKey=780dfbfab8c1548e73cfed03dc430f5dbc31b107

22 VERIFIED. No VIOLATED, no TIMEOUT, no SANITY_FAILED. Every rule of the module has a verdict in
that job. There is no expected failure.

Not in the module, and without a verdict: the two handler-level sequence rules of
`deposit_then_redeem_gives_no_profit` (TIMEOUT in round-2 job 1, removed; see that property and
"What was tried and dropped"). That property is mapped `partial`.

`vault_solvent`, assumed where a property names a solvent vault, was re-run by the orchestrator on
the shared code of this round:
https://prover.certora.com/output/60724/2c3643c9803e46768de08f42feabb304?anonymousKey=ec9f6a78fba2b43e59f5e51854a40152f5ebd35f
read once before hand-over: FINISHED, all seven step rules VERIFIED
(`rule_vault_solvent_process_deposit`, `_process_deposit_exact`, `_process_deposit_with_fee`,
`_process_deposit_with_fee_exact`, `_process_redeem_shares`, `_process_slash`,
`_process_update_reward`).

| rule | drives | verdict in the last full job |
|---|---|---|
| `rule_redeem_pays_at_most_proportional_assets` | `crate::processor::process_redeem_shares` | VERIFIED |
| `rule_redeem_pays_at_most_proportional_assets_accounting` | `crate::operations::vault_redeem_shares` | VERIFIED |
| `rule_redeem_not_short_beyond_rounding` | `crate::processor::process_redeem_shares` | VERIFIED |
| `rule_redeem_not_short_beyond_rounding_accounting_shares_outstanding` | `crate::operations::vault_redeem_shares` | VERIFIED |
| `rule_redeem_handler_applies_vault_redeem_shares` | `crate::processor::process_redeem_shares` and `crate::operations::vault_redeem_shares` | VERIFIED |
| `rule_redeem_accounting_returns_what_it_records` | `crate::operations::vault_redeem_shares` | VERIFIED |
| `rule_redeem_burns_exactly_amount` | `crate::processor::process_redeem_shares` | VERIFIED |
| `rule_redeem_pays_the_redeemer_the_recorded_decrease` | `crate::processor::process_redeem_shares` | VERIFIED |
| `rule_redeem_never_pays_into_the_passed_vault_assets_account` | `crate::processor::process_redeem_shares` | VERIFIED |
| `rule_redeem_never_pays_into_the_recorded_vault_assets_account` | `crate::processor::process_redeem_shares` | VERIFIED |
| `rule_redeem_can_exit_partial` (probe) | `crate::processor::process_redeem_shares` | VERIFIED (reached) |
| `rule_redeem_can_exit_partial_control` | no program call (control) | VERIFIED (reached) |
| `rule_redeem_can_exit_full` (probe) | `crate::processor::process_redeem_shares` | VERIFIED (reached) |
| `rule_redeem_can_exit_full_control` | no program call (control) | VERIFIED (reached) |
| `rule_redeem_exit_accounting_never_errs` | `crate::operations::vault_redeem_shares` | VERIFIED |
| `rule_redeem_exit_accounting_can_err_above_shares` (probe) | `crate::operations::vault_redeem_shares` | VERIFIED (reached) |
| `rule_deposit_then_redeem_gives_no_profit_accounting_deposit` | `crate::operations::vault_deposit_assets`, then `crate::operations::vault_redeem_shares` | VERIFIED |
| `rule_deposit_then_redeem_gives_no_profit_accounting_deposit_exact` | `crate::operations::vault_deposit_assets_exact`, then `crate::operations::vault_redeem_shares` | VERIFIED |
| `rule_deposit_handler_applies_vault_deposit_assets` | `crate::processor::process_deposit` and `crate::operations::vault_deposit_assets` | VERIFIED |
| `rule_deposit_exact_handler_applies_vault_deposit_assets_exact` | `crate::processor::process_deposit_exact` and `crate::operations::vault_deposit_assets_exact` | VERIFIED |
| `rule_deposit_accounting_returns_what_it_records_vault_deposit_assets` | `crate::operations::vault_deposit_assets` | VERIFIED |
| `rule_deposit_accounting_returns_what_it_records_vault_deposit_assets_exact` | `crate::operations::vault_deposit_assets_exact` | VERIFIED |

No rule drives a function the harness wrote. The only helper with logic in the module is
`assume_exit_pre_state`, which reads the pre-state and writes the four assumptions the property
`redeem_can_exit` states.

## What changed from round 1 (the judge's blocking items)

* **B1.** `rule_redeem_not_short_beyond_rounding` (handler) now assumes the property's stated
  precondition `shares_before > 0` and nothing else (no `vault_solvent`, no bare assumption), on
  `crate::certora_handler_accounts!(process_redeem_shares)`. It is VERIFIED (jobs 2 and 3). One
  accounting rule is kept, `rule_redeem_not_short_beyond_rounding_accounting_shares_outstanding`,
  with the same single assumption; the unrestricted accounting rule and the bare assumption
  `shares_before != 0 || assets_before == 0` are deleted. Both `expected_failures` entries are
  deleted. The property has no expected failure.
* **B2.** The one attempt at the direct two-handler sequence in recorded terms was made, alone in
  job 1: both rules TIMEOUT at the 60-minute limit; removed. As the judge's fallback, the module
  now has the recorded-state link for both deposit handlers
  (`rule_deposit_handler_applies_vault_deposit_assets`,
  `rule_deposit_exact_handler_applies_vault_deposit_assets_exact`), with the stated caveat, and
  `rule_deposit_accounting_returns_what_it_records_*`. The token-link rules for the deposit
  handlers (B2 items 2 and 3) are in the `deposits` module this round, by the orchestrator's
  instruction, and are cited by name, not repeated. The `partial` entry names what is proved
  here, what is left to those rules, and the `process_deposit` self-transfer case with both of
  its conditions.
* **B3.** `rule_redeem_exit_accounting_never_errs` assumes `amount > 0` (with `amount <=
  shares_before` and `vault_solvent`) in place of the bare assumption.
* **B4.** `partial` has the token-model sentence for `redeem_pays_at_most_proportional_assets`;
  the module's header comment is rewritten.
* **Exact-length accounts.** Every handler-level rule, the probes and their controls included,
  builds its accounts with `crate::certora_handler_accounts!(<handler>)`.
* **Added without being asked:** `rule_redeem_exit_accounting_can_err_above_shares`, the probe the
  other way for the `is_ok()` assertion of `rule_redeem_exit_accounting_never_errs`
  (`cvlr.md`, "Probe a 'never returns `Err`' claim the other way").

## Shape common to the handler-level rules

Exactly the eight accounts the handler takes, from the shared
`crate::certora_handler_accounts!(process_redeem_shares)` (one
`cvlr_solana::cvlr_new_account_info()` per position, the constructor
`cvlr_deserialize_nondet_accounts` uses for each of its 16: arbitrary key, owner, flags, lamports,
data and data length), passed as `&account_array[..]` to
`crate::processor::process_redeem_shares`, whose account list is: 0 vault, 1 vault assets token
account, 2 assets mint, 3 shares mint, 4 user shares token account, 5 authority (signer), 6 user
assets token account, 7 token program. Every such rule ends with
`core::mem::forget(account_array)`.

What the exact-length array leaves out: the handler reads exactly its first eight accounts through
`next_account_info` and nothing after them, so the only calls not covered are calls that pass
extra, unread accounts. (The two deposit `handler_applies` rules use
`certora_handler_accounts!(process_deposit)` / `(process_deposit_exact)`, also eight accounts,
read the same way by `DepositContext::load`.)

The vault is read in place with the shared `invariants::support::vault_of`; token balances and the
mint supply with `cvlr_solana::token::spl_token_account_get_amount` / `spl_mint_get_supply`. The
handler is called and `.unwrap()`ed (except in the probes), so every assertion is "success
implies": in the verified build the program's `require*!` guards panic, and a path that panics or
returns `Err` is pruned, as the runtime reverts it.

Implicit, by pruning, and the same as what the handler itself requires: the vault account's data
is at least `size_of::<Vault>()` bytes (the read through `vault_of` panics otherwise, as
`VaultInfo::get` does); an account whose token balance or supply a rule reads has at least 165 /
82 bytes (the accessor panics otherwise, as the handler's own token calls do). No `data_len()`
equality, key, owner or signer assumption is written anywhere.

`paid` (the assets paid to the redeemer) is measured in the arithmetic rules as what the vault's
recorded assets decrease by across the call. `rule_redeem_pays_the_redeemer_the_recorded_decrease`
proves, for every successful call of the handler, that this decrease is exactly the increase of
the user assets token account's balance, so the two measures are the same number. The split keeps
the nonlinear rules on the vault account alone and the token-balance rules free of arithmetic.

**Every statement about a token balance in this document (properties 1 to 4, and the redeem leg of
property 5) is to be read this way:** in the repository's source the token CPI functions
(`processor/spl_token_utils.rs`) are empty stubs, so the shipped program moves no token. Under
feature `certora`, `cvlr::mock_fn` replaces them with the stand-ins of `invariants/cpi.rs`, built
on the cvlr-solana 0.4.7 token models. The verdicts are about the amounts and the accounts the
handler hands to its CPI functions, as those models move them; the models make none of the Token
program's checks (owner, authority and signer, mint match).

## Per property

### `redeem_pays_at_most_proportional_assets`

* `rule_redeem_pays_at_most_proportional_assets` (handler,
  `crate::processor::process_redeem_shares`): assume `vault_solvent` on the pre-state, call,
  assert `paid * shares_before <= amount * assets_before` with exact products (`NativeInt` built
  from `u64`s). `paid = assets_before.saturating_sub(assets_after)`: if the recorded assets did
  not fall, the signed inequality holds trivially, so the floor at zero loses nothing.
  * Assumption `vault_solvent`: stated by the property ("from a solvent vault"), and the proved
    shared invariant. What is behind it: the seven step rules of `invariant_rules.rs`,
    `rule_vault_solvent_process_deposit`, `_process_deposit_exact`, `_process_deposit_with_fee`,
    `_process_deposit_with_fee_exact`, `_process_redeem_shares`, `_process_update_reward`,
    `_process_slash`, all VERIFIED in the re-run cited at the top. There is no base case: no
    instruction creates a `Vault`, so "from a solvent vault" reads "if the vault was created
    solvent".
  * In the state `shares == 0 < assets` (solvent) the verified build lets a redeem of 0 shares
    succeed where the deployed program returns `Err` (zero divisor, see "What the verdicts rest
    on"). The rule holds there too (`paid == 0`); the verdict covers a superset of the deployed
    program's successes.
* `rule_redeem_pays_the_redeemer_the_recorded_decrease` (handler): ties `paid` to the redeemer's
  token balance (third property). A token statement: read as the paragraph above says.
* `rule_redeem_pays_at_most_proportional_assets_accounting`: the same bound on
  `crate::operations::vault_redeem_shares` over an arbitrary solvent `Vault`
  (`alloc_mut_ref_havoced`). Redundant beside the handler-level rule; kept as a second, cheaper
  statement. Narrowing: not the handler; account validation, the handler's guards and the token
  movements are outside it. `rule_redeem_handler_applies_vault_redeem_shares` ties it to the
  handler.

### `redeem_not_short_beyond_rounding`

Both rules assert (1) the recorded assets did not rise and (2) `(paid + 1) * shares_before >
amount * assets_before`, with `paid` the recorded decrease. Together these are the signed
statement (if the recorded assets rose, `paid + 1 <= 0` and the inequality is false; assertion (1)
reports it). The `+ 1` is the property text's one-atom rounding.

* Assumption, in both, and the only one: `shares_before > 0`. It is the property's own stated
  precondition ("from a vault with outstanding shares (shares_before > 0)"). The text names no
  solvent vault, so `vault_solvent` is not assumed, and the rules hold for an insolvent vault with
  shares as well. With `shares_before > 0` no path goes through a zero divisor, so the verdicts do
  not touch the one input on which the verified build's `mul_div_floor` differs from the deployed
  one.
* `rule_redeem_not_short_beyond_rounding` (handler, `crate::processor::process_redeem_shares`):
  the property as written. VERIFIED in jobs 2 and 3. It is the property's primary rule.
* `rule_redeem_not_short_beyond_rounding_accounting_shares_outstanding`
  (`crate::operations::vault_redeem_shares`, arbitrary `Vault`): the same statement on the
  accounting function. Narrowing: not the handler. It stands beside the handler-level rule and is
  no longer needed to carry the property.
* "Paid" as a token amount is `rule_redeem_pays_the_redeemer_the_recorded_decrease`: a token
  statement, read as above.
* The round-1 VIOLATED verdicts of the two `redeem_not_short_beyond_rounding` rules were against
  the earlier, unrestricted text, at `shares_before == 0`, where the only successful redeem burns
  0 and pays 0 and nothing is owed. They were not findings and are not issues of the program.

### The handler and its accounting function

* `rule_redeem_handler_applies_vault_redeem_shares`: on the handler's accounts, read the vault's
  `shares_before` and `assets_before`; allocate a second, separate `Vault` `model`
  (`alloc_mut_ref_havoced`, every other field arbitrary) and assume `model.num_shares() ==
  shares_before` and `model.num_assets() == assets_before`; call the program's
  `crate::operations::vault_redeem_shares(model, amount)` and the program's
  `crate::processor::process_redeem_shares(accounts, amount).unwrap()`; assert that the model call
  returned `Ok` and that the vault account's shares and assets after the handler equal the
  model's.
  * The two assumptions are on an object the rule creates, to define it; they constrain no program
    state. Both calls run the program's own code; nothing is reimplemented.
    `vault_redeem_shares` has no `require!` (its refusals are returned `Err`s), so the model call
    prunes nothing.
  * What it gives: whatever a `*_accounting*` rule proves about every `Ok` call of
    `vault_redeem_shares` on a `Vault` with given recorded shares and assets holds across every
    successful handler call from a vault with those recorded amounts. The implication goes from
    handler success to accounting success, not the other way.
* `rule_redeem_accounting_returns_what_it_records`: after `Ok`, `shares_to_burn == amount`, the
  recorded shares fall by exactly `amount` and the recorded assets by exactly `assets_to_user`
  (exact integers). No assumption.

### `redeem_burns_exactly_and_pays_the_redeemer`

One rule per clause, each on `crate::processor::process_redeem_shares`, with no assumption beyond
the implicit shape pruning. The first two are token statements, read as above.

* `rule_redeem_burns_exactly_amount`: `user_shares_after + amount == user_shares_before` over
  exact integers (the balance of account 4).
* `rule_redeem_pays_the_redeemer_the_recorded_decrease`: the recorded assets do not rise, and
  `user_assets_after + assets_after == user_assets_before + assets_before` over exact integers
  (account 6's balance and the vault's recorded assets): the signed increase equals the signed
  decrease.
* `rule_redeem_never_pays_into_the_passed_vault_assets_account`: `accounts[6].key ==
  accounts[1].key` is evaluated before the call (keys do not change), the call must succeed, and
  the rule asserts the comparison was false.
* `rule_redeem_never_pays_into_the_recorded_vault_assets_account`: the same with the key the vault
  records, `Vault::vault_assets_account`, compared in place with `accounts[6].key` in the
  pre-state.

"The vault assets account itself" is taken both ways: the account passed in that position and the
account the vault records. An account is identified by its key (`==` on `Pubkey`s; no ordering).

**Whose shares.** `process_redeem_shares` requires a signer at position 5 and compares it with
nothing; it does not check that the signer controls the user shares account, nor that either user
account belongs to the right mint. On chain those are the Token program's burn and transfer
checks. Under the model any signer can burn any account's shares and be paid. No rule of this
module says whose shares are burned, so this property must not be read as "only the holder can
redeem its shares".

### `redeem_can_exit`

Pre-state, written once in `assume_exit_pre_state` and used by the probes and their controls: a
solvent vault (`vault_solvent`; stated by the property, and the proved invariant, same seven step
rules), the vault assets token account's balance `>=` the recorded assets, the shares mint's
supply `==` the recorded shares, and the user shares account's balance `== amount`. All four are
the property's own words.

* `rule_redeem_can_exit_partial`: plus `0 < amount < shares_before`; the handler is called without
  `.unwrap()`; `cvlr_satisfy!(result.is_ok())`.
* `rule_redeem_can_exit_full`: plus `amount == shares_before` and `amount > 0` (all outstanding
  shares, the last holder's full exit); same call and `satisfy`.
* `rule_redeem_can_exit_partial_control`, `rule_redeem_can_exit_full_control`: the same
  assumptions with `cvlr_satisfy!(true)` in place of the call.
* **How to read the verdicts.** These four, and `rule_redeem_exit_accounting_can_err_above_shares`
  below, are `satisfy` rules: VERIFIED means the `satisfy` was reached. For a probe: at least one
  execution from the stated pre-state exists in which `process_redeem_shares` returns `Ok`. For a
  control: the assumptions admit a state. A reached probe shows one succeeding input, not that
  every such input succeeds.
* **What each witness goes through.** `amount > 0` forces `shares_before > 0`, so no witness goes
  through the zero divisor. `RedeemSharesContext::load` derives no PDA (it never calls
  `check_vault`), so no witness goes through the PDA stand-ins. Every successful redeem goes
  through the two token stand-ins (`spl_burn_shares`, `spl_transfer_assets_from_vault`); the
  models move the amounts (the pre-state gives the balances they need: the holder's `amount`
  shares, a supply of at least `amount`, a vault assets balance of at least the payout, so the
  witness does not rest on the stand-in's `cvlr_assume!` of a covered source) and perform none of
  the Token program's checks, so the witness does not show that the Token program accepts the
  authority, the owners or the mints of the witness's accounts; and in the shipped source those
  CPI functions are empty stubs.
* `rule_redeem_exit_accounting_never_errs`: the assertion beside the probes, on
  `crate::operations::vault_redeem_shares` over an arbitrary `Vault`: with `vault_solvent` and
  `0 < amount <= shares_before`, the function returns `Ok`. None of this function's failures is a
  `require!` (they are `checked_sub`, the `u64` range of the quotient and `check_invariant`, all
  returned as `Err`), so no failing input is pruned: the arithmetic and the solvency check never
  refuse an exit of up to all outstanding shares.
  * `vault_solvent`: stated by the property; the proved invariant (same step rules).
  * `amount > 0` and `amount <= shares_before`: the property's own range, the one the probes use
    ("a holder whose shares account holds `amount` shares" redeems a partial amount or all
    outstanding shares; a holder's balance is part of the mint supply, which the property equates
    with the recorded shares). Together they give `shares_before > 0`: no zero divisor, and no
    assumption whose only justification would be a difference between the two builds.
  * Narrowing: not the handler. The handler's own refusals (the signer check, the three key
    comparisons with the vault's recorded keys, the self-transfer guard, the token program id)
    and the Token program are outside it; the probes are what reach the handler.
* `rule_redeem_exit_accounting_can_err_above_shares`: on a solvent vault, some `amount >
  shares_before` makes `crate::operations::vault_redeem_shares` return `Err`
  (`cvlr_satisfy!(result.is_err())`, reached). It shows that the model of this function has an
  `Err` path, so the `is_ok()` assertion above does not hold merely because `Err` is unreachable
  in the model.
* **What this property's rules show, in one sentence:** one successful call exists per case, in
  the model, and the accounting function never refuses a solvent exit. That the handler accepts
  EVERY such call is not shown and cannot be with these tools (a refusing `require!` panics and is
  pruned). The state `shares == 0 < assets`, in which the deployed redeem returns `Err` for every
  amount, has no holder to lock in; the assets stranded there are the deposits unit's availability
  finding, not this unit's.

### `deposit_then_redeem_gives_no_profit` (spans a sequence) — `partial`

No rule of the module runs two handlers in sequence (the attempt is under "What was tried and
dropped"). The property is carried in RECORDED terms, by a composition done by hand of rules that
are each VERIFIED:

* (a) `rule_deposit_then_redeem_gives_no_profit_accounting_deposit` and `..._deposit_exact`: on
  one arbitrary `Vault` (`alloc_mut_ref_havoced`) assumed solvent, the program's
  `crate::operations::vault_deposit_assets` (resp. `vault_deposit_assets_exact`) with an arbitrary
  amount, `.unwrap()`, then the program's `crate::operations::vault_redeem_shares` with exactly
  the deposit's `shares_to_user`, `.unwrap()`; assert `redeem.assets_to_user <=
  deposit.assets_to_vault`. Strict, no tolerance.
  * `vault_solvent`: stated by the property ("starting from a solvent vault"); the proved
    invariant (same step rules).
  * No zero divisor is reachable on a successful path: the deposit divides by `assets`
    (`assets == 0` with a solvent vault means `shares == 0 == assets`, the equal branch), and
    `mint_shares` requires a positive number of shares, so the redeem divides by a positive
    number.
* (b) `rule_deposit_accounting_returns_what_it_records_vault_deposit_assets`, `..._exact` and
  `rule_redeem_accounting_returns_what_it_records`: after `Ok`, the returned `shares_to_user` /
  `assets_to_vault` / `assets_to_user` are exactly the changes of the recorded shares and assets
  (exact integers). No assumption.
* (c) `rule_deposit_handler_applies_vault_deposit_assets`
  (`crate::processor::process_deposit` against `crate::operations::vault_deposit_assets`),
  `rule_deposit_exact_handler_applies_vault_deposit_assets_exact`
  (`crate::processor::process_deposit_exact` against
  `crate::operations::vault_deposit_assets_exact`) and
  `rule_redeem_handler_applies_vault_redeem_shares`: a successful handler call changes the
  recorded shares and assets exactly as its accounting function does on a `Vault` with the same
  recorded amounts (the model call is `Ok` and leaves the same two amounts). No assumption on the
  vault; the accounts each call is given are arbitrary, so the two legs need not use the same user
  accounts or signer.
  * Caveat for the two deposit rules: in the verified build `Vault::mint_shares` and
    `Vault::add_token` refuse a zero amount with `panic!()` (`require_gt!`), so on such an input
    the model call prunes the path instead of returning `Err`, and `cvlr_assert!(model_ok)` cannot
    observe a handler success on which the separate call would have refused that way. (The handler
    runs the same two functions on the same recorded amounts and the same `amount`.)
  * These two rules cross the PDA stand-ins of `invariants/pda.rs` (`DepositContext::validate`
    calls `check_vault` twice): the verdicts hold for every outcome of the derivation and
    establish nothing about which address is accepted.

How they compose: a successful deposit handler call from recorded `(S0, A0)` leaves `(S1, A1)`
that the accounting function also leaves (c), with `S1 - S0 == shares_to_user` and `A1 - A0 ==
assets_to_vault` (b); a successful redeem handler call of `S1 - S0` from `(S1, A1)` leaves `A2`
that `vault_redeem_shares` also leaves (c), with `A1 - A2 == assets_to_user` (b); and (a) gives
`assets_to_user <= assets_to_vault`, so `A1 - A2 <= A1 - A0`. The step from (a)'s single `Vault`
to (c)'s separate model `Vault`s uses that the three accounting functions read and write only
`shares` and `assets` (`convert_*`, `mint_shares`, `add_token`, `burn_shares`, `del_token`,
`check_invariant`); that is read from the code, not proved by a rule.

**What the narrowing costs, and what is left to the `deposits` module.** Recorded terms are not
tokens. For the redeem leg the token side is here: `rule_redeem_pays_the_redeemer_the_recorded_decrease`.
For the deposit legs it is in `programs/vault/src/certora/specs/deposits.rs`, not repeated here
(names and verdicts as in `certora/properties/deposits.status.json` when this was handed over;
all five VERIFIED in that module's last full job
https://prover.certora.com/output/60724/edc3ca5aa423472ea23125333430db49?anonymousKey=6061db695f9c9d07d2d2d35b65d8b5d537a04c55):

* shares side, both handlers: `rule_deposit_token_movements_shares_process_deposit`,
  `rule_deposit_token_movements_shares_process_deposit_exact` (the depositor's shares account
  rises by exactly the recorded shares minted, so "the shares just minted" is `S1 - S0`);
* assets side, `process_deposit_exact`:
  `rule_deposit_token_movements_assets_from_user_process_deposit_exact` (the depositor's assets
  account falls by exactly the recorded rise) and
  `rule_deposit_token_movements_assets_to_vault_process_deposit_exact`;
* assets side, `process_deposit`: `rule_deposit_token_movements_assets_process_deposit_distinct_source`,
  only when the depositor's assets account is not the vault's assets account.

**Not established, and false under the token model: `process_deposit` with the vault's assets
account as the source.** There the deposit takes nothing and the redeem pays out
(`deposits`: `rule_deposit_takes_exactly_amount_process_deposit` and
`rule_deposit_rejects_vault_assets_account_as_source_process_deposit`, both VIOLATED in that
module's last full job). It is BOTH of two things. The program lacks a guard of its own that
`process_deposit_exact`, both fee deposits and `process_redeem_shares` have (the `require_ne!` is
commented out in `processor/deposit.rs`). And the harm additionally needs the Token program to
accept a transfer from the vault's assets account to itself authorised by a key that is neither
its owner nor its delegate, which SPL Token refuses (it validates the authority before its
self-transfer return), while in the shipped source the CPI is an empty stub and nothing checks.
Who acts: any signer; it chooses `user_assets_account`. No rule of this module fails on it,
because this module's rules for the property speak of recorded amounts (in recorded terms the
bound holds in that case too); the finding and its marking are the `deposits` module's.

## What the verdicts rest on, beyond the program's own code

* **The verified build.** Verdicts are about the build with feature `certora`: `require*!` panics
  instead of returning `Err` (same successes; every assertion rule here is "success implies" and
  none asserts `is_err()`), and `mul_div_floor` is the program's own `math_certora` version
  (`NativeInt::muldiv`): the same result for a non-zero divisor, 0 instead of `Err(MathOverflow)`
  for a zero one. In `process_redeem_shares` a zero divisor is reachable only with `shares == 0 !=
  assets`, which gives the verified build one extra success: a redeem of 0 shares from a vault
  with no shares and positive assets, which changes nothing. Where that state is admitted
  (`rule_redeem_pays_at_most_proportional_assets` and its accounting twin, the token-balance and
  key-guard rules, the two `handler_applies`/`returns_what_it_records` redeem rules) the assertion
  holds on the extra success too, so those verdicts cover a superset of the deployed program's
  successes. The rules of `redeem_not_short_beyond_rounding`, the probes and
  `rule_redeem_exit_accounting_never_errs` exclude it through the property's own preconditions
  (`shares_before > 0`, resp. `0 < amount <= shares_before`); no rule of the module carries a
  bare assumption.
* **Token CPI stand-ins.** As stated under "Shape": empty stubs in the shipped source; under
  `certora` the stand-ins of `invariants/cpi.rs` on the cvlr-solana 0.4.7 models. `spl_burn`
  subtracts the amount from the source account's balance and from the mint's supply;
  `spl_token_2022_transfer` moves the amount between two accounts with different keys and does
  nothing for equal keys. They perform none of the Token program's checks, and an insufficient
  source balance is assumed away (the path is dropped). Since the barrier the stand-in
  `spl_transfer_assets_from_vault` itself assumes that the vault's assets account covers the
  amount, whatever the keys; the equal-keys case it was added for is never reached by a
  successful redeem, because the handler refuses equal keys before the transfer.
* **Distinct accounts occupy disjoint memory.** The accounts' keys may coincide; their data never
  overlaps. One on-chain account passed in two positions shows up only as equal keys. The two
  key-guard rules are about exactly that. The balance rules do not cover one account serving in
  two positions with shared data (for example the same account as user shares and user assets
  account); on chain the Token program refuses such a call for the mint mismatch, which the model
  does not represent, and `Vault::validate` refuses `assets_mint == shares_mint`.
* **PDA derivation.** `RedeemSharesContext::load` / `validate` never call `check_vault`, so no rule
  that drives `process_redeem_shares` crosses the stand-ins of `invariants/pda.rs`. The two deposit
  `handler_applies` rules do (see property 5). Nothing in this module, in round 1 or now, rested
  on which address a derivation returns, and no marking or companion rule existed because of the
  old `create_program_address` summary.
* **`vault_solvent`** has no base case because no instruction creates a `Vault`; every "from a
  solvent vault" verdict reads "if the vault was created solvent". Every use of the predicate in
  this module is also the property's own stated precondition.
* **`spl_token::check_program_account`** is the SPL Token crate's own code, run unmodified.

## Functions the prover treated as external

Printed by `wait` for every job of this round, including the last full one:

* `alloc::rc::Rc<T,A>::drop_slow_0`, `alloc::rc::Rc<T,A>::drop_slow_1`
* `core::ptr::drop_in_place<certora_vault::loaders::utils::Signer>`
* `core::ptr::drop_in_place<solana_program::account_info::AccountInfo>`

All four are destructors of the `AccountInfo` clones the handlers' context structs hold. An
external call returns an arbitrary value and writes nothing, so in the model the `Rc` counts of an
account's `lamports` and `data` are not decremented when the context is dropped. No rule reads an
`Rc` count and none of these functions writes account data. The `RefMut<Vault>` a handler takes
and the token models' `borrow_mut`s are released by code the prover analyzed: every handler-level
assertion rule reads the vault or a token account again after the handler, which would panic on a
live borrow, and the vacuity check (`rule_sanity: basic`) passed for every assertion rule. The
accounting-level rules call no handler and reach none of these functions.

## What was tried and dropped

* **Round 2, job 1: the handler-level deposit-then-redeem sequence in recorded terms**, as the
  round-1 judge specified it (B2 item 1), alone in a `--rule` job:
  `rule_deposit_then_redeem_gives_no_profit_process_deposit` and
  `rule_deposit_then_redeem_gives_no_profit_process_deposit_exact`. Each: accounts from
  `certora_handler_accounts!(<deposit handler>)`; assume `vault_solvent`; read `(S0, A0)`; deposit
  handler `.unwrap()`; read `(S1, A1)`; assert `S1 >= S0`; `process_redeem_shares` on clones of
  the same `AccountInfo`s with the two user token accounts in swapped positions, amount `S1 - S0`,
  `.unwrap()`; read `A2`; assert `A2 >= A0`. No token balance read, no model call. Outcome: both
  TIMEOUT when the job reached its 60-minute limit. Statistics printed by `wait`:
  `process_deposit`: "solving (splits attempted 100, 50 % proved, splitting depth 10 of 10); path
  count approx. 2^27; 4 nonlinear operations"; `process_deposit_exact`: "solving (splits attempted
  115, 12 % proved, splitting depth 10 of 10); path count approx. 2^28; 6 nonlinear operations".
  The path count did not fall against round 1 (2^26 / 2^28 on 16 accounts with the old PDA
  summary and token reads): it is the product of two handlers' paths, not the arithmetic alone.
  Not retried (one job, as the judge set, and a second 60-minute job would take this property
  past a quarter of the allowance). The rules were removed, so the final full run has no rule
  without a verdict; the fallback the judge named (the deposit `handler_applies` rules) was
  written and is VERIFIED.
* **Round 1, for the record** (those jobs are not this round's evidence): the same sequence
  reading token balances (TIMEOUT); arithmetic rules that also read token balances (TIMEOUT;
  replaced by the recorded-decrease form plus the token link, which the judge asked to keep); one
  key-guard rule with both comparisons (TIMEOUT; the two split rules state the same thing and are
  kept). The round-1 handler-level `redeem_not_short_beyond_rounding` rule with `shares_before >
  0`, which timed out twice on the 16-account array at the 25-minute limit, is back as the
  property's primary rule and VERIFIED on the 8-account array in about 5 minutes of job time for
  the whole 21-rule job.

## Rebuttals to the round-1 judge

None. Every blocking item (B1 to B4) and every item under "For round 2 regardless of the verdict"
was carried out as written. One point of B2 was carried out elsewhere by the orchestrator's
instruction, not rebutted: the token-link rules for the two deposit handlers (B2 items 2 and 3)
are in the `deposits` module this round and are cited here by name.

## Jobs (round 2)

| # | kind | rules | link | outcome |
|---|---|---|---|---|
| 1 | `--rule` | the two handler-level sequence rules, alone | https://prover.certora.com/output/60724/f9801e110c284f70b36c7106ae5f417e?anonymousKey=61bd948dda7d6f34066a98f4561c276a88ab7816 | 2 TIMEOUT (job limit, 60 minutes); rules removed afterwards |
| 2 | `--rule` | every other rule of the module at that point (21) | https://prover.certora.com/output/60724/3d2ad179bee4448ba351a2b347b4d551?anonymousKey=be3ec8efb58032a56341d815f54b74a91260f24f | 21 VERIFIED |
| 3 | full (last) | 22: the module as handed over (job 2's 21 rules unchanged, plus `rule_redeem_exit_accounting_can_err_above_shares`; the two sequence rules removed) | https://prover.certora.com/output/60724/77508f55ef044f4993bfa389e270ddc3?anonymousKey=780dfbfab8c1548e73cfed03dc430f5dbc31b107 | 22 VERIFIED |

Jobs 1 and 2 were built from one module (sha256
`b7d1a61dac1aef2baf1df4880e69e6b5ca3d0245d2a82fe583c4f64e26ce2bb3`). Job 3 was built from the
module as handed over (sha256 `340d9bf6cf4acab65dee8cd25daf97ca5ab46bce6db9d756427cb0943f985322`);
the module was not edited after job 3 was submitted.

Used this round: 3 jobs of 8 and 70 prover minutes of 480, as counted by `prover-cli --budget`
(the unit's total went from 6 jobs / 89 minutes after round 1 to 9 jobs / 159 minutes; jobs 1 and
2 together 65 minutes, job 3 five). One full run (job 3), which is the last job. No
`--unsat-core` job was needed (no rule was SANITY_FAILED) and no counterexample was read (no rule
was VIOLATED).

## Requests for the barrier

1. **If the two-handler sequence is wanted as one rule:** it does not finish in a 60-minute job at
   handler level in either form tried (job a7404ba9 in round 1, job f9801e11 in round 2). What
   would change that is outside this unit's files: a longer job limit for one `--rule` job
   (`process_deposit` stood at 50 % proved after 100 splits), or a shared helper that runs a
   deposit's accounting function on the vault account's bytes in place, so that only one handler
   is on the path. Not needed for any verdict above.
2. **For the report:** `deposit_then_redeem_gives_no_profit` is `partial` here and depends, for
   its token side on the deposit legs, on five rules of the `deposits` module named in
   `status.json`. If that module's round-2 review renames or drops one of them, this property's
   `partial` text has to follow.


## Orchestrator note (barrier after round 2)

After this module's round-2 full run (https://prover.certora.com/output/60724/77508f55ef044f4993bfa389e270ddc3?anonymousKey=780dfbfab8c1548e73cfed03dc430f5dbc31b107) and its judge's ACCEPT, the barrier changed one shared
file: `invariants/pda.rs` now returns only `Ok(arbitrary address)` (see its header and the last
entry of `certora/analysis/source_edits.json`). The module itself is unchanged. It was re-run in
full against the new shared code:

https://prover.certora.com/output/60724/05e5d164c46f46e884d5121bacb4e717?anonymousKey=5d0490cbfa1d4de4631a82dff931015dbbe3eeef

FINISHED; every rule has the same verdict as in the round-2 full run (compared rule by rule:
22 rules, no difference). `status.json` records this job as `last_full_job`. Where the
text above says a witness or a check "crosses the PDA stand-in", read the stand-in as it is now:
it returns an arbitrary address and never fails.
