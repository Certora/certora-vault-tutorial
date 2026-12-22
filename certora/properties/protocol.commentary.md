# protocol: commentary (round 2)

Module: `programs/vault/src/certora/specs/protocol.rs`, built with
`--features certora,certora_unit_protocol`, cvlr 0.6.4 / cvlr-solana 0.4.7.
Settings: `loop_iter` 2, `optimistic_loop` off (the unit's default conf, unchanged). No summaries file.

## Read this first

* **The last job, J2, is a full run (no `--rule`) of the module exactly as handed over, and it gave
  every rule a verdict: 67 rules, 48 VERIFIED, 19 VIOLATED, no TIMEOUT, no SANITY_FAILED, in 24
  minutes** (limit 60).
  Link: https://prover.certora.com/output/60724/2783f67a93a24978a37be91c198be211?anonymousKey=3b32e094c551799a90abf74901eab8a8c2b6e412
* Module sha256 at J2 and as handed over:
  `ecae6763994a25192c15cde3bcd4245800e8ba2861bc5a76b9ac01733e0c0ef6` (the file on disk and the copy
  in J2's submission archive `.certora_internal/2783f67a93a24978a37be91c198be211.zip` agree).
* Every verdict in `status.json` is J2's. Every counterexample quoted below and in `status.json`
  is J2's, read with `certora-cvlr cex`; where J1 is quoted it is named.
* **`vault_solvent` on the current shared code:** the orchestrator's re-run
  https://prover.certora.com/output/60724/2c3643c9803e46768de08f42feabb304?anonymousKey=ec9f6a78fba2b43e59f5e51854a40152f5ebd35f
  was read once (`wait --for 1`) before this hand-over: FINISHED, all seven steps VERIFIED
  (`rule_vault_solvent_process_deposit`, `_deposit_exact`, `_deposit_with_fee`,
  `_deposit_with_fee_exact`, `_redeem_shares`, `_slash`, `_update_reward`). Every place below that
  assumes `vault_solvent` rests on that job.
* Two handler-level rules that ran in round 2 are **not** in the module:
  `rule_deposit_rounding_loss_bounded_process_deposit` and `..._process_deposit_with_fee`. Both were
  VIOLATED in the `--rule` job J1 and were then left out so that the full run fits one job (they
  were the slowest and the third-slowest rule of J1 and are not required by the round-1 judge;
  details under "Rules left out"). `deposit_rounding_loss_bounded` is therefore
  checked on the accounting functions only (`partial`).
* One rule is marked `prover limitation` although it has a verdict
  (`rule_own_accounts_process_slash_vault_assets`, VIOLATED): the round-2 brief and the round-1
  judge's point 8 ask for exactly that marking. No other `prover limitation` entry exists.

## Rule table (verdicts of J2, the last full job)

"H" = drives the handler `crate::processor::process_<x>`; "L" = drives the handler's account
validation `crate::loaders::<Context>::load`; "A" = drives the accounting function
`crate::operations::vault_<x>`.

| property | rule | drives | verdict |
|---|---|---|---|
| recorded_shares_equal_mint_supply | `rule_shares_equal_mint_supply_process_deposit` | H `process_deposit` | VERIFIED |
| | `rule_shares_equal_mint_supply_process_deposit_exact` | H `process_deposit_exact` | VERIFIED |
| | `rule_shares_equal_mint_supply_process_deposit_with_fee` | H `process_deposit_with_fee` | VERIFIED |
| | `rule_shares_equal_mint_supply_process_deposit_with_fee_exact` | H `process_deposit_with_fee_exact` | **VIOLATED** (genuine issue) |
| | `rule_shares_equal_mint_supply_process_redeem_shares` | H `process_redeem_shares` | VERIFIED |
| recorded_assets_backed_by_vault_token_account | `rule_assets_backed_process_deposit` | H `process_deposit` | **VIOLATED** (genuine issue) |
| | `rule_assets_backed_process_deposit_distinct_accounts` | H `process_deposit`, two different keys | VERIFIED |
| | `rule_assets_backed_process_deposit_exact` | H `process_deposit_exact` | VERIFIED |
| | `rule_assets_backed_process_deposit_with_fee` | H `process_deposit_with_fee` | VERIFIED |
| | `rule_assets_backed_process_deposit_with_fee_exact` | H `process_deposit_with_fee_exact` | VERIFIED |
| | `rule_assets_backed_process_redeem_shares` | H `process_redeem_shares` | VERIFIED |
| | `rule_assets_backed_process_update_reward` | H `process_update_reward` | VERIFIED |
| | `rule_assets_backed_process_slash` | H `process_slash` | VERIFIED |
| recorded_assets_track_token_movement | `rule_assets_track_tokens_process_deposit` | H `process_deposit` | **VIOLATED** (genuine issue) |
| | `rule_assets_track_tokens_process_deposit_distinct_accounts` | H `process_deposit`, two different keys | VERIFIED |
| | `rule_assets_track_tokens_process_deposit_exact` | H `process_deposit_exact` | VERIFIED |
| | `rule_assets_track_tokens_process_deposit_with_fee` | H `process_deposit_with_fee` | VERIFIED |
| | `rule_assets_track_tokens_process_deposit_with_fee_exact` | H `process_deposit_with_fee_exact` | **VIOLATED** (genuine issue) |
| | `rule_assets_track_tokens_process_redeem_shares` | H `process_redeem_shares` | VERIFIED |
| | `rule_assets_track_tokens_process_slash` | H `process_slash` | **VIOLATED** (genuine issue) |
| | `rule_assets_track_tokens_process_slash_distinct_accounts` | H `process_slash`, two different keys | VERIFIED |
| share_price_never_decreases | `rule_share_price_never_decreases_process_deposit` | H `process_deposit` | VERIFIED |
| | `rule_share_price_never_decreases_process_deposit_exact` | H `process_deposit_exact` | **VIOLATED** (genuine issue) |
| | `rule_share_price_never_decreases_process_deposit_with_fee` | H `process_deposit_with_fee` | VERIFIED |
| | `rule_share_price_never_decreases_process_deposit_with_fee_exact` | H `process_deposit_with_fee_exact` | VERIFIED |
| | `rule_share_price_never_decreases_process_redeem_shares` | H `process_redeem_shares` | VERIFIED |
| | `rule_share_price_never_decreases_process_update_reward` | H `process_update_reward` | VERIFIED |
| | `rule_share_price_never_decreases_vault_deposit_assets` | A `vault_deposit_assets` | VERIFIED |
| | `rule_share_price_never_decreases_vault_deposit_assets_exact` | A `vault_deposit_assets_exact` | **VIOLATED** (genuine issue) |
| | `rule_share_price_never_decreases_vault_deposit_assets_with_fee` | A `vault_deposit_assets_with_fee` | VERIFIED |
| | `rule_share_price_never_decreases_vault_deposit_assets_with_fee_exact` | A `vault_deposit_assets_with_fee_exact` | VERIFIED |
| | `rule_share_price_never_decreases_vault_redeem_shares` | A `vault_redeem_shares` | VERIFIED |
| | `rule_share_price_never_decreases_vault_update_reward` | A `vault_update_reward` | VERIFIED |
| deposit_rounding_loss_bounded | `rule_deposit_rounding_loss_bounded_vault_deposit_assets` | A `vault_deposit_assets` | **VIOLATED** (genuine issue) |
| | `rule_deposit_rounding_loss_bounded_vault_deposit_assets_exact` | A `vault_deposit_assets_exact` | VERIFIED |
| | `rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee` | A `vault_deposit_assets_with_fee` | **VIOLATED** (genuine issue) |
| | `rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee_exact` | A `vault_deposit_assets_with_fee_exact` | VERIFIED |
| no_assets_without_shares | `rule_no_assets_without_shares_process_deposit` | H `process_deposit` | VERIFIED |
| | `rule_no_assets_without_shares_process_deposit_exact` | H `process_deposit_exact` | VERIFIED |
| | `rule_no_assets_without_shares_process_deposit_with_fee` | H `process_deposit_with_fee` | VERIFIED |
| | `rule_no_assets_without_shares_process_deposit_with_fee_exact` | H `process_deposit_with_fee_exact` | VERIFIED |
| | `rule_no_assets_without_shares_process_redeem_shares` | H `process_redeem_shares` | VERIFIED |
| | `rule_no_assets_without_shares_process_slash` | H `process_slash` | VERIFIED |
| | `rule_no_assets_without_shares_process_update_reward` | H `process_update_reward` | **VIOLATED** (genuine issue) |
| | `rule_no_assets_without_shares_vault_deposit_assets` | A `vault_deposit_assets` | VERIFIED |
| | `rule_no_assets_without_shares_vault_deposit_assets_exact` | A `vault_deposit_assets_exact` | VERIFIED |
| | `rule_no_assets_without_shares_vault_deposit_assets_with_fee` | A `vault_deposit_assets_with_fee` | VERIFIED |
| | `rule_no_assets_without_shares_vault_deposit_assets_with_fee_exact` | A `vault_deposit_assets_with_fee_exact` | VERIFIED |
| | `rule_no_assets_without_shares_vault_redeem_shares` | A `vault_redeem_shares` | VERIFIED |
| | `rule_no_assets_without_shares_vault_process_slash` | A `vault_process_slash` | VERIFIED |
| user_fund_movements_require_signer | `rule_requires_signer_deposit_context_load` | L `DepositContext::load` (`process_deposit`, `process_deposit_exact`) | VERIFIED |
| | `rule_requires_signer_deposit_with_fee_context_load` | L `DepositWithFeeContext::load` (`process_deposit_with_fee`, `process_deposit_with_fee_exact`) | VERIFIED |
| | `rule_requires_signer_redeem_shares_context_load` | L `RedeemSharesContext::load` (`process_redeem_shares`) | VERIFIED |
| handlers_accept_only_the_vaults_own_accounts | `rule_own_accounts_deposit_context_load` | L `DepositContext::load` | VERIFIED |
| | `rule_own_accounts_deposit_with_fee_context_load` | L `DepositWithFeeContext::load` | VERIFIED |
| | `rule_own_accounts_redeem_shares_context_load` | L `RedeemSharesContext::load` | VERIFIED |
| | `rule_own_accounts_process_update_reward` | H `process_update_reward` | VERIFIED |
| | `rule_own_accounts_process_slash_vault_assets` | H `process_slash` | **VIOLATED** (prover limitation) |
| | `rule_own_accounts_process_slash_assets_mint` | H `process_slash` | **VIOLATED** (genuine issue) |
| | `rule_own_accounts_slash_context_load_token_program` | L `SlashContext::load` (`process_slash`) | VERIFIED |
| vault_account_owned_by_program | `rule_vault_owned_by_program_process_deposit` | H `process_deposit` | **VIOLATED** (genuine issue) |
| | `rule_vault_owned_by_program_process_deposit_exact` | H `process_deposit_exact` | **VIOLATED** (genuine issue) |
| | `rule_vault_owned_by_program_process_deposit_with_fee` | H `process_deposit_with_fee` | **VIOLATED** (genuine issue) |
| | `rule_vault_owned_by_program_process_deposit_with_fee_exact` | H `process_deposit_with_fee_exact` | **VIOLATED** (genuine issue) |
| | `rule_vault_owned_by_program_process_redeem_shares` | H `process_redeem_shares` | **VIOLATED** (genuine issue) |
| | `rule_vault_owned_by_program_process_update_reward` | H `process_update_reward` | **VIOLATED** (genuine issue) |
| | `rule_vault_owned_by_program_process_slash` | H `process_slash` | **VIOLATED** (genuine issue) |

No property is skipped. No rule drives a function the module defines: the module's only functions
are the predicate `no_assets_without_shares` and the macros that generate the rules.

**Vacuity.** Each of the 48 VERIFIED rules also passed its vacuity check in J2 (`rule_sanity: basic`;
the job's statistics hold one `-rule_not_vacuous_cvlr` instance per verified rule and `wait` printed
no SANITY_FAILED). This includes the VERIFIED rules through `process_deposit`,
`process_deposit_exact` and `process_slash`, whose round-1 sanity verdicts could have been satisfied
by the false success of the old PDA summary: J2 ran on the `invariants/pda.rs` stand-in, under
which a handler cannot succeed from its validation having done nothing.

## What the verdicts rest on (true of every rule that reaches the code named)

* **Success-implies shape.** Under feature `certora` the program's `require!` / `require_*!` panic
  (`utils/guards.rs`). Every rule calls the program function, `.unwrap()`s it and asserts what a
  success guarantees; a path that panics or returns `Err` is pruned, as the runtime reverts it.
  No rule asserts `is_err()`.
* **Token CPI stand-ins (judge's Commentary 1).** Every verdict about a token balance or the mint
  supply is about the program with its token CPIs replaced by the cvlr-solana models. The shipped
  `processor/spl_token_utils.rs` functions are empty stubs (and `spl_token_account_amount` returns
  0), so the stand-ins `crate::certora::specs::invariants::cpi::*` (`cvlr::mock_fn`) are the only
  definition of what a CPI does; the findings are about the program as its comments intend it. The
  models move amounts in the token accounts' data and the mint's supply and make none of the Token
  program's checks (owner, authority and signer, mint match). A transfer between two accounts with
  equal keys moves nothing. A source balance that is too small ends the path; since the barrier,
  the two transfer stand-ins require the source balance to cover the amount also when the two keys
  are equal (the Token program's own funds check). Every rule that reads a balance or a supply
  reads it with `spl_token_account_get_amount` / `spl_mint_get_supply`, the accessors the models
  write through. The rules that read them assert a relation between the program's books and what
  the program asked the CPI to move: they are about the program's choice of amounts and accounts.
* **PDA derivation.** The program's two derivations (`crate::state::create_vault_assets_account_address`,
  `create_vault_shares_mint_address`) are replaced by the stand-ins of
  `crate::certora::specs::invariants::pda`: each call returns a well-formed arbitrary result,
  `Ok` of an arbitrary address or `Err(InvalidSeeds)`, independent of its arguments. So
  `check_vault` in `DepositContext` and `SlashContext` accepts or refuses any account. No VERIFIED
  verdict here rests on which address is derived (an assertion holds for every outcome). One
  VIOLATED verdict is caused by it and is marked a prover limitation
  (`rule_own_accounts_process_slash_vault_assets`). No rule is a reachability probe.
* **Accounts.** A handler-level rule passes the handler exactly the accounts it takes, built by the
  shared `crate::certora_handler_accounts!` (8 for the plain deposits and the redemption, 9 for the
  fee deposits, 6 for the slash, 2 for the reward), each a `cvlr_solana::cvlr_new_account_info()`:
  the account model of `cvlr_deserialize_nondet_accounts`, which is 16 of the same. Keys, owners,
  flags, lamports, data and data lengths are arbitrary; accounts occupy disjoint memory and their
  keys may coincide. The handlers take their accounts with `next_account_info` and never look at
  the rest of the slice, so a call with further trailing accounts behaves the same (read from the
  code, not proved). The validation rules (`..._context_load`) use the 16 accounts.
* **"The same account twice" is equal keys only.** Two positions never share data, so an effect
  that needs one account's bytes to be seen through another position is not modelled. The one
  consequence equal keys do have, a transfer that moves nothing, is modelled and is what three of
  the failures are. I went through the equal-key pairs as the round-1 judge did: the only pair
  where the runtime would behave differently and neither the program nor the Token program refuses
  the call is fee account == vault assets account in the two fee deposits (`partial`; see
  `recorded_assets_track_token_movement` below).
* **`mul_div_floor` / `mul_div_ceil`** are the program's own `math_certora` versions
  (`NativeInt::muldiv`). They agree with the native versions except on a zero divisor, where they
  return 0 and the native ones return `Err(MathOverflow)`. For a solvent vault a zero divisor
  arises only in `convert_shares_to_assets` on a vault with `shares == 0 < assets`; the rules that
  do not assume solvency also range over `assets == 0 < shares`, where `convert_assets_to_shares`
  divides by zero. In those states the verified build has successes the deployed build does not: a
  redemption of 0 shares, and a `process_deposit_with_fee_exact` that computes 0 shares and moves
  nothing. Those successes are no-ops and the VERIFIED verdicts cover them (the assertions hold
  over the larger success set). **No counterexample of J2 crosses a zero divisor**: each failing
  rule now logs the vault's recorded totals before the call, and in every one either
  `shares == assets` (the conversions divide nothing), or both totals are non-zero, or the handler
  divides nothing (`process_slash`, `process_update_reward`). The values are given per failure
  below.
* **What a rule on `load` proves about a handler.** Each handler's first statement is
  `<Context>::load(accounts)?` on the caller's slice, so a handler succeeds only if `load` does.
  A VERIFIED "a successful `load` implies C" therefore gives "a successful handler implies C" for
  every handler using that context. That link is read from the five handlers' first lines.
* **No base case anywhere (judge's Commentary 6).** No instruction creates a `Vault`, its mint or
  its token account. Every `invariant` property here, and the shared `vault_solvent`, is proved as
  preservation only: "if it held before a successful instruction, it holds after". Nothing is
  proved about how a vault is created.

## Assumptions, by kind

1. **A property's own hypothesis.** The invariant itself on the pre-state in the three `invariant`
   properties (the property text: "if it holds before ... it holds after"), and `vault_solvent` in
   `share_price_never_decreases` and `deposit_rounding_loss_bounded` (the property text: "for a
   solvent vault"; also the proved shared invariant).
2. **`reachable_state`** (`assume_pre_state!`), on the 15 handler-level rules the program fails
   outside the two properties of point 1 that already assume it: the proved shared invariant
   `vault_solvent` on the pre-state. What is behind it: the seven steps
   `rule_vault_solvent_process_{deposit,deposit_exact,deposit_with_fee,deposit_with_fee_exact,redeem_shares,update_reward,slash}`
   of `invariant_rules.rs`, VERIFIED on the current shared code in the orchestrator's job named at
   the top. Why here: so that the prover's counterexample starts from a state the invariant admits
   (round-1 judge, blocking item 5). It is on failing rules only: there it can only remove
   counterexamples, and each of these rules is still VIOLATED with it. The VERIFIED instances of
   the same properties are `any_state`: they assume nothing beyond point 1 and so hold from
   every state the types allow. For the seven `vault_account_owned_by_program` rules the vault in
   the counterexample is a forged account, which no induction over the program's instructions
   constrains; the assumption there only says "the violation exists even when the forged vault's
   totals look like a genuine vault's".
3. **One balance per key** (`assume_one_balance_per_key!`; a bare assumption), on the three
   `reachable_state` rules whose handler can transfer within one key
   (`rule_assets_backed_process_deposit`, `rule_assets_track_tokens_process_deposit`,
   `rule_assets_track_tokens_process_slash`): when the vault-assets position and the position at
   the other end of the transfer carry the same key, the two show the same token balance before
   the call. *What:* `balance(accounts[other]) == balance(accounts[1])` if the keys are equal. *Why
   the program cannot violate it:* on chain one key is one account with one data buffer; two
   positions with one key and two balances exist only in the model, where positions never share
   data. *What the rule no longer covers:* nothing that exists on chain. *Why it is there:* the
   barrier's funds check is on the source position's balance, and the rule reads the vault's
   balance at the vault position; without this assumption a counterexample could fund one and not
   the other (as J4's did in round 1). With it, each self-transfer counterexample has a vault
   balance that covers the amount (judge's blocking item 4). It reads the other position's balance
   only when the keys are equal, and it is on failing rules only.
4. **`distinct_keys`**, on the three companion rules (`..._distinct_accounts`): one assumption
   about the call, not about the state: the token account at the other end of the handler's
   transfer does not carry the vault assets account's key (`accounts[1].key != accounts[4].key`
   for `process_deposit`, `!= accounts[2].key` for `process_slash`). These rules say what holds
   for every other call; the strict rules beside them cover every call and fail.
5. **Implicit, by pruning:** the vault account holds at least 226 bytes (`vault_of`, as
   `VaultInfo::get`); an account whose balance or supply a rule reads holds at least 165 / 82
   bytes (as the token models the handler runs require); values read through the token accessors
   fit `u64`. From cvlr-solana's account model: lamports and `rent_epoch` fit `u64`, flags are
   0 or 1, `data_len <= 8 MiB`.

There is no owner, signer, key (other than point 4) or data-length assumption, and no lemma.

## Per property

### recorded_shares_equal_mint_supply (invariant) - 5 handler rules
Drives `crate::processor::process_{deposit,deposit_exact,deposit_with_fee,deposit_with_fee_exact,redeem_shares}`.
Pre: `vault.num_shares() == supply(shares-mint account)`; post: the same. The vault is read in
place with the shared `vault_of`. Logged before the call: recorded shares, recorded assets,
`fee_bps`, the supply, the amount.
* Assumption: the invariant on the pre-state (point 1). `process_deposit_with_fee_exact`, which
  fails, is `reachable_state` (point 2); the other four are `any_state`.
* "Its shares mint" is the account in the handler's shares-mint position (index 3, or 4 for the
  fee deposits). Each of these handlers requires that account's key to be `vault.shares_mint`
  (`rule_own_accounts_{deposit,deposit_with_fee,redeem_shares}_context_load`, VERIFIED).

### recorded_assets_backed_by_vault_token_account (invariant) - 7 handler rules + 1 companion
Drives all seven handlers. Pre: `vault.num_assets() <= amount(account 1)`; post: the same.
* Assumption: the invariant on the pre-state (point 1). `process_deposit`, which fails, is
  `reachable_state` with one balance per key (points 2, 3); the other six are `any_state`.
* Each rule except the reward's logs `transfer_within_one_key`.
* Companion `rule_assets_backed_process_deposit_distinct_accounts` (point 4): VERIFIED. So at
  `process_deposit` the invariant is preserved by every call whose user assets account does not
  carry the vault assets account's key.
* This predicate is **not** offered as a shared invariant: its step fails at `process_deposit`.

### recorded_assets_track_token_movement (safety) - 6 handler rules + 2 companions
Drives the six handlers the property names. Assertion:
`post_assets + pre_balance == pre_assets + post_balance` over `NativeInt` (the property's "change by
exactly the same amount", with the subtractions moved across; operands are `u64`s).
* No assumption in the three VERIFIED strict rules. The three failing ones are `reachable_state`
  (`process_deposit` and `process_slash` with one balance per key).
* Companions `rule_assets_track_tokens_process_deposit_distinct_accounts` and
  `rule_assets_track_tokens_process_slash_distinct_accounts` (point 4): VERIFIED.
* **Judge's Commentary 3.** `rule_assets_track_tokens_process_deposit_with_fee` is VERIFIED and does
  not cover a vault whose recorded fee account IS its assets account
  (`vault.fee_token_account == vault.vault_assets_account`). By the code the property is false
  there: the fee then arrives in the vault's token account, is not recorded, and is later booked as
  reward by `process_update_reward`. `DepositWithFeeContext` does not reject that configuration.
  The model cannot show it (two positions never share data). It is the vault creator's
  configuration, a trusted party. The same holds for `process_deposit_with_fee_exact`, whose rule
  fails for another reason.

### share_price_never_decreases (safety) - 6 handler rules + 6 accounting rules
Handler rules drive the six handlers the property names; accounting rules drive
`crate::operations::vault_{deposit_assets,deposit_assets_exact,deposit_assets_with_fee,deposit_assets_with_fee_exact,redeem_shares,update_reward}`
on a `Vault` allocated with `alloc_mut_ref_havoced` (arbitrary bytes, in place). Assertion:
`post_assets * pre_shares >= pre_assets * post_shares` over `NativeInt` (operands are `u64`s, so the
products are far below 2^256).
* Assumption: `vault_solvent` on the pre-state (point 1; the seven `rule_vault_solvent_process_*`
  steps).
* The handler rules are the property's rules: each ran with margin in J2 (between 1 and 320 solver
  seconds including the vacuity check, in a 24-minute job). The accounting rules stay beside them:
  they cost under 7 solver seconds each in J2 and their counterexample shows the arithmetic alone. What an
  accounting rule leaves out: the handler's validation and CPIs, and that the handler calls the
  function once on the vault account's bytes with the caller's amount. `vault_update_reward` gets
  an arbitrary `u64` where the handler passes the token balance (an over-approximation).
* **Judge's Commentary 4.** The two rules at `process_deposit_with_fee_exact` /
  `vault_deposit_assets_with_fee_exact` are VERIFIED because that function writes neither recorded
  total: the recorded price cannot move. The real backing of a share IS diluted there: shares are
  minted that the vault does not count, a holder of them may be unable to redeem at all
  (`Vault::burn_shares` underflows when the minted shares exceed the recorded ones), and the first
  redeemers are paid from assets that back the others. That is expected failure 1 below, not a
  verification (`partial`).

### deposit_rounding_loss_bounded (attack vector) - 4 accounting rules
Drives the four deposit accounting functions. After the deposit:
`redeemable + 1 >= assets_in`, where `assets_in = effect.assets_to_vault`,
`redeemable = vault.convert_shares_to_assets(effect.shares_to_user)` computed by the program's own
method on the vault as the deposit left it, and a failed conversion counts as 0. VERIFIED is
"the attack cannot occur": the depositor cannot lose more than the one atom the property text and
the README allow.
* Assumption: `vault_solvent` on the pre-state (point 1).
* **What the narrowing costs.** "The minted shares" and "the assets that entered the vault" are
  the function's `shares_to_user` and `assets_to_vault`, the amounts the handler hands to the mint
  and transfer CPIs, not the token amounts moved; validation and CPIs are outside the rules. The
  round-1 judge accepted this level for this property. Handler-level rules are under "Rules left
  out".
* **Judge's Commentary 4, again.** `vault_deposit_assets_with_fee_exact` does not write the vault,
  so its rule compares two evaluations of the same conversion on the same state. Its VERIFIED says
  the amounts the function returns are consistent; it says nothing about the books being right.

### no_assets_without_shares (invariant) - 7 handler rules + 6 accounting rules
Predicate (module-local, not a shared invariant): `num_shares() != 0 || num_assets() == 0`.
Writers of `Vault::shares` / `Vault::assets`, from the code: `mint_shares` + `add_token`
(`vault_deposit_assets`, `vault_deposit_assets_exact`, `vault_deposit_assets_with_fee`), `add_token`
(`vault_update_reward`), `burn_shares` + `del_token` (`vault_redeem_shares`), `del_token`
(`vault_process_slash`); `vault_deposit_assets_with_fee_exact` takes the vault mutably, writes
neither, and is stepped too.
* Each of the seven handlers has a step on the handler (the property's rules; 0 to 346 solver
  seconds each in J2); the six handlers that take an amount also have the step on their accounting
  function.
* Assumption: the predicate on the pre-state (point 1). No solvency assumption in the six VERIFIED
  handler steps or the accounting steps. `process_update_reward`, which fails, is
  `reachable_state` (point 2).
* The step at `process_deposit_with_fee_exact` holds because the function writes nothing (judge's
  Commentary 4).
* No base case (Commentary 6); and since one step fails, the predicate is not an invariant of the
  program.

### user_fund_movements_require_signer (safety) - 3 validation rules
Drives `crate::loaders::{DepositContext,DepositWithFeeContext,RedeemSharesContext}::load`.
`authority_is_signer` is read from the account in the authority position (index 5, 6, 5) before
`load`, and asserted after a successful `load`. No assumption.
* Covers the five handlers through their contexts (see "What a rule on `load` proves").
* Not checked: that the token CPI is made under that same account. The CPI functions are stubs
  and the stand-ins ignore the authority (`partial`).

### handlers_accept_only_the_vaults_own_accounts (safety) - 4 validation rules + 3 handler rules
Each named boolean compares, on the pre-state, the key of the account in a role's position with
the key the vault records (`vault.vault_assets_account`, `assets_mint`, `shares_mint`,
`fee_token_account`), or with `spl_token::id()` for the token program.
* `DepositContext::load`: vault assets, assets mint, shares mint, token program.
  `DepositWithFeeContext::load`: those and the fee account. `RedeemSharesContext::load`: as the
  deposit. A rule with several assertions is VERIFIED only if each holds; all three are. No
  assumption.
* `process_update_reward` (handler, `any_state`): vault assets. VERIFIED.
* `process_slash`: one rule per role. Token program on `SlashContext::load` (VERIFIED, no
  assumption); vault assets and assets mint on the handler (`reachable_state`), because the check
  is missing and the counterexample should be a whole successful instruction (both VIOLATED).
* `partial` (judge's blocking item 3): (a) for the five deposit / redeem handlers and the slash's
  token program the conditions are shown on `load`; (b) that `process_slash` takes the recorded
  vault assets account is not established; (c) that it takes the recorded mint is refuted.

### vault_account_owned_by_program (safety) - 7 handler rules
`vault_owner_is_program = (*accounts[0].owner == crate::ID)` read before the call and asserted
after a successful handler. `reachable_state` (point 2). The vault's recorded shares and assets
are logged before the call. All seven VIOLATED.

## Expected failures

Every counterexample below is J2's (the last full job), read with `certora-cvlr cex`. For each
handler-level one I checked that the trace contains the handler's CPI lines (`transferring assets
from user`, `minting shares`, `burning shares`, `transferring assets from vault`), i.e. that the
handler ran to its end and did not "succeed" from its validation (the round-1 false success).
`process_update_reward` makes no CPI that logs a line (it only reads a balance); its three
counterexamples show the handler, `UpdateRewardContext::load` and `validate` in the trace, and it
has no PDA check. None has an "Imprecision detected" line; every logged boolean is 0 or 1; none
crosses a zero divisor.

### 1. `process_deposit_with_fee_exact` does not update the vault's books (genuine issue)
Rules: `rule_shares_equal_mint_supply_process_deposit_with_fee_exact`,
`rule_assets_track_tokens_process_deposit_with_fee_exact`.
* Cause, in the code: `vault_deposit_assets_with_fee_exact` computes `shares_to_user`,
  `assets_to_vault` and the fee and returns; unlike the three other deposit functions it never
  calls `Vault::mint_shares` or `Vault::add_token`. The handler then transfers `assets_to_vault`
  and the fee and mints `shares_to_user`. Independent of the state.
* Counterexample (supply): recorded shares 13 = supply 13, recorded assets 14, `fee_bps` 127,
  amount 6: fee `floor(6*127/10000) = 0`, `floor(6*13/14) = 5` shares for `floor(5*14/13) = 5`
  assets. After: recorded shares 13, supply 18.
  Reached by: `process_deposit(13)` into an empty vault (13 / 13, supply 13); 1 asset token sent
  to the vault's token account and booked by `process_update_reward` (13 / 14); the deposit.
* Counterexample (assets): recorded 1261 / 1261, `fee_bps` 0, vault balance 2086, two different
  keys, amount 2^64 - 4585. After: recorded assets 1261, balance 2^64 - 2499 (grown by the whole
  amount). `shares == assets`, so no division. The solver chose an extreme amount (it needs a
  depositor holding that many tokens); any deposit that mints a share does the same, as the supply
  counterexample (amount 6) shows. Reached by: `process_deposit(1261)` into an empty vault, 825
  tokens sent to the vault's token account, the deposit.
* Who acts: any depositor. It signs as authority (checked) and passes the vault's recorded
  accounts (checked). No vault authority is involved and the Token program does only what the
  program asks.
* Consequence, from the code (judge's Commentary 4): shares exist that the vault does not count;
  the tokens paid for them are later booked as reward to the counted shares by the permissionless
  `process_update_reward`; a holder of the uncounted shares may be unable to redeem
  (`burn_shares` underflows when they exceed the recorded shares), and the first redeemers are
  paid from assets backing the others.
* `rule_assets_backed_process_deposit_with_fee_exact` is VERIFIED: tokens arrive and the recorded
  assets do not move, so "recorded assets do not exceed the balance" survives.

### 2. `process_deposit` accepts the vault's own token account as the depositor's (genuine issue: a guard the program lacks; exploitation needs more)
Rules: `rule_assets_backed_process_deposit`, `rule_assets_track_tokens_process_deposit`.
* **The program lacks its own guard (judge's Commentary 2).** `process_deposit_exact`,
  `process_deposit_with_fee`, `process_deposit_with_fee_exact` and `process_redeem_shares` reject
  equal keys for the vault assets account and the user's account (`require_ne!`,
  `VaultError::SelfTransfer`). In `process_deposit` the same guard is commented out.
* Counterexample (`assets_backed`): recorded 3 / 3, vault balance 3, the user-assets position
  carries the same key (`transfer_within_one_key = 1`) and shows the same 3, amount 1. After:
  recorded assets 4, balance 3. Reached by: `process_deposit(3)` into an empty vault, then the
  call.
* Counterexample (`assets_track_tokens`): recorded 0 / 0, vault balance 1 (same 1 at the other
  position), same key, amount 1. After: recorded assets 1, balance 1. Reached by: an empty vault
  whose token account was sent 1 token.
* In both, the vault's balance covers the amount (round 1's J4 counterexample, balance 0 and
  amount 1, did not).
* Who acts: the caller, with its own signer as authority; not an authority the vault records. It
  chooses the account list. The vault's books are credited and shares are minted to the caller's
  shares account while no token moves.
* **What an exploit additionally needs on chain (stated separately, as Commentary 2 asks).** The
  Token program makes two checks before it treats a transfer of an account to itself as a no-op
  (spl-token 4.0.3, `Processor::process_transfer`): (1) *authority*: this transfer goes OUT of the
  vault's token account and is authorised by the depositor's signer, so that signer must be the
  SPL owner or a delegate of the vault's token account. The program neither records nor checks
  who that is: no instruction creates the vault or its token account, and the comment of the
  stubbed transfer-out CPI names a PDA; with a PDA owner and no delegate the Token program refuses
  this call. (2) *funds*: the vault's token account must hold at least the amount. The model makes
  check (2) (`invariants/cpi.rs`) and not check (1); the request to add (1) was declined at the
  barrier because a counterexample would survive it (the prover would make the signer the SPL
  owner). So the finding is the missing guard; whether it can be exploited depends on who holds
  SPL authority over the vault's token account, which only the vault's creator decides.
* Scope: with the two keys different both rules hold
  (`rule_assets_backed_process_deposit_distinct_accounts`,
  `rule_assets_track_tokens_process_deposit_distinct_accounts`, VERIFIED in J2).
  `rule_shares_equal_mint_supply_process_deposit` is VERIFIED: the shares are minted and recorded.

### 3. `process_slash` accepts the vault's own token account as the destination (genuine issue, needs the trusted slash admin)
Rule: `rule_assets_track_tokens_process_slash`.
* Cause: `process_slash` has no equal-keys guard either.
* Counterexample: recorded shares 0, assets 1, vault balance 1 (same 1 at the destination
  position), same key, amount 1. After: recorded assets 0, balance 1. The vault's balance covers
  the amount. `process_slash` divides nothing. The counterexample's `fee_bps` is 2^64 - 2068, a
  field `process_slash` never reads and no instruction writes. The pre-state 0 shares / 1 asset is
  reached from an empty vault by 1 token sent to its token account and `process_update_reward`
  (failure 6).
* Who acts: the signer must be the vault's recorded `slash_admin` (`SlashContext::validate` checks
  the key, `Signer` the signature); it chooses the destination. On chain the transfer is made
  under the vault's own authority and the Token program accepts a funded self-transfer as a no-op:
  no external program has to misbehave. A recorded, trusted authority is required.
* Consequence, from the code: the books understate the tokens until anyone calls
  `process_update_reward`, which books the difference back as reward.
* Scope: with different keys the rule holds
  (`rule_assets_track_tokens_process_slash_distinct_accounts`, VERIFIED in J2).
  `rule_assets_backed_process_slash` is VERIFIED.

### 4. The exact deposit lowers the share price (genuine issue)
Rules: `rule_share_price_never_decreases_process_deposit_exact` (handler),
`rule_share_price_never_decreases_vault_deposit_assets_exact` (accounting function).
* Cause: `vault_deposit_assets_exact` mints `q = floor(amount * shares / assets)` shares and takes
  `floor(q * assets / shares)` assets: rounded down, in the depositor's favour, so the depositor
  pays up to (but less than) one atom less than `q` shares are worth, and the difference comes out
  of every existing share. (`Vault::convert_shares_to_assets_ceil` exists and is unused.)
* Counterexample, handler: shares 2, assets 3 (solvent), `process_deposit_exact(2)`: 1 share for 1
  asset; after 3 / 4; `4 * 2 = 8 < 3 * 3 = 9`. Reached by: `process_deposit(2)` into an empty
  vault; 1 asset token sent to the vault's token account and booked by `process_update_reward`
  (2 / 3); `process_deposit_exact(2)`.
* Counterexample, accounting function: shares 8, assets 12, amount 14: 9 shares for 13 assets;
  after 17 / 25; `25 * 8 = 200 < 12 * 17 = 204`.
* Who acts: any depositor, signing its own deposit; no authority.
* **Judge's Commentary 5.** This is the other side of the README's mitigation for the inflation
  attack (failure 5): the exact deposit protects the depositor by rounding the assets it takes
  down, and that rounding is what dilutes the existing holders.

### 5. Rounding loss on the two non-exact deposits: the inflation attack the README documents (genuine issue, documented)
Rules: `rule_deposit_rounding_loss_bounded_vault_deposit_assets`,
`rule_deposit_rounding_loss_bounded_vault_deposit_assets_with_fee`.
* Cause: both add the whole (net) amount and mint `floor(amount * shares / assets)` shares.
* Counterexamples: shares 8, assets 13, amount 3: 1 share for 3 assets, vault 9 / 16, the share
  redeems for 1: loss 2. Shares 2, assets 9, `fee_bps` 1250, amount 8: fee 1, 7 assets in, 1 share,
  vault 3 / 16, redeems for 5: loss 2.
* Reachability: a first deposit of 8 (or 2), then 5 (or 7) asset tokens sent to the vault's token
  account and booked by the permissionless `process_update_reward`, then the victim's deposit.
  The guards above the accounting function (`DepositContext` / `DepositWithFeeContext`, the
  `SelfTransfer` check of the fee deposit) admit these calls; the handler-level rules failed the
  same way in J1 ("Rules left out").
* Who acts: the attacker needs no authority (a deposit, a token transfer, a call anyone can make);
  the victim signs its own deposit.
* **Judge's Commentary 5.** The README describes this attack and offers the exact deposit as its
  mitigation; the two exact-deposit rules are VERIFIED (the loss there is within the atom).

### 6. A reward booked on a vault without shares (genuine issue)
Rule: `rule_no_assets_without_shares_process_update_reward`.
* Cause: `vault_update_reward` sets the recorded assets to the token balance whatever the shares.
* Counterexample: shares 0, assets 0, vault balance 2^64 - 1. After: shares 0, assets 2^64 - 1.
  Any positive balance does it.
* Reachability: a vault before its first deposit, or after its last redemption (0 / 0, solvent).
* Who acts: anyone. The tokens arrive by a plain token transfer, which needs no instruction of
  this program; `process_update_reward` has no signer.
* Consequence, from the code: with `shares == 0 < assets`, `convert_assets_to_shares` gives 0 and
  `Vault::mint_shares` refuses 0, so `process_deposit`, `process_deposit_exact` and
  `process_deposit_with_fee` cannot succeed. (`process_deposit_with_fee_exact` divides by the zero
  shares: the deployed build returns `MathOverflow`; the verified build returns 0 and succeeds
  moving nothing.) Only the slash admin can undo it, by slashing the recorded assets out. Zero
  shares is the property's subject, not a degenerate point.

### 7. `process_slash` does not check the assets mint (genuine issue: a comparison the program lacks; harm needs more)
Rule: `rule_own_accounts_process_slash_assets_mint`.
* Cause: `SlashContext::validate` checks the slash admin and the vault assets PDA and nothing
  about `assets_mint`; every other context that takes the mint compares it with `vault.assets_mint`.
* Counterexample: `assets_mint_is_recorded = 0`, recorded shares 2, assets 7016,
  `process_slash(1)` succeeds; the trace reaches `transferring assets from vault`.
* Who acts: the recorded `slash_admin` must sign; it chooses the mint account. What a wrong mint
  does on chain depends on the CPI the stub stands for: a plain Token `Transfer` ignores the mint,
  a `TransferChecked` refuses one that is not the source account's. The caller is a trusted party.

### 8. `process_slash`'s vault assets account against the recorded key (prover limitation)
Rule: `rule_own_accounts_process_slash_vault_assets`.
* Counterexample: `vault_assets_is_recorded = 0`, recorded 0 / 0, `process_slash(0)` succeeds; the
  trace reaches `transferring assets from vault`, so this is a run through the whole handler (the
  round-1 counterexample had no transfer line and was the false success of the old summary).
* Cause of the verdict: `SlashContext::validate` has no comparison of the account's key with
  `vault.vault_assets_account`; it only runs `VaultAssetsAccount::check_vault`, which compares the
  key with the address `create_vault_assets_account_address` derives. That derivation is the
  stand-in of `invariants/pda.rs`: an arbitrary well-formed address per call. The counterexample's
  account is accepted against an address the stand-in chose, so the verdict rests on the stand-in
  and is not presented as a finding.
* What stays true from the code: the slash context relies on "the recorded key is the PDA of the
  recorded bump", a fact fixed when the vault is created, which no instruction of the program
  establishes or checks. On chain the accepted account is the PDA of (`VAULT_ASSETS`, vault key,
  recorded bump); it differs from the recorded key only in a vault created with a recorded key
  that is not that PDA.
* What stays unproved: that `process_slash` takes the recorded account (`partial`). The rule is
  kept strict. A deterministic derivation was requested in round 1 and declined for this run.

### 9. No handler checks that the vault account is owned by the program (genuine issue: the program's own check is missing; on chain the runtime stops the calls that write)
Rules: the seven `rule_vault_owned_by_program_process_*`.
* Cause: `VaultInfo::try_from`, the validation every context's `load` starts with, only runs
  `Vault::validate` (`assets_mint != shares_mint`). The source has the comment
  `// owned by vault program` and no check. The check is the program's own to make.
* Counterexamples (J2), each with `vault_owner_is_program = 0` and, for the six handlers that make
  one, the handler's CPI lines in the trace:

  | handler | forged vault (shares / assets) | call | divides by zero? |
  |---|---|---|---|
  | `process_deposit` | 6 / 7 | amount 3 | no (divisor 7) |
  | `process_deposit_exact` | 0 / 0 | amount 1 | no (`shares == assets`) |
  | `process_deposit_with_fee` | 6 / 7 | amount 5000 | no (divisors 10000, 7) |
  | `process_deposit_with_fee_exact` | 7 / 21 | amount 3 | no (divisors 21, 7) |
  | `process_redeem_shares` | 0 / 0 | amount 0 | no (`shares == assets`); the success exists in the deployed build too |
  | `process_update_reward` | 2^64 - 1 / 2^64 - 1 | no reward to book | no division |
  | `process_slash` | 7124 / 2^64 - 8417 | amount 0 | no division |

* Who acts: any caller, passing an account it created and filled as the vault (its own
  `slash_admin`, any totals, any recorded addresses, which then make its other accounts pass
  validation). It signs only as its own authority.
* **What the runtime does, per handler (judge's Commentary 2).** The model has no runtime write
  rule. On chain the runtime refuses an instruction in which a program changes the data of an
  account it does not own.
  * `process_deposit`, `process_deposit_exact`, `process_deposit_with_fee`: every success writes
    `shares` and `assets` (both amounts are guarded `> 0`), so every such call on a forged vault
    fails as a whole. For these three the guarantee holds on chain through the runtime, not
    through the program.
  * `process_deposit_with_fee_exact`: never writes the vault. The runtime does not stop it.
  * `process_redeem_shares`, `process_slash`, `process_update_reward`: a call that changes
    `shares` or `assets` is stopped by the runtime; a call that changes nothing (a redemption or a
    slash of 0, a reward call with no reward: exactly the three J2 counterexamples) is not.
  * What a non-writing call can move depends on the accounts the forged vault names and on the
    authority the stubbed CPIs sign with (the signer seeds), which the shipped source does not
    contain.

## Rebuttals to the round-1 judge

None. Every blocking item and every "for round 2" item was taken as given:

| item | what was done |
|---|---|
| 1. Re-derive the two slash markings | Both rules are still VIOLATED in J2; both counterexamples reach `transferring assets from vault`; `reason` and `pre_state` are written from them; the first names `invariants/pda.rs`. The same trace check was applied to all 16 handler-level counterexamples (the three through `process_update_reward`, which makes no CPI that logs a line, show the handler and its validation in the trace). |
| 2. Bring back the removed rules | The three `..._distinct_accounts` companions are in the module, mapped, VERIFIED. The six `rule_share_price_never_decreases_process_*` and six `rule_no_assets_without_shares_process_*` handler rules were timed in J1, are in the module, are the properties' rules, and all have a verdict in J2. The accounting rules stay beside them. |
| 3. `partial` for `handlers_accept_only_the_vaults_own_accounts` | Added, parts (a), (b) and the refuted (c). |
| 4. Two conditions in the `process_deposit` self-transfer markings | Authority and funds are both stated; both counterexamples have a vault balance covering the amount. |
| 5. Readable and reachable counterexamples | The token macros log `num_shares`, `num_assets`, `fee_bps`; `handler_implies!` logs `num_shares`, `num_assets`; every failing handler-level rule assumes the proved `vault_solvent` (`reachable_state`); the verified instances do not; every marking quotes J2. |
| 6. Housekeeping | The local `handler_accounts!` is gone, the shared `crate::certora_handler_accounts!` is used; the module doc and this file no longer mention a 25-minute cap and describe the PDA derivation as the stand-in of `invariants/pda.rs`. |
| Commentary 1 to 6 | Carried: 1 under "What the verdicts rest on"; 2 under failures 2 and 9; 3 under `recorded_assets_track_token_movement`; 4 under `share_price_never_decreases`, `deposit_rounding_loss_bounded`, `no_assets_without_shares` and failure 1; 5 under failures 4 and 5; 6 under "What the verdicts rest on". |

Two things go beyond what the judge asked, and are stated so they can be reviewed: the bare
assumption "one balance per key" on three failing rules (assumption 3 above), and the wording
`any_state` / `reachable_state` / `every_call` / `distinct_keys` as macro arguments, so that each
rule instantiation says what it assumes.

## Rules left out

* `rule_deposit_rounding_loss_bounded_process_deposit` and
  `rule_deposit_rounding_loss_bounded_process_deposit_with_fee` (handler level; minted shares = growth
  of the mint supply, assets in = growth of the vault balance). They came back in round 2 and ran in
  J1: both **VIOLATED** (`process_deposit`: vault 15 / 2^62, a deposit of about 7.5e17 mints 2 shares
  that redeem for about 6.3e17; `process_deposit_with_fee`: vault 4 / 0x400000059, `fee_bps` 8, 4
  shares minted for 0x40000005c assets, redeemable 0x40000005a: loss 2).
  Why they are not in the module: J1, with 32 rules, took 47 minutes, and the 37 rules of the module
  that were not in J1 all ran inside round 1's 52-rule full run, which took 11 minutes; a full run
  of all 69 had no margin under the 60-minute limit. The round-1 judge's item 2 directs what to do
  then ("drop the slowest handler-level rule and say which"), and its point 4 does not require
  these two (the accounting level is accepted for this property). Measured, solver seconds of each
  rule's own check in J1: `rule_deposit_rounding_loss_bounded_process_deposit_with_fee` 2114 (48
  splits), `rule_no_assets_without_shares_process_deposit_with_fee` 1444 (35),
  `rule_deposit_rounding_loss_bounded_process_deposit` 1368 (27),
  `rule_share_price_never_decreases_process_deposit_with_fee` 1332 (35). So in J1 the two
  rounding-loss rules were the slowest and the third slowest. The module's comment calls them "the
  slowest rules of the module"; that is exact only for the one small job that ran them beside the
  share-price rules (round 1's J6: 793 and 312 solver seconds against at most 188 for any other
  rule with a verdict), and the comment was not corrected because the module must stay the source
  J2 ran. I chose them, and not the two required rules that were as slow
  in J1, because the required ones are fast when the rounding-loss rules are not in the job: in J2
  they took 346 and 245 solver seconds including their vacuity checks, and the full run took 24
  minutes. Their source is in J1's archive
  (`.certora_internal/b7eecc117c8a41ccb9f4843e45e5e838.zip`, module sha256
  `3d424572e10af800f15bbe4bc1f50f6a1e350433db80996b2d1fc3c7cdfa4281`). They count for nothing in
  `status.json` beyond the mention in `partial`.
* `rule_deposit_rounding_loss_bounded_process_deposit_exact` and `..._process_deposit_with_fee_exact`
  (handler level): TIMEOUT once, in round 1's J6 (ad522aec0adb45acb5ac907334267abc). The lever chosen
  after that first timeout was the rule on the accounting function, which the module has (both
  VERIFIED). Not tried again in round 2; the judge accepted the gap.

## Timeouts

None in round 2: no rule timed out in J1 or J2.

## Summaries

None. No `programs/vault/src/certora/summaries/protocol.txt` was written.

## Functions the prover treated as external

Printed by `wait` for J1 and J2:
`alloc::rc::Rc<T,A>::drop_slow_0`, `alloc::rc::Rc<T,A>::drop_slow_1`,
`core::ptr::drop_in_place<certora_vault::loaders::utils::Signer>`,
`core::ptr::drop_in_place<solana_program::account_info::AccountInfo>`.
All four are destructors of the `AccountInfo` clones the handlers' context structs hold. An
external call returns an arbitrary value and writes nothing, so the `Rc` counts are not decremented
in the model. No rule reads an `Rc` count and none of these functions writes account data. The
`RefMut<Vault>` a handler takes is released by code the prover analyzed: the handler-level rules
that read the vault after the call re-borrow it there, and the VERIFIED ones passed their vacuity
check, which a borrow still held would have failed.

`alloc_mut_ref_havoced` (accounting rules) calls `memhavoc_c`, which cvlr-nondet's documentation
says the prover does not model; the vault's bytes are arbitrary because the allocation is fresh.
The counterexamples of those rules show unconstrained field values, and the VERIFIED ones passed
their vacuity checks.

## Jobs (round 2)

| # | kind | rules | outcome | min |
|---|---|---|---|---|
| J1 | `--rule`: the new handler-level rules (3 companions, 6 share-price, 6 + 1 no-assets-without-shares, 2 rounding-loss) and the 14 changed failing rules | 32 | 14 VERIFIED, 18 VIOLATED, no TIMEOUT | 47 |
| **J2** | **full run of the module handed over** | **67** | **48 VERIFIED, 19 VIOLATED, no TIMEOUT** | **24** |

Links:
* J1 https://prover.certora.com/output/60724/b7eecc117c8a41ccb9f4843e45e5e838?anonymousKey=1e13c94f3864f558976f072b2b7c6dcc901a93b7
* J2 https://prover.certora.com/output/60724/2783f67a93a24978a37be91c198be211?anonymousKey=3b32e094c551799a90abf74901eab8a8c2b6e412
* `vault_solvent` re-run by the orchestrator (read, not mine):
  https://prover.certora.com/output/60724/2c3643c9803e46768de08f42feabb304?anonymousKey=ec9f6a78fba2b43e59f5e51854a40152f5ebd35f

Used in round 2: **2 jobs of 8, 71 prover minutes of 480** (`prover-cli --budget` shows the unit at
10 jobs and 200 minutes over both rounds; round 1 was 8 jobs and 129 minutes). One full run. No
`--unsat-core` job was needed: no rule was SANITY_FAILED in either job.

J1 against J2 on the 30 rules they share: the same verdict for every rule. The module changed
between them only by the removal of the two handler-level rounding-loss rules and the comments
that describe them.

Timing notes for whoever runs this module again (J2, solver seconds including the vacuity check):
the slowest rules were `rule_assets_track_tokens_process_redeem_shares` (1292),
`rule_assets_backed_process_redeem_shares` (1154), `rule_assets_track_tokens_process_deposit_exact`
(1042), `rule_assets_track_tokens_process_deposit_with_fee` (988). Solver time on these handlers
depends heavily on what else runs in the job: `rule_no_assets_without_shares_process_deposit_with_fee`
took 1768 seconds in J1, beside the two rounding-loss rules, and 346 in J2 without them.

## Requests for the barrier

None that block this module. For the report (Phase 7), not requests:

1. `recorded_assets_track_token_movement` at the two fee deposits is unverifiable in this account
   model for a vault whose recorded fee account is its assets account, and by the code the
   property is false there (judge's Commentary 3). Only a model in which two positions with one
   key share data could show it.
2. The two declined requests of round 1 (an authority check in the token stand-ins; a
   deterministic PDA derivation) are not repeated. Their consequences are stated where they bite:
   failure 2 (what the self-transfer needs on chain) and failure 8 (the unestablished part).
3. `vault_solvent` is assumed on failing rules whose vault may be a forged account (failure 9).
   That is harmless for a failing rule, but the report should not read it as "the invariant
   constrains forged vaults": it does not.


## Orchestrator note (barrier after round 2)

After this module's round-2 full run (https://prover.certora.com/output/60724/2783f67a93a24978a37be91c198be211?anonymousKey=3b32e094c551799a90abf74901eab8a8c2b6e412) and its judge's ACCEPT, the barrier changed one shared
file: `invariants/pda.rs` now returns only `Ok(arbitrary address)` (see its header and the last
entry of `certora/analysis/source_edits.json`). The module itself is unchanged. It was re-run in
full against the new shared code:

https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9

FINISHED; every rule has the same verdict as in the round-2 full run (compared rule by rule:
67 rules, no difference). `status.json` records this job as `last_full_job`. Where the
text above says a witness or a check "crosses the PDA stand-in", read the stand-in as it is now:
it returns an arbitrary address and never fails.
