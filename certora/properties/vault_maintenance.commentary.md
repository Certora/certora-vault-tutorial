# vault_maintenance: commentary (round 3, final)

Module: `programs/vault/src/certora/specs/vault_maintenance.rs`
sha256 of the module as handed over and as checked by the last full job:
`800960cfe2520f95c13dac42c53d86c037fbbdbde69543a231a9f3e13c893c12`
(binary of that job: `.certora_internal/26_12_22_04_10_51_7678094c45/certora_vault.so`, sha256
`a445cfaabb2f2f56a5863d5d480e6ecd5a5bb50d56ab89dcb18e647d1983c1a5`).
Built with `--features certora,certora_unit_vault_maintenance`, cvlr 0.6.4 / cvlr-solana 0.4.7.
Settings: `loop_iter` 2, `optimistic_loop` off, `rule_sanity: basic`, job limit 3600 s (read from the
last job's `run.conf`). No summary file was written
(`programs/vault/src/certora/summaries/vault_maintenance.txt` does not exist).

## Read this first

1. **`vault_solvent` re-run: FINISHED, all seven steps VERIFIED.** The orchestrator's re-run of the
   shared invariant on the round-3 shared code,
   https://prover.certora.com/output/60724/5347e7b11e7f4b5a9689d2b68e13b614?anonymousKey=3a00539623345cb8cfcf5c1dbc9519b8bb5ae874 ,
   read with `wait --for 1` at hand-over (04:31 UTC on 2026-12-22; two earlier reads, at 04:26 and
   04:28, printed `RUNNING`): `rule_vault_solvent_process_deposit`, `_process_deposit_exact`,
   `_process_deposit_with_fee`, `_process_deposit_with_fee_exact`, `_process_redeem_shares`,
   `_process_slash`, `_process_update_reward`, each VERIFIED. One rule of this module assumes
   `vault_solvent`: `rule_jit_deposit_cannot_capture_reward_accounting` (VIOLATED, a finding; no
   VERIFIED verdict of this module rests on the invariant).
2. **Outcome V of the round-2 judge's plan.** Step 1 (module unchanged, sha256 `6f53f188...`, one
   `--rule` job on the three strict slash rules and the witness): all four VERIFIED, none
   SANITY_FAILED, the witness reached. Step 2 was carried out as prescribed for that outcome: the
   two weaker companion rules, both `prover limitation` markings and the `partial` entry of
   `slash_removes_exactly_the_amount` are deleted; the fifteen remaining rule bodies are verbatim
   (compared mechanically against the round-2 module); comments and texts were edited as T1-T4 and
   notes A-D say.
3. **The last full job gives every rule a verdict** (15 rules, no TIMEOUT, no SANITY_FAILED):
   13 VERIFIED, 2 VIOLATED. The two VIOLATED rules are the two expected failures, both
   `genuine issue` (the just-in-time deposit). There is no `prover limitation` entry any more.
4. **Nothing went differently from the judge's plan.** The rules through `process_deposit` kept
   their verdicts on the new stand-in (`rule_jit_reward_booked_after_deposit_was_held_before_it`
   VERIFIED, the reachability rule reached), so both `genuine issue` markings keep their link to the
   deposit. The three-handler sequence rule was not attempted again.
5. **The model's false success of a handler that calls `check_vault` is gone** (history and what it
   means for earlier verdicts of other components: section "History" below).

## Result (last full job, round-3 job 2)

https://prover.certora.com/output/60724/b978442bd04946f0ae90e7d27ea2327a?anonymousKey=79e74456fb5ec387d5019ac8d93f40f248a1963e

| property | rule | drives | status | reading |
|---|---|---|---|---|
| update_reward_books_the_vault_balance | `rule_update_reward_assets_equal_vault_assets_account_balance` | `crate::processor::process_update_reward` | VERIFIED | |
| | `rule_update_reward_assets_not_lower` | `crate::processor::process_update_reward` | VERIFIED | |
| | `rule_update_reward_shares_unchanged` | `crate::processor::process_update_reward` | VERIFIED | |
| reward_not_capturable_by_just_in_time_deposit | `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` | `crate::processor::process_redeem_shares` | VIOLATED | expected failure, **genuine issue** |
| | `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` | `crate::processor::process_deposit`, `crate::processor::process_update_reward` | VERIFIED | `satisfy` rule: VERIFIED means reached |
| | `rule_jit_reward_booked_after_deposit_was_held_before_it` | `crate::processor::process_deposit`, `crate::processor::process_update_reward` | VERIFIED | |
| | `rule_jit_deposit_cannot_capture_reward_accounting` | `crate::operations::vault_deposit_assets`, `crate::operations::vault_update_reward`, `crate::operations::vault_redeem_shares` | VIOLATED | expected failure, **genuine issue**; accounting functions, not the handlers |
| slash_only_by_slash_admin | `rule_slash_authority_is_signer` | `crate::processor::process_slash` | VERIFIED | |
| | `rule_slash_authority_is_slash_admin` | `crate::processor::process_slash` | VERIFIED | |
| slash_removes_exactly_the_amount | `rule_slash_assets_decrease_by_amount` | `crate::processor::process_slash` | VERIFIED | the property's first conjunct, as stated |
| | `rule_slash_shares_unchanged` | `crate::processor::process_slash` | VERIFIED | the second conjunct, as stated |
| | `rule_slash_destination_receives_amount` | `crate::processor::process_slash` | VERIFIED | the third conjunct, as stated |
| | `rule_slash_can_book_and_pay_a_nonzero_amount` | `crate::processor::process_slash` | VERIFIED | `satisfy` rule: VERIFIED means reached |
| | `rule_slash_accounting_assets_decrease_by_amount` | `crate::operations::vault_process_slash` | VERIFIED | supporting rule; accounting function, not the handler |
| | `rule_slash_accounting_transfers_exactly_amount` | `crate::operations::vault_process_slash` | VERIFIED | supporting rule; accounting function, not the handler |

Every rule calls the program's own function. The module defines no function of its own: no helper,
no stand-in, no `Nondet`/`CvlrLog` impl.

## What every handler-level verdict rests on

* **Shape.** Exactly the accounts the handler takes, on the heap, from
  `crate::certora_handler_accounts!(<handler>)` (`invariants/support.rs`): one
  `cvlr_solana::cvlr_new_account_info()` per position (2 for `process_update_reward`, 6 for
  `process_slash`, 8 for `process_deposit` and `process_redeem_shares`), disjoint memory, keys may
  coincide. The vault is read in place with `invariants::support::vault_of`, the handler is called
  and `.unwrap()`ed, the post-state is read the same way, `core::mem::forget(account_array)` is the
  last line. Success implies: in the verified build the program's `require*!` guards panic
  (`utils/guards.rs` under `certora`), and a path that panics or returns `Err` is pruned.
* **The verified build is not the shipped binary in three places.**
  1. The token functions of `processor/spl_token_utils.rs` are empty stubs in the shipped source
     (`spl_token_account_amount` returns `Ok(0)`, the transfers, mint and burn return `Ok(())` and
     move nothing); under `certora` each is replaced (`cvlr::mock_fn`) by its stand-in in
     `invariants/cpi.rs`, built on the cvlr-solana 0.4.7 token models. Every verdict about a token
     balance is about the build with those stand-ins. The models perform none of the Token
     program's checks (owner, authority, signer, mint match), treat a transfer between equal keys as
     a no-op, and drop executions with an insufficient source balance; the two transfer stand-ins
     assume the source covers the amount also for equal keys.
  2. The two PDA derivations (`crate::state::create_vault_assets_account_address`,
     `create_vault_shares_mint_address`) are replaced (`cvlr::mock_fn`, `invariants/pda.rs`; the
     `state.rs` and `invariants/pda.rs` entries of `certora/analysis/source_edits.json`) by a
     stand-in that returns `Ok` of an arbitrary address, independent of its arguments and of every
     other call. A derivation that fails is not an execution of the verified build: in the program
     it makes the handler return `Err`, and that path is pruned like any failing `require*!`. Cost:
     the PDA checks of `SlashContext`/`DepositContext` accept or refuse ANY account (the key
     comparison after the derivation decides), so no rule rests on which address is derived, and a
     reachability witness through `check_vault` is a success for some derived address, not shown
     for the canonical one; a rule "a failed derivation returns `Err`" could not be stated (this
     module has none).
  3. `mul_div_floor`/`mul_div_ceil` are the program's `math_certora` versions
     (`NativeInt::muldiv`), which return 0 on a zero divisor where the native code returns
     `Err(MathOverflow)`. No verdict of this module goes through a zero divisor (said per rule
     below).
* **Implicit, by pruning:** the vault account's data is at least `size_of::<Vault>()` bytes (the
  rule's read panics otherwise, as `VaultInfo::get` does); a token account a rule reads is at least
  165 bytes (the accessor panics otherwise, as the stand-in's own read does). No `data_len()`, key,
  owner or flag is assumed.
* **Sums in assertions are over `NativeInt`.** The workspace builds with `overflow-checks = true`, so
  a `u64` sum or difference in a rule would panic and prune exactly the executions an "exactly
  `amount`" assertion must see. Every operand is a `u64` converted with `NativeInt::from`, so no
  intermediate comes near `2^256`.
* **Model limit:** two account positions that hold the same key share no data in the model. It
  matters to no assertion here (the rules that distinguish "the destination" or "the depositor's
  account" from the vault assets account compare keys, as the stand-ins and the program's
  `SelfTransfer` guard do), but "account 1" and "account 2" should not be read as distinct accounts
  whenever only their positions differ.
* **Beside every VERIFIED verdict through `process_slash` and `process_deposit` (judge's
  Commentary C):** the PDA check accepts any account under the stand-in, and a failed derivation is
  pruned like any failing check. So "the vault assets account" in the slash rules is account 1 AS
  PASSED, and "the vault" is account 0 as passed. What that leaves open is carried by `protocol`'s
  rules. Their statuses are the same in its accepted round-2 hand-over (job
  https://prover.certora.com/output/60724/2783f67a93a24978a37be91c198be211?anonymousKey=3b32e094c551799a90abf74901eab8a8c2b6e412 )
  and in `protocol.status.json` as it stands at this hand-over, after the orchestrator's re-run of
  the unchanged module on the round-3 `pda.rs` (job
  https://prover.certora.com/output/60724/f33a19f5b5854c64aa42040b378eb7b8?anonymousKey=ffbfa8c4975853be161683b939b9fa44ea5ddce9 ;
  I read the status file, not the job):
  `rule_vault_owned_by_program_process_slash` VIOLATED (genuine issue: no handler compares the
  vault account's owner with the program id), `rule_own_accounts_process_slash_vault_assets`
  VIOLATED (prover limitation: unprovable under the PDA stand-in, not shown to be a defect),
  `rule_assets_track_tokens_process_slash` VIOLATED (genuine issue: a destination equal to the
  vault assets account).

## History: the false success of a handler that calls `check_vault` (judge's Commentary D)

It no longer exists in the verified build. It is recorded once, because verdicts of earlier rounds,
of this and of other components, were produced with it.

**What rounds 1 and 2 found.** `VaultAssetsAccount::check_vault` and `VaultSharesMint::check_vault`
do `let expected_pk = create_vault_..._address(vault_pk, vault)?;`. Round 1: the setup's summary of
`Pubkey::create_program_address` returned a result with arbitrary discriminant and error bytes, and
the handler could read as succeeding from its validation having done nothing (job
`1ab647a8a1604d3c94d850842570aad2`). The barrier after round 1 replaced the derivations by a
stand-in returning `Ok(arbitrary address)` or the well-formed `Err(PubkeyError::InvalidSeeds)`.
Round 2 showed the false success survived: when the stand-in returned `Err`, the `?` converted the
`PubkeyError` to a `ProgramError` through a compiled lookup (error byte, shifted, indexing a
three-entry table in `.rodata`: `MaxSeedLengthExceeded`, `InvalidSeeds`, `IllegalOwner`), and the
value the prover gave that load could be the bit pattern of `Ok(())`. `process_slash` returned out
of `SlashContext::validate`, having slashed nothing, and `.unwrap()` took it for a success. Which
of the two loads the prover left unconstrained (the error byte read back from the stack, or the
table) was never separated. In the program that path returns `Err(ProgramError::InvalidSeeds)`.

**Evidence (round 2).** Counterexamples of `rule_slash_assets_decrease_by_amount` and
`rule_slash_destination_receives_amount` in round-2 jobs 1 and 5: trace `process_slash` →
`SlashContext::load` → `SlashContext::validate` → `CVT_nondet_u64: '0'` (the stand-in's `Err`
branch), no "transferring assets from vault" line, `amount` 1, recorded assets 227 → 227 (job 1:
23813 → 23813), destination 9083 → 9083 (job 1: 7977 → 7977). A diagnostic of round-2 job 3
(`probe_pda_derivation_error_reads_as_error`: a function that can only return through `?` on a
failed derivation, asserted to return `Err`) was VIOLATED with `reads_as_error: '0'`. The
disassembly (`SlashContext::validate` 0x52a0-0x5310 in the job-5 binary) was checked by the round-2
judge.

**Which handlers it affected:** those whose context calls `check_vault`: `process_slash`,
`process_deposit`, `process_deposit_exact`. Not `process_update_reward`, not
`process_redeem_shares`.

**What it means for verdicts recorded before the round-2 barrier.** The false success changed no
account. It was an over-approximation, so it could not make a VERIFIED assertion wrong. But (a) a
rule of the form "a success moved exactly X" through one of those handlers could be VIOLATED by it
alone; (b) the vacuity check of a VERIFIED rule through one of those handlers could be met by that
no-op alone, so the verdict was no evidence that the real success path was reachable; (c) a probe
`cvlr_satisfy!(result.is_ok())` through one of them could be reached by it.

**How it was removed, and that it is gone.** At the barrier after round 2 the failing branch of the
stand-in was removed (`invariants/pda.rs` returns only `Ok(arbitrary address)`; my round-2 request
1, endorsed by the round-2 judge). The conversion code is then unreachable. The round-3 runs show
it gone: on the unchanged round-2 module, `rule_slash_assets_decrease_by_amount` and
`rule_slash_destination_receives_amount`, VIOLATED in round-2 jobs 1 and 5, are VERIFIED (round-3
job 1), and again in the last full job.

## Property `update_reward_books_the_vault_balance`

Three rules, one per conjunct, all on `crate::processor::process_update_reward` (accounts: 0 vault,
1 vault assets account), bodies verbatim since round 2 (judged for good). **No assumption.**

* `rule_update_reward_assets_equal_vault_assets_account_balance`: after a successful call, the
  vault's `num_assets()` equals `spl_token_account_get_amount(&accounts[1])` read after the call.
  The balance before the call is logged too. `UpdateRewardContext::validate` requires account 1's
  key to be the vault's recorded `vault_assets_account`; the handler checks nothing else about that
  account (not its owner program, not its mint), and the rule assumes nothing about it either.
* `rule_update_reward_assets_not_lower`: `post_assets >= pre_assets`.
* `rule_update_reward_shares_unchanged`: `post_shares == pre_shares`.

`UpdateRewardContext` has no PDA check, so the derivation stand-in is not on these rules' paths,
and `vault_update_reward` calls no `mul_div`, so no zero-divisor path. All three VERIFIED.

**Beside the first verdict:** it is about the build in which `spl_token_account_amount` is the
cvlr-solana accessor. In the shipped source that function returns `Ok(0)`, so the shipped
`process_update_reward` books 0, not the balance, and succeeds only when the recorded assets are 0.
The rule establishes that the handler books what its balance read returns for account 1; the read
itself is the stand-in.

## Property `reward_not_capturable_by_just_in_time_deposit` (attack vector, a sequence)

### Verdict: the attack occurs. Two rules are VIOLATED, both a genuine issue; ONE finding

The finding is presented once (judge's Commentary A), with its four rules in these roles:

| role | rule | what it shows |
|---|---|---|
| the general statement: all three steps, every solvent vault with outstanding shares, accounting functions | `rule_jit_deposit_cannot_capture_reward_accounting` (VIOLATED) | A reward booked between a deposit and the redemption of the shares it minted is paid out pro rata to those shares. |
| what ties the booked reward to the pre-deposit balance: deposit + booking on the handlers, every pre-state | `rule_jit_reward_booked_after_deposit_was_held_before_it` (VERIFIED) | What the booking records right after a deposit is the balance the vault assets account held before the deposit, plus the deposit. With only the handlers acting, a booked reward was in the account before the deposit. |
| the handler-level instance, first two steps | `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` (`satisfy`, reached) | From recorded shares 8 / assets 10 with **80 tokens already in the vault assets account before the deposit** (70 not booked), `process_deposit(4)` then `process_update_reward` succeed, leave recorded 11 / 84, and the depositor's assets account is lower by exactly 4. |
| the handler-level instance, last step | `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` (VIOLATED) | From recorded 11 / 84, `process_redeem_shares(3)` pays the redeemer's assets account 22 > 4. |

The accounting rule alone cannot tell a reward that preceded the deposit from ordinary yield,
because its reward is a free argument. The reachability rule fixes the token balance of the vault
assets account **before** the deposit (80 against recorded assets of 10), and the VERIFIED lemma
shows for every state that the balance booked after a deposit is the pre-deposit balance plus the
deposit, nothing else.

**The finding's stated limits (judge's Commentary B; also in `partial`):**

* No rule runs the three handlers in one execution: the rule that did timed out at the 60-minute
  job limit (round-2 job 2, below). The reachability rule and the redemption rule share the recorded
  state (11 / 84), not an execution: that `process_redeem_shares` succeeds on the very accounts and
  balances the first two steps leave is read from the code (the redemption validates the same
  vault, vault assets account, mints, signer and token program the deposit validated; the vault
  assets account holds 84 ≥ 22; the depositor's shares account holds the 3 shares just minted; the
  depositor's assets account is not the vault's, which the reachability rule requires of its
  witness), not proved by a rule.
* The handler-level instance is ONE state; the statement over every solvent vault with outstanding
  shares is the accounting rule's.
* The token movements are the stand-ins' (the shipped token functions are empty stubs), so the
  finding is about what the vault records it owes and pays, and about the amounts it hands its
  token calls, which is what the rules drive.
* The source comment in `processor/update_reward.rs` ("IRL it should be limited to once per epoch")
  shows the instruction is known to be unfinished. A once-per-epoch limit alone would not remove
  the capture: the depositor only has to deposit before the one booking of the epoch.

### `rule_jit_deposit_cannot_capture_reward_accounting` (VIOLATED, genuine issue)

On one `Vault` in fresh heap memory (`cvlr::nondet::havoc::alloc_mut_ref_havoced`, every field
arbitrary, written in place by the program's functions):

1. `crate::operations::vault_deposit_assets(vault, deposit_amount).unwrap()`
2. `crate::operations::vault_update_reward(vault, new_vault_assets_account_balance).unwrap()`
3. `crate::operations::vault_redeem_shares(vault, deposit.shares_to_user).unwrap()`

and `cvlr_assert!(redeem.assets_to_user <= deposit.assets_to_vault)`: the strict property.

Assumptions:
* `vault_solvent(vault)` on the pre-state: the shared invariant. Behind it are the seven step rules
  of `invariant_rules.rs`: `rule_vault_solvent_process_deposit`,
  `rule_vault_solvent_process_deposit_exact`, `rule_vault_solvent_process_deposit_with_fee`,
  `rule_vault_solvent_process_deposit_with_fee_exact`, `rule_vault_solvent_process_redeem_shares`,
  `rule_vault_solvent_process_update_reward`, `rule_vault_solvent_process_slash` (no base case: no
  instruction creates a vault). All seven are VERIFIED on the round-3 shared code (the re-run cited
  under "Read this first", item 1). The rule is VIOLATED, so the assumption narrows the search for
  a violation and supports no green verdict; the counterexample's pre-state (shares 8, assets 10)
  satisfies the invariant.
* `pre_shares > 0`: the property's own text ("a solvent vault with outstanding shares").
* Nothing about `deposit_amount` or the new balance. `vault_update_reward` itself refuses a balance
  below the recorded assets, and `.unwrap()` prunes that path.

Zero divisors: with `0 < shares <= assets` the deposit divides by `assets > 0` and the redemption by
the shares after the deposit, also `> 0`. No path goes through a zero divisor.

**What the narrowing to the accounting functions costs** (recipe K7): the handlers' account
validation and signer checks, the token transfers, mint and burn, the `SelfTransfer` guard of
`process_redeem_shares`, and the fact that `process_update_reward` takes its amount from the vault
assets account's balance are outside this rule. The last link is covered at handler level by
`rule_update_reward_assets_equal_vault_assets_account_balance` and
`rule_jit_reward_booked_after_deposit_was_held_before_it`. The deposit and redemption handlers pass
their `amount` straight to the accounting function; the rules of the other components that cover
that glue, with their final statuses (both components were ACCEPTED by their round-2 judges and
were re-run unchanged on the round-3 `pda.rs` by the orchestrator; the statuses below are the same
in the accepted round-2 hand-overs and in the two `status.json` files as they stand at this
hand-over, which I read; I did not open the re-run jobs themselves):

* `deposits` (accepted round-2 job
  https://prover.certora.com/output/60724/edc3ca5aa423472ea23125333430db49?anonymousKey=6061db695f9c9d07d2d2d35b65d8b5d537a04c55 ;
  re-run on the round-3 `pda.rs`
  https://prover.certora.com/output/60724/cf73f3d315f6481f914da4deeb6e3aa3?anonymousKey=b05c07d59bf93e0e91ac243cdd31f7d9cc8ee1b2 ):
  `rule_deposit_token_movements_shares_process_deposit` VERIFIED;
  `rule_deposit_takes_exactly_amount_process_deposit` VIOLATED there and marked `prover limitation`
  (its only counterexample has the vault's own assets account as the source of the deposit, a
  transfer the Token program refuses on the depositor's authority); the finding of that case is
  carried by `rule_deposit_rejects_vault_assets_account_as_source_process_deposit` (VIOLATED,
  genuine issue: `process_deposit` lacks the comparison).
* `redemption` (accepted round-2 job
  https://prover.certora.com/output/60724/77508f55ef044f4993bfa389e270ddc3?anonymousKey=780dfbfab8c1548e73cfed03dc430f5dbc31b107 ;
  re-run on the round-3 `pda.rs`
  https://prover.certora.com/output/60724/05e5d164c46f46e884d5121bacb4e717?anonymousKey=5d0490cbfa1d4de4631a82dff931015dbbe3eeef ):
  `rule_redeem_handler_applies_vault_redeem_shares` VERIFIED,
  `rule_redeem_pays_the_redeemer_the_recorded_decrease` VERIFIED,
  `rule_deposit_then_redeem_gives_no_profit_accounting_deposit` VERIFIED.

**Counterexample (last full job, read with `cex`):**

| step | value |
|---|---|
| pre-state | recorded shares 8, recorded assets 10 |
| `vault_deposit_assets(4)` | takes 4, mints `floor(4*8/10)` = 3 shares; vault 11 / 14 |
| `vault_update_reward(53)` | books a reward of 39; vault 11 / 53 |
| `vault_redeem_shares(3)` | pays `floor(3*53/11)` = 14; vault 8 / 39 |

Paid 14 > took 4. Recomputed by hand against `Vault::convert_assets_to_shares` and
`Vault::convert_shares_to_assets`; `del_token`'s solvency check passes (8 <= 39). No narrow field,
no bitwise operation, no summary and no stand-in is on the path. (The pinned handler-level rules use
the instance with a booked balance of 84, paying 22. Both are instances of the same violation.)

**What this rule's marking says and does not say.** The counterexample establishes (i): on the
accounting functions, a reward booked between a deposit and the redemption of the shares it minted
is paid out pro rata to those shares. The same trace also describes a reward that arrives after the
deposit, which is ordinary yield; this rule cannot tell the two apart. What makes it a capture,
(ii), is `rule_jit_reward_booked_after_deposit_was_held_before_it` (VERIFIED) and the handler-level
instance below. The marking in `status.json` is written that way.

### `rule_jit_reward_booked_after_deposit_was_held_before_it` (VERIFIED)

Drives `crate::processor::process_deposit(accounts, deposit_amount)` and then
`crate::processor::process_update_reward(accounts)` on the same 8-account array (the booking reads
accounts 0 and 1 only). Asserts, over `NativeInt`:
`assets_after_reward == pre_vault_assets_account_balance + deposit_amount`, where the balance is the
token balance of account 1 read before the deposit.

**No assumption about the pre-state** (not even `vault_solvent`). Two cases are outside the
assertion, each decided by a value the rule reads and logs:

* `accounts[4].key == accounts[1].key` (the depositor's assets account has the key of the vault
  assets account): **the rule asserts nothing there.** The deposit then moves no token in the model
  (the transfer stand-in is a no-op between equal keys), so the booked balance would be the
  pre-deposit balance without the deposit. This is an exclusion by the author's judgement, not by
  the property's text, and it is declared in `partial`. Why it is left out: `process_deposit` lacks
  the comparison of the two accounts (`deposits`:
  `rule_deposit_rejects_vault_assets_account_as_source_process_deposit`, VIOLATED, genuine issue),
  and the harm of that case needs the Token program to accept a transfer out of the vault's own
  account on the depositor's authority. (The round-2 text claimed that the redemption's
  `SelfTransfer` guard takes the case out of the sequence. That was wrong and is withdrawn: the
  property does not say the redemption pays the account the deposit was made from, and a
  redemption into a different account passes that guard.) The finding's instance has distinct
  accounts: the reachability rule requires it of its witness.
* `shares_after_deposit == pre_shares`: a successful deposit always mints at least one share
  (`Vault::mint_shares` requires a non-zero amount, then adds it with `checked_add`), so no
  successful `process_deposit` is in this case. The guard excludes no execution of the program,
  and, since the round-2 barrier, none of the model either; it is kept because the rule body was
  judged for good and stays verbatim.

Zero divisor: `convert_assets_to_shares` divides by the recorded assets; with assets 0 and shares
not 0 the `math_certora` quotient is 0 and `mint_shares(0)` panics, so no success goes through it.
The vacuity check passed (no SANITY_FAILED), and that a deposit followed by a booking with a
pre-state satisfying both guards exists is shown by the reachability rule below (same two calls).
Every success here goes through `DepositContext`'s two PDA checks under the stand-in.

### `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` (`satisfy`, reached)

Pinned pre-state: recorded shares 8, recorded assets 10 (it satisfies `vault_solvent` and has
outstanding shares; a pin, not a use of the invariant), the vault assets account's token balance 80,
`deposit_amount` 4. Everything else free. Calls `crate::processor::process_deposit(accounts, 4)
.unwrap()` and `crate::processor::process_update_reward(accounts).unwrap()`, then
`cvlr_satisfy!` of: depositor's assets account key ≠ vault assets account key, recorded shares 11,
recorded assets 84, depositor's assets balance lower by exactly 4.

How to read VERIFIED: the `satisfy` was reached, i.e. one execution of the two handlers from that
pre-state has that post-state. It is not a statement about every execution. **What the witness goes
through:** `DepositContext`'s two `check_vault` calls under the PDA stand-in (a success for some
derived addresses, not shown for the canonical ones; the canonical accounts of a properly created
vault are among the accounts the stand-in accepts), and the transfer and mint stand-ins (no owner
or authority check). The handler's own computation on the path (3 shares for 4 at 8 / 10, the
booking of 84) is the program's. `certora-cvlr cex` prints no trace for a reached `satisfy`.

### `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` (VIOLATED, genuine issue)

Pinned pre-state: recorded shares 11, recorded assets 84 (the recorded state the reachability rule
reaches; it satisfies `vault_solvent` and has outstanding shares). Every account, key and token
balance free. Calls `crate::processor::process_redeem_shares(accounts, 3).unwrap()` on the
redemption's own 8-account array and asserts, over `NativeInt`, that the redeemer's assets token
account (account 6) holds at most its balance before the call plus 4 (what the deposit took).

Counterexample (last full job, read with `cex`): `pre_user_assets_balance` 5; call trace
`process_redeem_shares` → `RedeemSharesContext::load` → `validate`, "burning shares", "transferring
assets from vault"; `post_shares` 8, `post_assets` 62, `post_user_assets_balance` 27. Paid 22 =
`floor(3*84/11)`; solvency check 8 <= 62 passes. (Round-2 job 5 showed the same payment from a
balance of 7.) No zero divisor, no derivation (`RedeemSharesContext` has none), all values `u64`s
inside their type. The token movement is the transfer stand-in's (shipped stub caveat above); the
amount it is handed is the program's.

**Its violation alone is not the defect (judge's Commentary A):** 3 of 11 shares of a vault
recording 84 are owed 22. The defect is the chain: those 3 shares were minted for 4 by a deposit
made while 70 of the 84 were already in the vault assets account and not booked, and the booking is
permissionless.

### The finding

**How the pre-state is reached through the program's instructions.** Recorded 8 / 10: from a vault at
8 / 8 (an empty vault after `process_deposit(8)`, which mints at par when `shares == assets`), two
asset tokens arrive in the vault assets account and `process_update_reward` books them. Then 70 more
arrive and are not yet booked (balance 80): this is the design the README describes ("reward that is
accumulated in the vault asset account"), an unbooked reward is the normal state between two
bookings, and anyone can put tokens there with an ordinary transfer. `process_deposit(4)` moves 4 in
(balance 84, recorded 11 / 14); `process_update_reward` books 84; `process_redeem_shares(3)` pays
22 and leaves 8 / 62. The depositor gains 18; the 8 shares that existed before are backed by 62
instead of the 80 (10 + 70) they would have had.

**Who acts.** One unprivileged user. They sign `process_deposit` and `process_redeem_shares` as the
`authority` of their own assets and shares token accounts (a `Signer` the handlers require but
compare with nothing the vault records), and they call `process_update_reward`, which takes two
accounts and no signer ("This instruction is permissionless", `processor/update_reward.rs`). They
choose only their own two token accounts; the vault, its assets account and the mints are the ones
the vault records. No authority recorded in the vault (`admin`, `slash_admin`) takes part. The
reward is paid into the vault assets account by whoever pays rewards. The Token program only has to
do what its specification says.

**What the exploit requires:** one unprivileged signer; no authority the vault records; the Token
program behaving to specification; and a reward present in the vault assets account before it is
booked, which the README describes as the design.

**It is not a rounding effect.** Without a reward, a deposit followed at once by the redemption of
the shares it minted pays no more than the deposit took: `redemption`:
`rule_deposit_then_redeem_gives_no_profit_accounting_deposit` (VERIFIED in that component's accepted
round-2 hand-over, on the same accounting functions). The excess comes only from the reward booked
between the deposit and the redemption.

### The three-handler rule (not in the module; not attempted in round 3)

`rule_jit_deposit_cannot_capture_reward_handlers_pinned`, round-2 job 2
(https://prover.certora.com/output/60724/f7ef3c7363a94209885127e7c607bd1c?anonymousKey=33fae8e73f4db7b39a3b62ea2fcf1a8209dd8e34 ),
alone in its job: TIMEOUT at the 60-minute limit ("solving (splits attempted 41, 12 % proved,
splitting depth 10 of 10); path count approx. 2^33; 3 nonlinear operations"). Body as submitted:

```rust
let account_array = crate::certora_handler_accounts!(process_deposit);   // 8 accounts
let accounts: &[AccountInfo] = &account_array[..];
let (pre_shares, pre_assets) = { let vault = vault_of(&accounts[0]); (vault.num_shares(), vault.num_assets()) };
cvlr_assume!(pre_shares == 8);
cvlr_assume!(pre_assets == 10);
let deposit_amount: u64 = 4;
let pre_vault_assets_account_balance = spl_token_account_get_amount(&accounts[1]);
let pre_unbooked_reward = pre_vault_assets_account_balance.saturating_sub(pre_assets);
let pre_user_assets_balance = spl_token_account_get_amount(&accounts[4]);
clog!(...);                                                // all of the above
crate::processor::process_deposit(accounts, deposit_amount).unwrap();
let shares_minted = shares_after_deposit.wrapping_sub(pre_shares);   // read through vault_of
crate::processor::process_update_reward(accounts).unwrap();
let redeem_account_array = Box::new([                      // clones, user accounts exchanged
    accounts[0].clone(), accounts[1].clone(), accounts[2].clone(), accounts[3].clone(),
    accounts[6].clone(), accounts[5].clone(), accounts[4].clone(), accounts[7].clone(),
]);
crate::processor::process_redeem_shares(&redeem_account_array[..], shares_minted).unwrap();
let post_user_assets_balance = spl_token_account_get_amount(&accounts[4]);
cvlr_assert!(post_user_assets_balance <= pre_user_assets_balance);
core::mem::forget(redeem_account_array);
core::mem::forget(account_array);
```

Every token balance was free. It also timed out twice in round 1 (16-account array, 25-minute
limit). After the round-2 timeout the sequence was split per recipe K17 into the three handler-level
rules above, which all have verdicts. The round-2 judge confirmed the timeout and asked for no
further attempt; none was made in round 3. The property is therefore `partial`: not proven as one
handler-level execution, because of the prover's time limit (job cited).

## Property `slash_only_by_slash_admin`

Two rules on `crate::processor::process_slash` (accounts: 0 vault, 1 vault assets account,
2 destination token account, 3 assets mint, 4 authority, 5 token program), bodies verbatim since
round 2 (judged for good). **No assumption.** Both are stated success-implies, because the two
checks panic in the verified build.

* `rule_slash_authority_is_signer`: `accounts[4].is_signer`, read before the call, holds whenever
  the call succeeds. VERIFIED.
* `rule_slash_authority_is_slash_admin`: `&vault.slash_admin == accounts[4].key`, evaluated before
  the call in place (the vault account's bytes against the key's memory, as
  `SlashContext::validate` compares them; no copy of a `Pubkey`), holds whenever the call succeeds.
  VERIFIED.

That a success of `process_slash` which actually slashes exists in the model is shown by
`rule_slash_can_book_and_pay_a_nonzero_amount` (reached). Every success goes through the PDA check
under the stand-in (Commentary C above).

**Beside the verdicts:** "the vault" is account 0 as passed. `VaultInfo` checks neither the
account's owner nor a discriminator (its comment says "owned by vault program / has discriminant"
and the code checks neither). The rules establish that the signer is the `slash_admin` of whatever
account 0 holds. That account 0 is a vault of this program is the `protocol` property
`vault_account_owned_by_program`, whose rule for this handler,
`rule_vault_owned_by_program_process_slash`, is VIOLATED (genuine issue) in that component's
accepted round-2 hand-over.

## Property `slash_removes_exactly_the_amount`

### The three strict handler-level rules (one per conjunct): all VERIFIED, as the property states

On `crate::processor::process_slash`, **no assumption**, bodies verbatim since round 2:

* `rule_slash_assets_decrease_by_amount`: `post_assets + amount == pre_assets` (over `NativeInt`).
* `rule_slash_shares_unchanged`: `post_shares == pre_shares`.
* `rule_slash_destination_receives_amount`: when `accounts[2].key != accounts[1].key` (the
  property's own exclusion, "when the destination is not the vault assets account", as a difference
  of account keys), `post_destination_balance == pre_destination_balance + amount` (over
  `NativeInt`).

Round 3, step 1 (round-3 job 1, module unchanged from round 2): the three rules and the witness
were submitted alone; all four VERIFIED, none SANITY_FAILED. The two rules that were VIOLATED in
round 2 only through the model's false success (history above) verify now that a failed derivation
is pruned. Following the judge's outcome V: the two weaker companion rules
(`rule_slash_assets_unchanged_or_decrease_by_amount`,
`rule_slash_books_and_pays_amount_or_changes_nothing`) are deleted (the strict rules imply them),
both `prover limitation` markings are deleted, and the `partial` entry of this property is deleted.
The last full job confirms the three verdicts on the module as handed over.

No `mul_div` is on the path of `process_slash`, so no zero divisor. The destination verdict is
about the build with the transfer stand-in (the shipped transfer is an empty stub): it establishes
the amount and the accounts `process_slash` hands its token transfer.

### Rules beside the strict ones

* `rule_slash_can_book_and_pay_a_nonzero_amount` (`crate::processor::process_slash`, no assumption,
  a `satisfy` rule, reached): some successful `process_slash` with `amount > 0` and a destination
  that is not the vault assets account lowers the recorded assets and raises the destination's
  balance. Why it is kept: a successful slash of `amount` 0 changes nothing and satisfies every
  other `process_slash` rule, so their vacuity check alone does not show that a slash of a non-zero
  amount succeeds in the model; this witness shows one does. How to read VERIFIED: one such
  execution exists; it is not a statement about every success. The witness goes through
  `check_vault` with the PDA stand-in (a success for some derived address, not shown for the
  canonical one) and through the transfer stand-in (no owner or authority check).
* `rule_slash_accounting_assets_decrease_by_amount` (`crate::operations::vault_process_slash` on one
  `Vault` in fresh heap memory, no assumption, VERIFIED): a success decreases the recorded assets by
  exactly `amount`. Supporting rule with a declared subject.
* `rule_slash_accounting_transfers_exactly_amount` (`crate::operations::vault_process_slash`, no
  assumption, VERIFIED): `VaultEffect::assets_to_user`, the only amount `process_slash` passes to
  its token transfer, is exactly `amount`. Supporting rule with a declared subject.

What the two accounting rules cost (recipe K7): `process_slash`'s account validation, its signer and
`slash_admin` checks and its token transfer are outside them. They are no longer needed to carry
the property (the handler-level rules do); they are kept as the judge prescribed.

**Beside the verdicts (judge's Commentary C):** "the vault assets account" is account 1 as passed.
`SlashContext` ties it to the vault only through the PDA check, which under the stand-in accepts or
refuses any account, so no rule here shows that the source of the transfer is the vault's recorded
assets account: that is `protocol`: `rule_own_accounts_process_slash_vault_assets` (VIOLATED there,
marked `prover limitation`: unprovable under the PDA stand-in, not shown to be a defect; accepted
round-2 hand-over). The case the property excludes, a destination equal to the vault assets
account, is not harmless and is reported elsewhere: the recorded assets fall and no token moves
(`protocol`: `rule_assets_track_tokens_process_slash`, VIOLATED, genuine issue, accepted round-2
hand-over).

## Functions the prover treated as external

Printed by `wait` for both round-3 jobs, the same four as in rounds 1 and 2 and as for
`invariant_rules`:

* `alloc::rc::Rc<T,A>::drop_slow_0`, `alloc::rc::Rc<T,A>::drop_slow_1`
* `core::ptr::drop_in_place<certora_vault::loaders::utils::Signer>`
* `core::ptr::drop_in_place<solana_program::account_info::AccountInfo>`

All are destructors of the `AccountInfo` clones the handlers' context structs hold. An external call
writes nothing, so the `Rc` counts are not decremented in the model. No rule reads an `Rc` count and
none of these functions writes account data. The handler's `RefMut<Vault>` and the token models'
`borrow_mut`s are released by code the prover analyzed: the rules' post-state reads
(`try_borrow_data().unwrap()`, the accessor's `borrow_mut`) would otherwise panic on every path and
the vacuity check would report SANITY_FAILED, which it did for no rule.

## Summaries and stand-ins

No summary was written by this module. The job's conf carries only the setup's summaries file
(`programs/vault/src/certora/envs/cvlr_summaries_vault_maintenance.txt`), and
`Pubkey::create_program_address`, which it summarizes, is not reached from the program (the two
derivations are `mock_fn` stand-ins). The stand-ins on the rules' paths are the shared ones: the
token CPIs (`invariants/cpi.rs`) and the two derivations (`invariants/pda.rs`), costs stated above.

## What round 3 did with the round-2 judge's verdict, item by item

| item | done |
|---|---|
| Blocking 1, step 1 (module unchanged, one `--rule` job on the three strict slash rules and the witness) | Round-3 job 1: four VERIFIED, no SANITY_FAILED. Outcome V. |
| Outcome V: delete the two companions, both markings, the slash `partial` entry | Done (module, `property_rules`, `expected_failures`, `partial`). |
| Outcome V: fifteen rule bodies verbatim | Checked mechanically: each `#[rule] pub fn ... { ... }` of the round-3 module is byte-identical to the round-2 module's (git HEAD); two removed, none added, none changed. |
| Outcome V: comment edits | The block "Why two strict rules are VIOLATED in this build" is deleted; "Then rules that stand BESIDE ..." reworded to what remains; the doc comments of the witness, of the lemma and of the reachability rule no longer mention the model's spurious success and give the reason that holds without it; the `SelfTransfer` sentence is replaced (T2). |
| Step 2: last job a full run, every rule a verdict | Round-3 job 2: 15 of 15 with a verdict. |
| T1 | `partial` and the pinned redemption rule's `reason` say what the reachability witness goes through. |
| T2 | `partial` states the equal-keys exclusion of the lemma and why; the `SelfTransfer` claim is removed from the module's doc comment and from both places in the commentary. |
| T3 | `partial` and both markings cite the round-3 full job where they quote a verdict or a counterexample of this module (the pinned redemption counterexample is now 5 → 27). The timeout of the three-handler rule keeps its own job (round-2 job 2). |
| T4 | Other components' statuses are the ones of their accepted round-2 hand-overs, unchanged in their status files after the re-run on the round-3 `pda.rs`; both job links given. `fee_deposits` (ACCEPTED by its round-2 judge) is not cited: no rule of it carries a part of this unit's properties. |
| Commentary A, B, C, D | A: at the pinned redemption rule and in the finding's table. B: "The finding's stated limits". C: in "What every handler-level verdict rests on" and at both slash properties. D: section "History". |

## Jobs

Round 3:

| # | kind | rules | link | outcome |
|---|---|---|---|---|
| 1 | `--rule` | `rule_slash_assets_decrease_by_amount`, `rule_slash_shares_unchanged`, `rule_slash_destination_receives_amount`, `rule_slash_can_book_and_pay_a_nonzero_amount`, on the UNCHANGED round-2 module (sha256 `6f53f1887eefc89e11098531b55aaba501e73d662ba7395a199fadc2204365ca`; binary `.certora_internal/26_12_22_04_07_15_7067175bcb/certora_vault.so`, sha256 `728acc09278a014a95e26e78e8d8a32e72d93b09ddb271093d9169fdfcd64351`) | https://prover.certora.com/output/60724/fa564fecdfa94431a513f5d10e649101?anonymousKey=c3449ef23200de3dab0b8e1ea9eb71a29a741e13 | 4 VERIFIED; no SANITY_FAILED, no TIMEOUT (finished within one 8-minute wait) |
| 2 | **full run** | all 15 rules of the module as handed over (sha256 `800960cf...` above) | https://prover.certora.com/output/60724/b978442bd04946f0ae90e7d27ea2327a?anonymousKey=79e74456fb5ec387d5019ac8d93f40f248a1963e | 13 VERIFIED, 2 VIOLATED (the two expected failures; both counterexamples read); no TIMEOUT, no SANITY_FAILED |

Used in round 3: **2 jobs of 4, 15 prover minutes of 240** (as counted by `prover-cli --budget`: the
unit stood at 10 jobs / 184 minutes before round 3 and at 12 jobs / 199 minutes after job 2). One
full run of the two allowed; the last job is the full run, and the module was not edited after it
was submitted. No `--unsat-core` job was needed (no rule was SANITY_FAILED).

Earlier jobs this commentary cites:

| job | link | outcome |
|---|---|---|
| round-2 job 1 (`--rule`, 11 rules) | https://prover.certora.com/output/60724/cf161e28721a4fbf9366f5b2fe7fc4b1?anonymousKey=cc32ef679ad26ce0388f87f0d84050e2b4c55620 | 8 VERIFIED, 3 VIOLATED (the accounting sequence rule; the two strict slash rules through the false success) |
| round-2 job 2 (`--rule`, the three-handler rule alone) | https://prover.certora.com/output/60724/f7ef3c7363a94209885127e7c607bd1c?anonymousKey=33fae8e73f4db7b39a3b62ea2fcf1a8209dd8e34 | TIMEOUT at the 60-minute limit |
| round-2 job 3 (`--rule`, two diagnostics of the model and three slash rules) | https://prover.certora.com/output/60724/ad885ccedc814f54b0d029726f0cfd01?anonymousKey=439e79bbc63bc867aaf9b49445a129049c12ad1f | `probe_pda_derivation_error_reads_as_error` VIOLATED; 4 VERIFIED |
| round-2 job 4 (`--rule`, the split sequence) | https://prover.certora.com/output/60724/704859762c95452b9dfcff961fab4960?anonymousKey=ed27a76d15b005947fcae74033f62edd5ed8a833 | 3 VERIFIED, 1 VIOLATED (the pinned redemption rule) |
| round-2 job 5 (full run, 17 rules) | https://prover.certora.com/output/60724/84d283deec0f4cfca560af67770a76cc?anonymousKey=1fe855ab2fbc2e52e1c64ed3935eb493a5821826 | 13 VERIFIED, 4 VIOLATED (two genuine, two through the false success) |

The unit's total over the three rounds: 12 jobs, 199 prover minutes.

## Requests for the barrier

None. Round-2 request 1 (a failed PDA derivation must not travel through `?` in the verified build)
was granted at the barrier after round 2 and did what it was asked for. No new shared invariant, no
change to the program's source or to a stand-in is requested. Nothing further is requested for the
three-handler form of the sequence.
