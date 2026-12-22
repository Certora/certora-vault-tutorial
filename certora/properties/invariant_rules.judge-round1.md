VERDICT: ACCEPT

# invariant_rules: judge review, round 1

Reviewed: `programs/vault/src/certora/specs/invariant_rules.rs` (read from disk, mtime 20:21:16,
before the only author job), against `certora/properties/invariant_rules.properties.json`.
Also read: all of `lib.rs`, `state.rs`, `errors.rs`, `instruction.rs`, `constants.rs`, `utils/`,
`operations/`, `processor/`, `loaders/`; `specs/invariants.rs`, `invariants/cpi.rs`,
`invariants/support.rs`; `source_edits.json`, `dependency_moves.json`; the status and commentary;
cvlr-solana 0.4.7 (`layout.rs`, `token.rs`, `nondet.rs`), cvlr-mathint 0.6.4 (`nativeint_u64.rs`),
cvlr-macros 0.6.4 (`mock.rs`); the job's conf and submitted sources under `.certora_internal/`;
and the job's results with `certora-cvlr wait`.

Job 340fba69…: FINISHED, all 7 rules VERIFIED, conf has `rule_sanity: basic`, `loop_iter: 2`, no
`optimistic_loop`, one summaries file (`envs/cvlr_summaries_invariant_rules.txt`, the setup
defaults, no unit directive). This matches `status.json`.

## judge.md points

**1. What code is under test — no issue.**
Each of the 7 rules calls `crate::processor::process_<x>(accounts, …).unwrap()`; all 7 are defined
in `processor/*.rs` and exported by `processor/mod.rs`. The program has no entrypoint or
dispatcher (`instruction.rs` is an enum only), so these are its top-level functions. The only
`fn` the module defines is `vault_of`, a read of account bytes that is the same expression as
`VaultInfo::get` (`bytemuck::from_bytes::<Vault>(&data[0..size_of::<Vault>()])`); it holds no
program logic and no state transition. The predicate is called from `invariants.rs`, not restated.

Stand-ins and munges, weighed one by one:
* `cvlr::mock_fn` on the five `processor/spl_token_utils.rs` functions -> `invariants/cpi.rs`.
  Pre-existing in the tutorial; `diff` of `certora/mocks/processor.rs` against `cpi.rs` shows only
  the `Pk` log lines removed and a header added. They stand in for CPIs the property does not
  speak about: the assertion reads only the vault's recorded `shares`/`assets`, which no stand-in
  writes (they write token `amount` at 64..72 and mint `supply` at 36..44 of *other* accounts, in
  memory disjoint from the vault's). `spl_token_account_amount` feeds `vault_update_reward`; the
  stand-in returns the token account's `amount` with the single constraint `is_u64`, which is
  true of every `u64`, so it is an unconstrained value and a superset of the shipped stub's
  `Ok(0)`. No rule asserts over what a stand-in computes.
* `utils/guards.rs` (`require*!` panic under `certora`). Native: `return Err`. Both are
  non-success; every rule is "success implies", none asserts `is_err()`. Same success set.
* `utils/math.rs` `math_certora`. See the dedicated check below: for the handlers driven here it
  computes the native value with the native failures except on a zero divisor, where it admits
  more successes, never fewer. This is the program's own pre-existing code, not the author's.
* `source_edits.json`: the `#[cfg(feature = "certora")]` gate on `pub mod certora` and the
  retargeted `mock_fn` paths. Neither changes non-`certora` code or what the stand-ins do.
* `dependency_moves.json`: cvlr 0.6.4 / cvlr-solana 0.4.7, optional, linked only under `certora`.
* `create_program_address` is summarized by the setup defaults to an arbitrary
  `Result<Pubkey, PubkeyError>`: an over-approximation of which keys pass `check_vault`, safe for
  an assertion. No summary of a handler, an arithmetic helper or anything that writes the vault.
* No `programs/vault/src/certora/summaries/` directory exists; no unit summary.

**2. Vacuity and over-assumption — no issue.**
The module writes one `cvlr_assume!`: `vault_solvent` on the pre-state, the induction hypothesis.
No lemma, no arithmetic assumption, no `data_len`, key, owner or signer assumption. Implicit
pruning in the rule itself (vault data shorter than 226 bytes; in the update_reward rule, account
1 shorter than 165 bytes) duplicates a panic the handler / its stand-in has on the same input.
The account model's own assumptions (lamports and rent_epoch `u64`, flags 0/1, `data_len` at most
8 MiB) do not bear on the property: the handlers read fixed prefixes only.
All 7 rules are VERIFIED under `rule_sanity: basic`, so each assertion is reachable. I also
checked by hand that every step is true of the code (so no verdict is suspicious): deposit
mints `floor(t*s/a) <= t` for `s <= a`; deposit_exact adds `floor(X*a/s) >= X` assets for `X`
shares; deposit_with_fee mints `floor(net*s/a) <= net`; redeem and slash end in
`del_token` -> `check_invariant`; update_reward only raises `assets`; with_fee_exact writes
nothing.

**3. Assertion weaker than the property — no issue.**
Property: `shares <= assets` on the vault, for every handler in its `handlers` list. Each rule
asserts exactly `vault_solvent(&vault)` (`num_shares() <= num_assets()`, identical to
`Vault::is_solvent`) on the post-state. Nothing is narrowed to a subset of inputs: `amount` is an
unconstrained `u64`, the 16 accounts are unconstrained.

**4. Coverage — no issue.**
One property, seven handlers named, seven rules, one per handler; `status.json` maps all seven,
`partial` and `expected_failures` are empty. The property text itself states that there is no
base case and why.

**5. Loops — no issue.**
`loop_iter` 2, `optimistic_loop` absent from the conf. No trip-count assumption in the module.
`core::mem::forget(account_array)` skips the 16-element drop loop; it is the last statement,
after the assertion, so it removes nothing the assertion could depend on.

**6. Satisfy rules — no issue.** There are none.

**7. `clog!` — no issue.** `pre_shares`, `pre_assets`, the amount (or the token balance for
update_reward), `post_shares`, `post_assets` are logged before the assertion. The predicate reads
two full-width `u64`s, not an enum or a bitfield.

**8. Expected failures — no issue.** None are marked, and none are allowed here. The opposite
check (a false property formulated to pass) is answered by the hand derivation under point 2.

**9. Granularity — no issue.** One local macro, one rule and one assertion per handler; a failure
would name the handler.

## Specific checks

**Writers list against the code — complete.**
`grep` over the non-harness source for assignments and mutable access: `Vault::shares` is
assigned only in `burn_shares` (state.rs:108) and `mint_shares` (:118); `Vault::assets` only in
`add_token` (:128) and `del_token` (:137). Callers: `mint_shares` <- `vault_deposit_assets`,
`vault_deposit_assets_exact`, `vault_deposit_assets_with_fee`; `burn_shares` <-
`vault_redeem_shares`; `add_token` <- the same three deposits and `vault_update_reward`;
`del_token` <- `vault_redeem_shares`, `vault_process_slash`. Each operation is called by exactly
one handler. The only mutable view of vault account bytes is `VaultInfo::get_mut`
(vault_loaders.rs:54), called by the seven compiled handlers and by `process_collect_fee`, whose
file is not declared in `processor/mod.rs` (confirmed). `vault_collect_fee` is compiled but
unreachable from any handler and writes only `fee_amount`. `vault_deposit_assets_with_fee_exact`
assigns neither field. The list in the predicate's doc comment, the module header, the property
text and the commentary all agree with this. No missing writer.

**Each rule: own handler, shared predicate only, same bytes — confirmed.**
Handler: `crate::processor::process_*`. Assumption: `vault_solvent(&vault)` from
`crate::certora::specs::invariants`. Pre and post are both read through `vault_of(&accounts[0])`.
The vault is the first `next_account_info` in all five `load` functions, and `VaultInfo` holds
`info.clone()`, which shares the `Rc<RefCell<&mut [u8]>>`, so the handler's `get_mut` writes the
bytes the rule re-reads.

**Absence of a base case — correctly justified and stated.**
No handler writes a `Vault` into an account; `CertoraVaultInstruction::CreateVault` has no
implementation; there is no entrypoint. The module header, the predicate's doc comment, the
property text and the commentary all say the proof is "created solvent implies stays solvent".
One imprecision, see the first Commentary note (`Vault::new()`).

**Could the harness make a step pass while the program violates the invariant — no.**
* Nondet account model: 16 accounts in disjoint memory with independent `RefCell`s. A real
  transaction that passes one account in two positions is therefore not modelled. It cannot
  matter here: shares/assets are written only inside the handler's one `get_mut` scope by an
  operation that takes `&mut Vault` and nothing else, the shipped CPI functions write nothing,
  and the model allows equal keys on distinct accounts, so every (vault pre-bytes, amount) ->
  vault post-bytes transition of an aliased execution is also a transition of the model. This
  part is an argument from the code, not a prover result (third Commentary note).
* `mem::forget`: after the assertion; no effect.
* Token stand-ins: they run after the vault is written and released, and prune on token/mint
  bytes only (balance, overflow, 165/82-byte length). The shipped stubs accept all of those, so
  the verified build has *fewer* success executions than the shipped one; but for every vault
  pre-state and amount there are token-account contents that pass every stand-in on the path
  (I went through each handler's sequence, including the two transfers of deposit_with_fee,
  `net + fee = amount`), and the vault's post-state does not depend on them. No vault transition
  is lost (second Commentary note).
* `math_certora` zero divisor: next check.
* External functions: `wait` prints exactly the four the commentary lists (`Rc::drop_slow_0/1`,
  `drop_in_place<Signer>`, `drop_in_place<AccountInfo>`). Their real bodies only decrement `Rc`
  strong counts (the rule's array keeps every count above zero). No rule or handler reads a
  count; borrow flags live in the `RefCell`, whose guards are released by analysed code:
  `try_borrow_data`, `try_borrow_mut_data`, `RefCell::borrow(_mut)` are `#[inline]` in
  `cvlr_inlining.txt`, and an unreleased `Ref`/`RefMut` would make the handler's `get_mut` or the
  rule's post-read fail on every path, which `rule_sanity` would have reported.
* Recorded verdicts are about the current tree: `invariants/support.rs` was edited at 20:41 (a
  shared `vault_of` this module does not use), after job 340fba69… (20:22). The binary of the
  20:41 build, whose submitted sources equal the current tree, has the same sha256 as the 20:22
  binary (`e584afac…bd65c51`), so the verdicts stand for the code as it is now.

**`NativeInt::muldiv` on a zero divisor — the commentary's claim holds.**
cvlr-mathint 0.6.4 `nativeint_u64.rs`: "Division (`/`, `div_ceil`, `muldiv`, `muldiv_ceil`) by
zero yields `0`"; `muldiv`: "Returns `0` if `den` is zero. The product is 256 bits, so it is
exact for operands that come from 128-bit or smaller integers". Native `mul_div_floor`:
`u128` product of two `u64`s (cannot overflow), `checked_div` (`Err(MathOverflow)` on 0),
`try_into::<u64>` (`Err` above `u64::MAX`). `math_certora::mul_div_floor`: exact product, floor
division, `Err` when `!is_u64()`. So for `c != 0` the two return the same `Ok` value or both
`Err`; for `c == 0` native is `Err`, verified is `Ok(0)`. The handlers reach `mul_div_floor`
from `convert_assets_to_shares` (divisor `assets`; zero only if `shares != assets == 0`, which is
insolvent), `convert_shares_to_assets` (divisor `shares`; zero when `shares == 0 < assets`) and
`FeeBps::apply` (divisor 10000). In the one reachable case the verified build's extra successes
are: redeem of 0 shares (no change), deposit_with_fee_exact (no write); deposit_exact still
panics in `mint_shares(0)`. `mul_div_ceil` is not reached by any handler (`*_ceil` conversions
and `apply_ceil` have no caller). Together with the guards (same success set) and the previous
item, every vault transition of a successful native execution of these seven handlers is a
transition of the verified build. Extra successes can only make a "success implies" rule harder.

**No rule weakened, no expected-failure marking — confirmed.**
`.certora_recent_jobs.json` and the job directories show one job before the commentary, built
from the module as it is on disk; it verified on the first submission. `expected_failures` is
empty.

## Blocking feedback

None.

## Notes on what the report must say

Commentary: Base case. Say "no handler or instruction creates a `Vault`" instead of "no program
code": `Vault::new()` (state.rs:33) exists, returns the zeroed vault (0 <= 0) and has no caller,
and nothing stores its result in an account. State beside every later rule that assumes
`vault_solvent` that the invariant is proved inductive only: it holds for a vault that was
created solvent, and creation is outside the program and unchecked.

Commentary: Token stand-ins. Add that against the shipped source, whose CPI functions are empty
stubs returning `Ok`, the stand-ins *remove* success executions (token account data shorter than
165 bytes, mint shorter than 82, insufficient balance, overflow), and why no vault transition is
lost: the vault is written before any stand-in runs, the stand-ins read only token and mint
accounts, and passing contents exist for every amount. Say that the verdicts are about the
vault's bookkeeping in the `certora` build (guards panic, `math_certora`, CPI stand-ins) and that
a deployment with real token CPIs is not what was verified.

Commentary: Aliased accounts. Say plainly that an execution passing one account in two positions
is not in the model, and that its harmlessness for this invariant is argued from the code (one
`get_mut` scope, operations on `&mut Vault` only, stand-in writes at 36..44 and 64..72 against
`shares` 129..137 and `assets` 137..145), not proved by the prover.

Commentary: "All are facts of the runtime's serialization" is not true of `data_len <= 8 MiB`:
that bound is the model's (the runtime permits 10 MiB). It is immaterial here because the
handlers read fixed prefixes (226, 165 and 82 bytes) and never branch on the length otherwise.

Commentary: The summaries file the job used is
`programs/vault/src/certora/envs/cvlr_summaries_invariant_rules.txt` (same content as
`cvlr_summaries.txt`), not `certora/envs/cvlr_summaries.txt`.

Commentary: `mul_div_ceil`. On a zero divisor the native version panics (`u128::div_ceil`), it
does not return `Err`; and no handler reaches it. The stated difference is exact for
`mul_div_floor`, the only one on the handlers' paths.

Commentary: Vacuity. `rule_sanity: basic` shows each assertion is reachable; it does not show
that the post-state read observed a write. Nothing in this unit witnesses that. Say what the
claim rests on (pre and post reads and the handler's write go through the same account data
pointer) and cross-reference the component rules that assert an exact change of `shares` or
`assets` through the same `vault_of` read once they have verdicts. The success paths of
`process_deposit`, `process_deposit_exact` and `process_slash` pass through the
`create_program_address` summary.

Commentary: Job record. Note that `invariants/support.rs` changed after job 340fba69… (a shared
`vault_of`, unused by this module), that the rebuilt binary is byte-identical (sha256
`e584afac3fc4c68847661fa0e5cb9919985afbe655be3faca8a13f525bd65c51`), and record the outcome of
the second job (bc13e126…, still RUNNING at review time) beside the first.
