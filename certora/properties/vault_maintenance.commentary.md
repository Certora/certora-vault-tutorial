# vault_maintenance: commentary (round 2)

Module: `programs/vault/src/certora/specs/vault_maintenance.rs`
sha256 of the module as handed over and as checked by the last full job:
`6f53f1887eefc89e11098531b55aaba501e73d662ba7395a199fadc2204365ca`
(binary of that job: `.certora_internal/26_12_22_01_54_03_51049507c4/certora_vault.so`, sha256
`50a55dfa942826d6fe38521866a9b42696223d75711d86e27ef37357a61202d3`).
Built with `--features certora,certora_unit_vault_maintenance`, cvlr 0.6.4 / cvlr-solana 0.4.7.
Settings: `loop_iter` 2, `optimistic_loop` off, `rule_sanity: basic`, job limit 3600 s (read from the
last job's `run.conf`). No summary file was written
(`programs/vault/src/certora/summaries/vault_maintenance.txt` does not exist).

## Read this first

1. **The last full job gives every rule a verdict** (17 rules, no TIMEOUT, no SANITY_FAILED):
   13 VERIFIED, 4 VIOLATED. The four VIOLATED rules are the expected failures: two `genuine issue`
   (the just-in-time deposit), two `prover limitation` (the strict "exactly `amount`" slash rules).
2. **The barrier's PDA stand-in did not remove the false success of `process_slash`.** The two
   strict slash rules the round-1 judge expected to verify are VIOLATED again, on the new build, by
   the same kind of path: a failed derivation whose error reads as `Ok(())`. The round-1 diagnosis
   (mine, accepted by the judge) blamed a malformed result of the old summary; that was incomplete.
   The stand-in now returns the well-formed `Err(PubkeyError::InvalidSeeds)` and the handler still
   reads as succeeding. Evidence and a new request are below ("The model's spurious success",
   "Rebuttals to the round-1 judge", "Requests for the barrier"). It affects every handler whose
   context calls `check_vault` (`process_slash`, `process_deposit`, `process_deposit_exact`), so it
   concerns other components too.
3. **The two `prover limitation` entries are for rules that have a status (VIOLATED) in the last
   full job.** The brief says "no `prover limitation` entry for a rule that has a verdict" and also
   "values the program cannot produce → mark the rule expected-to-fail `prover limitation`". I read
   the first sentence as being about rules without a counterexample (timeouts) and followed the
   second: the status is VIOLATED, the marking says the violation is the model's, not the
   program's. If the orchestrator reads it the other way, the entries to change are
   `rule_slash_assets_decrease_by_amount` and `rule_slash_destination_receives_amount`.
4. **The three-handler rule of the sequence timed out again** (60 minutes, exact-length array) and
   is not in the module, as the judge prescribed for that case. The sequence is instead split at the
   state the first two handlers leave; all three resulting handler-level rules have verdicts.
5. **`vault_solvent` re-run** (orchestrator's job on this shared code,
   https://prover.certora.com/output/60724/2c3643c9803e46768de08f42feabb304?anonymousKey=ec9f6a78fba2b43e59f5e51854a40152f5ebd35f ),
   read once with `wait --for 1` before hand-over: FINISHED, all seven steps VERIFIED
   (`rule_vault_solvent_process_deposit`, `_process_deposit_exact`, `_process_deposit_with_fee`,
   `_process_deposit_with_fee_exact`, `_process_redeem_shares`, `_process_slash`,
   `_process_update_reward`).

## Result (last full job, round-2 job 5)

https://prover.certora.com/output/60724/84d283deec0f4cfca560af67770a76cc?anonymousKey=1fe855ab2fbc2e52e1c64ed3935eb493a5821826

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
| slash_removes_exactly_the_amount | `rule_slash_assets_decrease_by_amount` | `crate::processor::process_slash` | VIOLATED | expected failure, **prover limitation** |
| | `rule_slash_shares_unchanged` | `crate::processor::process_slash` | VERIFIED | |
| | `rule_slash_destination_receives_amount` | `crate::processor::process_slash` | VIOLATED | expected failure, **prover limitation** |
| | `rule_slash_assets_unchanged_or_decrease_by_amount` | `crate::processor::process_slash` | VERIFIED | weaker than the property, beside the strict rule |
| | `rule_slash_books_and_pays_amount_or_changes_nothing` | `crate::processor::process_slash` | VERIFIED | weaker than the property in one alternative, beside the strict rules |
| | `rule_slash_can_book_and_pay_a_nonzero_amount` | `crate::processor::process_slash` | VERIFIED | `satisfy` rule: VERIFIED means reached |
| | `rule_slash_accounting_assets_decrease_by_amount` | `crate::operations::vault_process_slash` | VERIFIED | accounting function, not the handler |
| | `rule_slash_accounting_transfers_exactly_amount` | `crate::operations::vault_process_slash` | VERIFIED | accounting function, not the handler |

Every rule calls the program's own function. The module defines no function of its own: no helper,
no stand-in, no `Nondet`/`CvlrLog` impl (the diagnostic functions of job 3 were removed before the
last job).

## What every handler-level verdict rests on

* **Shape.** Exactly the accounts the handler takes, on the heap, from
  `crate::certora_handler_accounts!(<handler>)` (`invariants/support.rs`): one
  `cvlr_solana::cvlr_new_account_info()` per position (2 for `process_update_reward`, 6 for
  `process_slash`, 8 for `process_deposit` and `process_redeem_shares`), disjoint memory, keys may
  coincide. The vault is read in place with `invariants::support::vault_of`, the handler is called
  and `.unwrap()`ed, the post-state is read the same way, `core::mem::forget(account_array)` is the
  last line. Success implies: in the verified build the program's `require*!` guards panic
  (`utils/guards.rs` under `certora`), and a path that panics or returns `Err` is pruned.
  Round 1 used the 16-account array of `cvlr_deserialize_nondet_accounts`; `process_update_reward`
  reads accounts 0-1 and `process_slash` accounts 0-5 through `next_account_info` and nothing
  further, so the change removes only accounts no handler reads.
* **The verified build is not the shipped binary in three places.**
  1. The token functions of `processor/spl_token_utils.rs` are empty stubs in the shipped source
     (`spl_token_account_amount` returns `Ok(0)`, the transfers, mint and burn return `Ok(())` and
     move nothing); under `certora` each is replaced (`cvlr::mock_fn`) by its stand-in in
     `invariants/cpi.rs`, built on the cvlr-solana 0.4.7 token models. Every verdict about a token
     balance is about the build with those stand-ins. The models perform none of the Token
     program's checks (owner, authority, signer, mint match), treat a transfer between equal keys as
     a no-op, and drop executions with an insufficient source balance; since the barrier the two
     transfer stand-ins assume the source covers the amount also for equal keys.
  2. The two PDA derivations (`crate::state::create_vault_assets_account_address`,
     `create_vault_shares_mint_address`) are replaced (`cvlr::mock_fn`, `invariants/pda.rs`; the
     `programs/vault/src/state.rs` entry of `certora/analysis/source_edits.json`) by a stand-in that returns `Ok` of
     an arbitrary address or `Err(PubkeyError::InvalidSeeds)`, independent of its arguments. Cost:
     the PDA checks of `SlashContext`/`DepositContext` accept or refuse any account, so no rule
     rests on which address is derived, and a reachability witness through `check_vault` is a
     success for some derived address, not for the real one.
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
* **Model limit (judge's Commentary 6):** two account positions that hold the same key share no data
  in the model. It matters to no assertion here (the rules that distinguish "the destination" or
  "the depositor's account" from the vault assets account compare keys, as the stand-ins and the
  program's `SelfTransfer` guard do), but "account 1" and "account 2" should not be read as distinct
  accounts whenever only their positions differ.

## The model's spurious success of a handler that calls `check_vault`

This is behind both `prover limitation` markings and behind two guards in the sequence rules, so it
is described once.

**What happens in the model.** `VaultAssetsAccount::check_vault` (and `VaultSharesMint::check_vault`)
do `let expected_pk = create_vault_..._address(vault_pk, vault)?;`. When the stand-in returns
`Err(PubkeyError::InvalidSeeds)`, the `?` converts the `PubkeyError` to a `ProgramError`
(`solana_program`'s `From<PubkeyError> for ProgramError`, a three-arm `match`). In the binary of
round-2 job 1 (`.certora_internal/26_12_22_00_38_47_177672610d/certora_vault.so`),
`SlashContext::validate` at 0x52a0-0x5310 reads the result's tag byte (`ldxb r1, [r10 - 0x40]`), on
the error side reads the error byte (`ldxb r1, [r10 - 0x3f]`), shifts it left by 3, adds
`0x15208` and loads the `ProgramError` tag from there (`ldxdw r1, [r2 + 0x0]`): a table in
`.rodata` holding `0x800000000000000c`, `0x800000000000000d`, `0x8000000000000011`
(`MaxSeedLengthExceeded`, `InvalidSeeds`, `IllegalOwner`). The stand-in (`arbitrary_derivation`,
0x8b68) writes the error byte as the constant 1 (`stb [r7 + 0x0], 0x1`). The value the prover gives
the loaded tag is not the table's: it can be the bit pattern `Result<(), ProgramError>` uses for
`Ok(())`. `process_slash` (0x7fe8-0x8040) copies that word into its own result, and the rule's
`.unwrap()` takes it for a success. Which of the two loads the prover leaves unconstrained (the
error byte read back from the stack, or the table in read-only data) was not separated.

**In the program** that path returns `Err(ProgramError::InvalidSeeds)` from `check_vault`, and
`process_slash` returns it.

**Evidence.**
* Counterexamples of the two strict slash rules (round-2 job 1 and the last full job, same shape):
  the call trace is `process_slash` → `SlashContext::load` → `SlashContext::validate` →
  `CVT_nondet_u64: '0'` (the stand-in's `nondet::<bool>()`, which is `cvlr_nondet_u64() > 0`, so 0
  selects its `Err` branch: `jeq r0, 0x0` at 0x8b88 in the compiled stand-in) and then the rule's
  post-state read. No "transferring assets from vault" line. With `amount` 1 the recorded assets are
  unchanged (227 → 227) and the destination balance is unchanged (9083 → 9083). A real slash of 1
  changes both.
* Probe, round-2 job 3 (`probe_pda_derivation_error_reads_as_error`, VIOLATED, removed from the
  module afterwards because it is a rule about the model, not about a property):

  ```rust
  #[inline(never)]
  fn probe_derivation_error_path(
      vault_pk: &solana_program::pubkey::Pubkey,
      vault: &Vault,
  ) -> solana_program::entrypoint::ProgramResult {
      let _expected_pk = crate::state::create_vault_assets_account_address(vault_pk, vault)?;
      panic!()
  }

  #[rule]
  pub fn probe_pda_derivation_error_reads_as_error() {
      let vault: &mut Vault = alloc_mut_ref_havoced();
      let account_array = crate::certora_handler_accounts!(process_update_reward);
      let accounts: &[AccountInfo] = &account_array[..];
      let result = probe_derivation_error_path(accounts[0].key, vault);
      let reads_as_error: bool = result.is_err();
      clog!(reads_as_error);
      cvlr_assert!(reads_as_error);
      core::mem::forget(account_array);
  }
  ```

  The function can only return through `?` on a failed derivation (the other path panics), so in the
  program it only returns `Err`. Counterexample: the stand-in's `CVT_nondet_u64: '0'`, then
  `reads_as_error: '0'`. Its compiled body (job 3 binary, 0x8bf0-0x8c60) is the same
  read-byte / shift / table-load sequence as in `SlashContext::validate`.
* A second diagnostic in the same job (`probe_pubkey_error_conversion_is_exact`: the conversion on a
  `PubkeyError` chosen at run time between two variants and passed in a register) was VERIFIED, but
  its compiled body is a compare-and-select with no table (0x8c70-0x8ca8), so it says nothing about
  the table load. It is recorded so that nobody reads it as clearing the conversion.

**What it does and does not affect.** The spurious success changes no account. So:
* a rule whose assertion a no-op also satisfies is unaffected (`unchanged`, an invariant, an
  authority check that precedes the derivation, "either nothing or exactly `amount`");
* a rule that says "a success moved exactly X" is VIOLATED by it (the two strict slash rules);
* the vacuity check of a `process_slash` or `process_deposit` rule can be met by the spurious path
  alone, so a VERIFIED verdict there is no evidence that the real success path is reachable; and a
  reachability probe of the form `cvlr_satisfy!(result.is_ok())` through these handlers can be
  reached by it. This module's two probes therefore require an effect only a real success has
  (recorded assets lower and destination higher; shares minted and assets booked).

## Property `update_reward_books_the_vault_balance`

Three rules, one per conjunct, all on `crate::processor::process_update_reward` (accounts: 0 vault,
1 vault assets account), kept verbatim from round 1 except for the account array. **No assumption.**

* `rule_update_reward_assets_equal_vault_assets_account_balance`: after a successful call, the
  vault's `num_assets()` equals `spl_token_account_get_amount(&accounts[1])` read after the call.
  The balance before the call is logged too. `UpdateRewardContext::validate` requires account 1's
  key to be the vault's recorded `vault_assets_account`; the handler checks nothing else about that
  account (not its owner program, not its mint), and the rule assumes nothing about it either.
* `rule_update_reward_assets_not_lower`: `post_assets >= pre_assets`.
* `rule_update_reward_shares_unchanged`: `post_shares == pre_shares`.

`UpdateRewardContext` has no PDA check, so neither the derivation stand-in nor the spurious success
is on these rules' paths, and `vault_update_reward` calls no `mul_div`, so no zero-divisor path.

**Beside the first verdict (judge's Commentary 1):** it is about the build in which
`spl_token_account_amount` is the cvlr-solana accessor. In the shipped source that function returns
`Ok(0)`, so the shipped `process_update_reward` books 0, not the balance, and succeeds only when the
recorded assets are 0. The rule establishes that the handler books what its balance read returns for
account 1; the read itself is the stand-in.

## Property `reward_not_capturable_by_just_in_time_deposit` (attack vector, a sequence)

### Verdict: the attack occurs. Two rules are VIOLATED, both a genuine issue

The property is established as violated in four rules, three of them on the handlers. Read together:

| step | rule | what it shows |
|---|---|---|
| deposit + booking, one instance | `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` (`satisfy`, reached) | From recorded shares 8 / assets 10 with **80 tokens already in the vault assets account before the deposit** (70 not booked), `process_deposit(4)` then `process_update_reward` succeed, leave recorded 11 / 84, and the depositor's assets account is lower by exactly 4. |
| redemption, that instance | `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` (VIOLATED) | From recorded 11 / 84, `process_redeem_shares(3)` pays the redeemer's assets account 22 > 4. |
| deposit + booking, every state | `rule_jit_reward_booked_after_deposit_was_held_before_it` (VERIFIED) | What the booking records right after a deposit is the balance the vault assets account held before the deposit, plus the deposit. With only the handlers acting, a booked reward was in the account before the deposit. |
| all three steps, every solvent state, accounting functions | `rule_jit_deposit_cannot_capture_reward_accounting` (VIOLATED) | A reward booked between a deposit and the redemption of the shares it minted is paid out pro rata to those shares. |

This answers the round-1 judge's finding (point 3, Blocking 1): the accounting rule alone cannot
tell a reward that preceded the deposit from ordinary yield, because its reward is a free argument.
The reachability rule fixes the token balance of the vault assets account **before** the deposit
(80 against recorded assets of 10), and the VERIFIED lemma shows for every state that the balance
booked after a deposit is the pre-deposit balance plus the deposit, nothing else.

**What remains unproved (also in `partial`):** no rule runs the three handlers in one execution. The
reachability rule and the redemption rule share the recorded state (11 / 84), not an execution: that
`process_redeem_shares` succeeds on the very accounts and balances the first two steps leave is read
from the code (the redemption validates the same vault, vault assets account, mints, signer and
token program the deposit validated; the vault assets account holds 84 ≥ 22; the depositor's shares
account holds the 3 shares just minted; the depositor's assets account is not the vault's, which
the reachability rule requires of its witness), not proved by a rule. The handler-level instance is
one state; the statement over every solvent vault with outstanding shares is the accounting rule's.

### `rule_jit_deposit_cannot_capture_reward_accounting` (unchanged from round 1)

On one `Vault` in fresh heap memory (`cvlr::nondet::havoc::alloc_mut_ref_havoced`, every field
arbitrary, written in place by the program's functions):

1. `crate::operations::vault_deposit_assets(vault, deposit_amount).unwrap()`
2. `crate::operations::vault_update_reward(vault, new_vault_assets_account_balance).unwrap()`
3. `crate::operations::vault_redeem_shares(vault, deposit.shares_to_user).unwrap()`

and `cvlr_assert!(redeem.assets_to_user <= deposit.assets_to_vault)`: the strict property.

Assumptions:
* `vault_solvent(vault)` on the pre-state: the proved shared invariant. Behind it are the seven step
  rules of `invariant_rules.rs`: `rule_vault_solvent_process_deposit`,
  `rule_vault_solvent_process_deposit_exact`, `rule_vault_solvent_process_deposit_with_fee`,
  `rule_vault_solvent_process_deposit_with_fee_exact`, `rule_vault_solvent_process_redeem_shares`,
  `rule_vault_solvent_process_update_reward`, `rule_vault_solvent_process_slash` (no base case: no
  instruction creates a vault). All seven are VERIFIED on the round-2 shared code (the re-run cited
  under "Read this first").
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
that glue, with their round-1 statuses (those components are being re-run in round 2; judge's
Commentary 5): `deposits`: `rule_deposit_token_movements_shares_process_deposit` VERIFIED and
`rule_deposit_takes_exactly_amount_process_deposit` VIOLATED only with the vault's own assets
account as the source of the deposit (the `deposits` finding; a successful sequence excludes it,
because the redemption's `SelfTransfer` guard refuses that account as the payee); `redemption`:
`rule_redeem_handler_applies_vault_redeem_shares` VERIFIED and
`rule_redeem_pays_the_redeemer_the_recorded_decrease` VERIFIED.

**Counterexample (last full job):**

| step | value |
|---|---|
| pre-state | recorded shares 8, recorded assets 10 |
| `vault_deposit_assets(4)` | takes 4, mints `floor(4*8/10)` = 3 shares; vault 11 / 14 |
| `vault_update_reward(53)` | books a reward of 39; vault 11 / 53 |
| `vault_redeem_shares(3)` | pays `floor(3*53/11)` = 14; vault 8 / 39 |

Paid 14 > took 4. Recomputed by hand against `Vault::convert_assets_to_shares` and
`Vault::convert_shares_to_assets`; `del_token`'s solvency check passes (8 <= 39). No narrow field,
no bitwise operation, no summary and no stand-in is on the path. (Round 1 and its judge read the
instance with a booked balance of 84, paying 22; the pinned handler-level rules use that instance.
Both are instances of the same violation.)

**What this rule's marking says and does not say (judge's Blocking 2).** The counterexample
establishes (i): on the accounting functions, a reward booked between a deposit and the redemption
of the shares it minted is paid out pro rata to those shares. The same trace also describes a reward
that arrives after the deposit, which is ordinary yield; this rule cannot tell the two apart. What
makes it a capture, (ii), is no longer only read from the code: it is
`rule_jit_reward_booked_after_deposit_was_held_before_it` (VERIFIED) and the handler-level instance
below. The marking in `status.json` is written that way and refers to the handler-level rule.

### `rule_jit_reward_booked_after_deposit_was_held_before_it` (VERIFIED)

Drives `crate::processor::process_deposit(accounts, deposit_amount)` and then
`crate::processor::process_update_reward(accounts)` on the same 8-account array (the booking reads
accounts 0 and 1 only). Asserts, over `NativeInt`:
`assets_after_reward == pre_vault_assets_account_balance + deposit_amount`, where the balance is the
token balance of account 1 read before the deposit.

**No assumption about the pre-state** (not even `vault_solvent`). Two cases are outside the
assertion, each decided by a value the rule reads and logs:
* `accounts[4].key == accounts[1].key` (the depositor's assets account is the vault assets account):
  the transfer stand-in moves nothing between equal keys (the `deposits` finding). A successful
  `process_redeem_shares` into that account is refused by its `SelfTransfer` guard, so the case is
  not part of the property's sequence.
* `shares_after_deposit == pre_shares`: a deposit of the program always mints at least one share
  (`Vault::mint_shares` requires a non-zero amount, then `checked_add`), so an unchanged share count
  after a "successful" deposit is only the model's spurious success described above (two
  `check_vault` calls in `DepositContext::validate`), which changes nothing. The guard excludes
  exactly that path and no execution of the program.

Zero divisor: `convert_assets_to_shares` divides by the recorded assets; with assets 0 and shares
not 0 the `math_certora` quotient is 0 and `mint_shares(0)` panics, so no success goes through it.
The vacuity check passed, and the assertion sits behind the guard, so a real deposit followed by a
booking was reached. The witness of that goes through the PDA stand-in (a success for some derived
address).

A pinned copy of this rule (recorded 8 / 10, deposit 4) was VERIFIED with it in job 4 and removed
before the last job because the general rule implies it.

### `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` (`satisfy`, reached)

Pinned pre-state: recorded shares 8, recorded assets 10 (it satisfies `vault_solvent` and has
outstanding shares; a pin, not a use of the invariant), the vault assets account's token balance 80,
`deposit_amount` 4. Everything else free. Calls `crate::processor::process_deposit(accounts, 4)
.unwrap()` and `crate::processor::process_update_reward(accounts).unwrap()`, then
`cvlr_satisfy!` of: depositor's assets account key ≠ vault assets account key, recorded shares 11,
recorded assets 84, depositor's assets balance lower by exactly 4.

How to read VERIFIED: the `satisfy` was reached, i.e. one execution of the two handlers from that
pre-state has that post-state. It is not a statement about every execution. The witness cannot be
the model's spurious success (that mints nothing). It goes through `DepositContext`'s two
`check_vault` calls, so it is a success for some derived addresses (the PDA stand-in), and through
the transfer and mint stand-ins. `certora-cvlr cex` prints no trace for a reached `satisfy`.

### `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` (VIOLATED, genuine issue)

Pinned pre-state: recorded shares 11, recorded assets 84 (the recorded state the reachability rule
reaches; it satisfies `vault_solvent` and has outstanding shares). Every account, key and token
balance free. Calls `crate::processor::process_redeem_shares(accounts, 3).unwrap()` on the
redemption's own 8-account array and asserts, over `NativeInt`, that the redeemer's assets token
account (account 6) holds at most its balance before the call plus 4 (what the deposit took).

Counterexample (last full job): `pre_user_assets_balance` 7; call trace `process_redeem_shares` →
`RedeemSharesContext::load` → `validate`, "burning shares", "transferring assets from vault";
`post_shares` 8, `post_assets` 62, `post_user_assets_balance` 29. Paid 22 = `floor(3*84/11)`;
solvency check 8 <= 62 passes. No zero divisor, no derivation (`RedeemSharesContext` has none), all
values `u64`s inside their type. The token movement is the transfer stand-in's (shipped stub
caveat above); the amount it is handed is the program's.

### The finding (judge's Commentary 4)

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
accounts and no signer ("This instruction is permissionless", `processor/update_reward.rs`; the same
comment says "IRL it should be limited to once per epoch"). They choose only their own two token
accounts; the vault, its assets account and the mints are the ones the vault records. No authority
recorded in the vault (`admin`, `slash_admin`) takes part. The reward is paid into the vault assets
account by whoever pays rewards. The Token program only has to do what its specification says.

**What the exploit requires:** one unprivileged signer; no authority the vault records; the Token
program behaving to specification; and a reward present in the vault assets account before it is
booked, which the README describes as the design.

**It is not a rounding effect.** Without a reward, a deposit followed at once by the redemption of
the shares it minted pays no more than the deposit took: `redemption`:
`rule_deposit_then_redeem_gives_no_profit_accounting_deposit` (VERIFIED in that component's round-1
hand-over, on the same accounting functions). The excess comes only from the reward booked between
the deposit and the redemption.

**Caveat that belongs with the finding:** in the shipped source the token CPIs are empty stubs, so
the finding is about the vault's own bookkeeping (what it records it owes and pays) and about the
amounts it hands its transfers, which is what the rules drive.

### The three-handler rule (not in the module)

`rule_jit_deposit_cannot_capture_reward_handlers_pinned`, round-2 job 2, alone in its job: TIMEOUT
at the 60-minute limit ("solving (splits attempted 41, 12 % proved, splitting depth 10 of 10); path
count approx. 2^33; 3 nonlinear operations"). Body as submitted:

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

Every token balance was free, as the judge required. The exact-length array did not change the path
count (2^33, as in round 1 on 16 accounts): the paths come from the three handlers, not from the
array. As the judge prescribed for this outcome, the rule was removed; its general form
(`vault_solvent`, outstanding shares, free deposit) was written, type-checked and not submitted,
because the pinned one did not finish. The lever chosen after this timeout was the split above
(recipe K17, "a proof that has to be split": one rule per step, meeting at a state), submitted once
(job 4); all its rules have verdicts. Round 1's two timeouts of the same sequence (16-account array,
25-minute limit) are in the job table of the round-1 commentary and are not this round's evidence.

## Property `slash_only_by_slash_admin`

Two rules on `crate::processor::process_slash` (accounts: 0 vault, 1 vault assets account,
2 destination token account, 3 assets mint, 4 authority, 5 token program), kept verbatim from round 1
except for the account array. **No assumption.** Both are stated success-implies, because the two
checks panic in the verified build.

* `rule_slash_authority_is_signer`: `accounts[4].is_signer`, read before the call, holds whenever
  the call succeeds.
* `rule_slash_authority_is_slash_admin`: `&vault.slash_admin == accounts[4].key`, evaluated before
  the call in place (the vault account's bytes against the key's memory, as
  `SlashContext::validate` compares them; no copy of a `Pubkey`), holds whenever the call succeeds.

Both checks precede the derivation (`Signer::try_from` in `SlashContext::load`, the `require_eq!` on
`slash_admin` first in `validate`), so both verdicts hold on the model's spurious successes as well
as on the real ones. The vacuity check of these rules may be met by the spurious path alone; that
the real success path of `process_slash` exists in the model is shown by
`rule_slash_can_book_and_pay_a_nonzero_amount` (reached), which answers the judge's point 2.

**Beside the verdicts (judge's Commentary 2):** "the vault" is account 0 as passed. `VaultInfo`
checks neither the account's owner nor a discriminator (its comment says "owned by vault program /
has discriminant" and the code checks neither). The rules establish that the signer is the
`slash_admin` of whatever account 0 holds. That account 0 is a vault of this program is the
`protocol` property `vault_account_owned_by_program`, whose rule for this handler,
`rule_vault_owned_by_program_process_slash`, is VIOLATED in that component's round-1 hand-over.

## Property `slash_removes_exactly_the_amount`

### The three strict handler-level rules (one per conjunct), no assumption, kept verbatim

* `rule_slash_assets_decrease_by_amount`: `post_assets + amount == pre_assets`. **VIOLATED**
  (prover limitation).
* `rule_slash_shares_unchanged`: `post_shares == pre_shares`. VERIFIED.
* `rule_slash_destination_receives_amount`: when `accounts[2].key != accounts[1].key`,
  `post_destination_balance == pre_destination_balance + amount`. **VIOLATED** (prover limitation).

The round-1 `expected_failures` entries were deleted before the round-2 run and the two rules re-run
unchanged, as the judge's Blocking 3 asked. They are VIOLATED again. The counterexamples were read
from scratch (round-2 job 1 and the last full job):

* `rule_slash_assets_decrease_by_amount`: `pre_assets` 227, `amount` 1, `post_assets` 227 (job 1:
  23813, 1, 23813). Call trace: `process_slash` → `SlashContext::load` → `SlashContext::validate` →
  `CVT_nondet_u64: '0'`, then the post-state read.
* `rule_slash_destination_receives_amount`: destination key different from the vault assets
  account's (`destination_is_vault_assets_account: 0`), `pre_destination_balance` 9083, `amount` 1,
  `post_destination_balance` 9083 (job 1: 7977, 1, 7977). Same trace; the transfer stand-in's log
  line ("transferring assets from vault") is absent.

Both are the spurious success described in "The model's spurious success" above: the derivation
stand-in took its `Err` branch and `process_slash` read as a success, having done nothing. The
program cannot do that (a failed derivation returns `Err`; every path past `SlashContext::load`
calls `vault_process_slash` and then the transfer). So both rules are marked expected-to-fail
**prover limitation**, never a finding; no guard of the program is missing here. They cannot be
repaired inside this module: from the rule, the spurious success is indistinguishable from a
successful slash of 0, so an assumption that excludes it would assume the property's conclusion; the
remedy is in the shared stand-in or the program's `certora` build (see "Requests for the barrier").
The rules are kept exactly as the property states them.

### What is established beside the two strict rules

These stand beside the strict rules, not in their place; `partial` says what they leave open.

* `rule_slash_assets_unchanged_or_decrease_by_amount` (`crate::processor::process_slash`, no
  assumption, VERIFIED; verbatim from round 1): after a success the recorded assets are either what
  they were or lower by exactly `amount`. Weaker than the property: it does not say that a
  successful slash of a non-zero amount changes anything.
* `rule_slash_books_and_pays_amount_or_changes_nothing` (`crate::processor::process_slash`, no
  assumption, VERIFIED; new, it replaces round 1's `rule_slash_destination_unchanged_or_receives_amount`,
  which it implies): when the destination's key is not the vault assets account's, EITHER the
  recorded assets and the destination's balance are both unchanged, OR the recorded assets are
  lower by exactly `amount` and the destination's balance is higher by exactly `amount`. So no
  success books a decrease without paying the destination the same amount, and none pays without
  booking. Weaker than the property only in its first alternative.
* `rule_slash_can_book_and_pay_a_nonzero_amount` (`crate::processor::process_slash`, no assumption,
  a `satisfy` rule, reached; new): some successful `process_slash` with `amount > 0` and a
  destination that is not the vault assets account lowers the recorded assets and raises the
  destination's balance. How to read VERIFIED: one such execution exists in the model, so the path
  through `vault_process_slash` and the transfer is reachable; it is not a statement about every
  success. The witness goes through `check_vault` with the PDA stand-in (a success for some derived
  address).
* `rule_slash_accounting_assets_decrease_by_amount` (`crate::operations::vault_process_slash` on one
  `Vault` in fresh heap memory, no assumption, VERIFIED): a success decreases the recorded assets by
  exactly `amount`.
* `rule_slash_accounting_transfers_exactly_amount` (`crate::operations::vault_process_slash`, no
  assumption, VERIFIED): `VaultEffect::assets_to_user`, the only amount `process_slash` passes to
  its token transfer, is exactly `amount`.

What the two accounting rules cost (recipe K7): `process_slash`'s account validation, its signer and
`slash_admin` checks and its token transfer are outside them.

**Not established by any rule:** that EVERY successful `process_slash` of a non-zero amount
decreases the recorded assets and credits the destination. In the program this follows from the code;
in the model the spurious success stands in the way of proving it.

**Beside the verdicts (judge's Commentary 3):** "the vault assets account" is account 1 as passed.
`SlashContext` ties it to the vault only through the PDA check, which the stand-in accepts or
refuses for any account, so no rule here shows that the source of the transfer is the vault's
recorded assets account: that is `protocol`: `rule_own_accounts_process_slash_vault_assets`
(VIOLATED in that component's round-1 hand-over). The case the property excludes, a destination
equal to the vault assets account, is not harmless and is reported elsewhere: the recorded assets
fall and no token moves (`protocol`: `rule_assets_track_tokens_process_slash`, VIOLATED in its
round-1 hand-over). The destination verdicts are about the build with the transfer stand-in; the
shipped transfer is an empty stub.

## Functions the prover treated as external

Printed by `wait` for every job of this module, the same four as in round 1 and as for
`invariant_rules`:

* `alloc::rc::Rc<T,A>::drop_slow_0`, `alloc::rc::Rc<T,A>::drop_slow_1`
* `core::ptr::drop_in_place<certora_vault::loaders::utils::Signer>`
* `core::ptr::drop_in_place<solana_program::account_info::AccountInfo>`

All are destructors of the `AccountInfo` clones the handlers' context structs hold. An external call
writes nothing, so the `Rc` counts are not decremented in the model. No rule reads an `Rc` count and
none of these functions writes account data. The handler's `RefMut<Vault>` and the token models'
`borrow_mut`s are released by code the prover analyzed: the rules' post-state reads
(`try_borrow_data().unwrap()`, the accessor's `borrow_mut`) would otherwise panic on every path and
the vacuity check would report SANITY_FAILED, which it did for no rule (judge's Commentary 7).

## Summaries and stand-ins

No summary was written by this module, and after the barrier no verdict here depends on the
setup-provided summary of `Pubkey::create_program_address` (the two derivations are `mock_fn`
stand-ins, `invariants/pda.rs`, cost stated above). The stand-ins on the rules' paths are the shared
ones: the token CPIs (`invariants/cpi.rs`) and the two derivations (`invariants/pda.rs`).

## Rebuttals to the round-1 judge

1. **"The barrier invalidates both markings: the summary they rest on is no longer reached", "I
   expect all three [strict slash rules] to VERIFY in round 2", "Round 2 settles it (the spurious
   path is gone)" (points 2, 8, the `slash_removes_exactly_the_amount` section, Blocking 3).**
   The old summary is indeed no longer reached, and the old `reason` is not reused. But the spurious
   path is not gone, and two of the three strict rules are VIOLATED on the new build. Hard evidence:
   round-2 job 1
   (https://prover.certora.com/output/60724/cf161e28721a4fbf9366f5b2fe7fc4b1?anonymousKey=cc32ef679ad26ce0388f87f0d84050e2b4c55620 )
   and the last full job, both with counterexamples whose trace shows the new stand-in's `Err`
   branch (`CVT_nondet_u64: '0'` inside `SlashContext::validate`) followed by an unchanged state
   for `amount` 1; the probe of round-2 job 3
   (https://prover.certora.com/output/60724/ad885ccedc814f54b0d029726f0cfd01?anonymousKey=439e79bbc63bc867aaf9b49445a129049c12ad1f ,
   `probe_pda_derivation_error_reads_as_error` VIOLATED with `reads_as_error: 0`); the disassembly
   quoted above. The round-1 diagnosis this expectation was built on was mine and was incomplete: it
   put the fault in the summary's malformed error byte, while the well-formed
   `Err(PubkeyError::InvalidSeeds)` shows the same behaviour.
   Consequences taken, following Blocking 3's own "if either is still VIOLATED" branch: the
   counterexamples were read from scratch; the markings carry the new reason; the weaker companion
   rules stay (one verbatim, one replaced by a stronger joint rule), with a `partial` entry; the two
   comment blocks in the module were rewritten for the new cause, not deleted.
2. **Blocking 1 (the handler-level rule of the whole sequence).** Not a rebuttal of the point: the
   rule was re-added as specified and submitted alone, and it timed out at 60 minutes (job 2), so
   the judge's "if it times out again" branch applies and the rule was removed. What goes beyond
   that branch is the split of the sequence into handler-level rules that do finish; the point's aim
   (a rule in which the vault assets account's balance exists before the deposit) is met by
   `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit` and
   `rule_jit_reward_booked_after_deposit_was_held_before_it`, with the gap stated in `partial`.

## Jobs (round 2)

| # | kind | rules | link | outcome |
|---|---|---|---|---|
| 1 | `--rule` | the 3 `update_reward` rules, the accounting sequence rule, the 2 authority rules, the 3 strict `slash` rules, the 2 `vault_process_slash` rules (11) | https://prover.certora.com/output/60724/cf161e28721a4fbf9366f5b2fe7fc4b1?anonymousKey=cc32ef679ad26ce0388f87f0d84050e2b4c55620 | 8 VERIFIED, 3 VIOLATED (the accounting sequence rule; `rule_slash_assets_decrease_by_amount`, `rule_slash_destination_receives_amount`; slash counterexamples read) |
| 2 | `--rule` | `rule_jit_deposit_cannot_capture_reward_handlers_pinned` alone | https://prover.certora.com/output/60724/f7ef3c7363a94209885127e7c607bd1c?anonymousKey=33fae8e73f4db7b39a3b62ea2fcf1a8209dd8e34 | TIMEOUT at the 60-minute limit; rule removed |
| 3 | `--rule` | 2 diagnostics of the model, `rule_slash_assets_unchanged_or_decrease_by_amount`, `rule_slash_books_and_pays_amount_or_changes_nothing`, `rule_slash_can_book_and_pay_a_nonzero_amount` | https://prover.certora.com/output/60724/ad885ccedc814f54b0d029726f0cfd01?anonymousKey=439e79bbc63bc867aaf9b49445a129049c12ad1f | `probe_pda_derivation_error_reads_as_error` VIOLATED (counterexample read), `probe_pubkey_error_conversion_is_exact` VERIFIED (uninformative, see above), 3 VERIFIED; both diagnostics removed afterwards |
| 4 | `--rule` | the split sequence: `rule_jit_reward_booked_after_deposit_was_held_before_it`, its pinned copy, `rule_jit_unbooked_reward_can_be_booked_right_after_a_deposit`, `rule_jit_redeem_after_booking_pays_no_more_than_the_deposit_took_pinned` | https://prover.certora.com/output/60724/704859762c95452b9dfcff961fab4960?anonymousKey=ed27a76d15b005947fcae74033f62edd5ed8a833 | 3 VERIFIED, 1 VIOLATED (the redemption rule; counterexample read); the pinned copy removed afterwards as implied |
| 5 | **full run** | all 17 rules of the module as handed over (sha256 above) | https://prover.certora.com/output/60724/84d283deec0f4cfca560af67770a76cc?anonymousKey=1fe855ab2fbc2e52e1c64ed3935eb493a5821826 | 13 VERIFIED, 4 VIOLATED (the four expected failures; all four counterexamples read); no TIMEOUT, no SANITY_FAILED |

Used in round 2: **5 jobs of 8, 88 prover minutes of 480** (as counted by `prover-cli --budget`: the
unit stood at 5 jobs / 96 minutes before round 2 and at 10 jobs / 184 minutes after job 5; job 2
accounts for 60 of the 88). One full run of the two allowed; the last job is the full run, and the
module was not edited after it. The sequence property used 2 `--rule` jobs (jobs 2 and 4), a quarter
of the job allowance: job 2's 60 minutes and job 4's few (it finished within one 8-minute wait). No `--unsat-core` job was needed (no rule was
SANITY_FAILED).

## Requests for the barrier

1. **A failed PDA derivation must not travel through `?` in the verified build.** The well-formed
   stand-in of `invariants/pda.rs` still lets `process_slash`, `process_deposit` and
   `process_deposit_exact` read as succeeding from a validation that did nothing (analysis and
   evidence in "The model's spurious success" above). Either of these removes it:
   * in `invariants/pda.rs`, make the failing branch of `arbitrary_derivation` diverge instead of
     returning `Err` (`panic!()`, or `cvlr_assume!(false)`): a failed derivation makes the handler
     fail, which the runtime reverts, so pruning it is what every `require*!` of the verified build
     already does; or
   * an `early_panic`-style edit, gated on `certora`, of `VaultAssetsAccount::check_vault` and
     `VaultSharesMint::check_vault` (`.unwrap()` in place of `?` on the derivation).
   Cost of either: a rule of the form "a failed derivation returns `Err`" would be vacuous (none
   exists in this module; `check_vault`'s key comparison already panics). With it,
   `rule_slash_assets_decrease_by_amount` and `rule_slash_destination_receives_amount` should be
   re-run unchanged (they are the property as stated); if they verify, their two markings, the
   `partial` entry of `slash_removes_exactly_the_amount`,
   `rule_slash_assets_unchanged_or_decrease_by_amount` and
   `rule_slash_books_and_pays_amount_or_changes_nothing` (then implied) go, and the
   `shares_after_deposit != pre_shares` guard of
   `rule_jit_reward_booked_after_deposit_was_held_before_it` becomes unnecessary.
   Not separated, and worth one probe at the barrier if the cause matters beyond these handlers:
   whether the prover leaves unconstrained the error byte read back from the stack or the table load
   from `.rodata`. If it is the table load, any `?` that converts an error through a compiled
   lookup table is affected in the same way (`VaultError` → `ProgramError::Custom(e as u32)` is not
   a table and reads correctly: the `update_reward` rules would fail otherwise).
2. **Heads-up for the other components (no action asked of this module).** Until request 1 is
   granted, in every handler whose context calls `check_vault` (`process_slash`; `process_deposit`
   and `process_deposit_exact`, two derivations each): a handler-level rule that asserts "a success
   moved something" can be VIOLATED for this reason alone (trace ending in the context's `validate`
   with `CVT_nondet_u64: '0'` and no CPI log line); the vacuity check of a VERIFIED rule can be met
   by the spurious path alone; and a reachability probe `cvlr_satisfy!(result.is_ok())` through one
   of these handlers can be reached by it, so it is a witness only if its `satisfy` requires an
   effect of the real path. The `vault_solvent` steps are unaffected (a no-op preserves the
   invariant), but their vacuity verdicts for `process_deposit`, `process_deposit_exact` and
   `process_slash` are subject to the second remark.
3. No new shared invariant is requested. Nothing further is requested for the three-handler form of
   the sequence.
