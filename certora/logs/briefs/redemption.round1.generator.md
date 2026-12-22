# Generator brief: component `redemption`, round 1

You are the GENERATOR for one rule module in a Certora Solana Prover (CVLR) formal-verification run. You write rules, run the cloud prover, and iterate. You do not review your own work afterwards, and you cannot spawn sub-agents. Other generators are working on other modules of the same crate at the same time.

## Project
- Project root (Cargo workspace): /home/user/certora-vault-tutorial
- Program crate: /home/user/certora-vault-tutorial/programs/vault (package `certora_vault_tutorial`, lib `certora_vault`): a native solana-program 1.18 tokenized vault (ERC-4626 style). Read ALL of `programs/vault/src/{lib.rs,state.rs,errors.rs,utils/*.rs,operations/*.rs,processor/*.rs,loaders/*.rs}` first (about 1000 lines). `processor/collect_fee.rs` is NOT declared in `processor/mod.rs` and is not in the build. There is no entrypoint or dispatcher: the instruction handlers are the `crate::processor::process_*` functions.
- Design document: /home/user/certora-vault-tutorial/README.md.
- Your component's handlers: process_redeem_shares.
- YOUR files, the only ones you may create or edit:
  - `programs/vault/src/certora/specs/redemption.rs` (currently a one-line header; compiled with `--features certora,certora_unit_redemption`)
  - `programs/vault/src/certora/summaries/redemption.txt` (only if a points-to summary is needed)
  - `certora/properties/redemption.status.json`, `certora/properties/redemption.commentary.md`, `certora/properties/redemption.done-round1`
- Everything else is READ-ONLY for you: the program source, `Cargo.toml`s, `src/certora/mod.rs`, `src/certora/specs/mod.rs`, `src/certora/specs/invariants.rs` and `invariants/*.rs`, `invariant_rules.rs`, every other component's module and files. Never delete a directory or a file you did not create. If you need a change outside your files (a new shared invariant, a shared helper, a change to the program's source or to a CPI stand-in), write it under "Requests for the barrier" in your commentary and carry on without it.
- IGNORE the tutorial's old hand-written harness (`programs/vault/src/certora/specs/{base.rs,base_processor.rs,utils_math.rs,access_control/,fees/,inflation_attack/,integrity/,no_dilution/,solvency/,vault_consistency/}`, `certora/mocks`, `certora/confs`, `certora/nondet.rs`, `certora/log.rs`): it is no longer compiled. Derive your rules from the property text below, not from it.

## Shared harness (already proved / provided)
- `crate::certora::specs::invariants::vault_solvent(&Vault) -> bool` (`shares <= assets`). It is a PROVED shared invariant: its seven step rules (`rule_vault_solvent_process_deposit`, `_process_deposit_exact`, `_process_deposit_with_fee`, `_process_deposit_with_fee_exact`, `_process_redeem_shares`, `_process_update_reward`, `_process_slash`, in `invariant_rules.rs`) are all VERIFIED and a judge accepted them. There is no base case (no instruction creates a Vault). You may `cvlr_assume!(vault_solvent(&vault))` on a rule's PRE-state where the property needs a solvent vault, and your commentary must name those step rules as what is behind the assumption. Never restate it locally. It is the ONLY proved shared invariant: any other pre-state assumption is either stated by the property's own text (then say so), or a bare assumption you must justify as `invariants.md` says (what, why the program cannot violate it, what the property no longer covers), or a request for a new invariant.
- `crate::certora::specs::invariants::support::vault_of(&AccountInfo) -> core::cell::Ref<Vault>`: views the vault account's bytes in place exactly as the program's `VaultInfo::get` does. Copy scalars (and `Pubkey`s) out inside a block and drop the `Ref` BEFORE calling a handler (the handler borrows the data mutably).
- `invariants/support.rs` also has `impl Nondet for Vault` (every field unconstrained), and `CvlrLog` for `Vault`, `VaultEffect`, `VaultError`. Do not repeat these impls (E0119).
- `invariants/cpi.rs`: the token-CPI stand-ins. The program's `processor/spl_token_utils.rs` functions are EMPTY STUBS in the shipped source; under feature `certora`, `cvlr::mock_fn` replaces each with the stand-in, built on the cvlr-solana 0.4.7 token models (`~/.cargo/registry/src/*/cvlr-solana-0.4.7/src/token.rs`, read it). The models move amounts in the token accounts' data and the mint supply; they perform NONE of the Token program's checks (owner, authority and signer, mint match); a transfer between two accounts with EQUAL KEYS is a no-op; an insufficient source balance is assumed away (the path is dropped). Read a token balance with `cvlr_solana::token::spl_token_account_get_amount(&accounts[i])` and a mint supply with `cvlr_solana::token::spl_mint_get_supply(&accounts[i])` (each takes a temporary mutable borrow of that account's data).
- READ `/home/user/certora-vault-tutorial/certora/properties/invariant_rules.commentary.md`, sections "What the verdicts rest on" and "Reusable harness pattern": it has the exact account-building code that verified (`Box::new(cvlr_deserialize_nondet_accounts())`, `core::mem::forget(account_array)` as the last line, `$op;` in macros), the account-position table for every handler, and the pitfalls. Also read `programs/vault/src/certora/specs/invariant_rules.rs`.

## Facts about the verified build (established in Phase 5; verify against the source if you rely on them)
- The program's `require!`/`require_*!` macros `panic!()` under feature `certora` (`utils/guards.rs`); a panicking or `Err` path is pruned. So a rejection is stated success-implies (call, `.unwrap()`, assert what success guarantees); an `is_err()` assertion is vacuous for a check that panics.
- `mul_div_floor`/`mul_div_ceil` are the program's own `math_certora` versions (`cvlr::mathint::NativeInt::muldiv`/`muldiv_ceil`). They agree with the native versions for a non-zero divisor. On a ZERO divisor `NativeInt::muldiv` returns 0 where native `mul_div_floor` returns `Err(MathOverflow)`: with a solvent vault this is reachable only in `convert_shares_to_assets` on a vault with `shares == 0 < assets`. If a counterexample or a reached probe goes through a zero divisor, the native program would have failed there: that is a difference of the verified build, not a behaviour of the deployed program. Say so wherever a verdict touches that state.
- `cvlr_deserialize_nondet_accounts()` gives 16 accounts in disjoint memory whose KEYS may coincide. "The same account passed twice" therefore shows up only as equal keys (which the token model treats as a self-transfer no-op), never as shared data.
- `Pubkey::create_program_address` is summarized: it returns an arbitrary result, so the PDA checks in `DepositContext`/`SlashContext` (`check_vault`) accept or reject arbitrarily. Do not rest a verdict on the derivation.
- cvlr-solana 0.4.7 links cvlr-log 0.4.1: do NOT `clog!` a `cvlr_solana::pubkey::Pk` (it does not compile). Log u64s and bools.
- A 7-rule handler-level job at default settings took about 16 prover minutes and verified; an identical re-run of the same binary then TIMED OUT on 4 of the 7 rules (job time about 26 minutes). Solver time on these handlers is unstable from run to run. So keep each rule light (assume and assert only what the property needs, one handler call per rule where possible, prefer a rule on the accounting function for heavy arithmetic), and when a rule that is not arithmetic-heavy times out in a large job, one `--rule` re-submission of just the timed-out rules is a legitimate first lever (it counts as a job, and the two-timeouts rule still applies). A TIMEOUT is never a pass: record it as TIMEOUT.

## Reference you must read
Directory `/home/user/certora-vault-tutorial/.certora_internal/cvlr/reference`: `README.md` (how to read the rest), `cvlr.md` IN FULL before writing any rule, `properties.md`, then `author.md` by section as questions come up (the prover configuration, the loop ladder, "When a computation will not finish", "When a rule should fail"), `vacuity.md` when a rule is SANITY_FAILED, and `recipes/index.md` for situations by trigger (read `recipes/K<n>.md` when a trigger matches, before improvising). `judge.md` is what the reviewer of your module will apply: read at least its points 1-3, 6 and 8. Check helper names in the CVLR crates' own source (`~/.cargo/registry/src/*/cvlr-*-0.6.4`, `cvlr-solana-0.4.7`) rather than guessing.

## Tools (absolute paths)
- `C=/home/user/certora-vault-tutorial/.certora_internal/cvlr/certora-cvlr`
- Type-check after EVERY edit, until it prints `ok`: `$C check /home/user/certora-vault-tutorial --component redemption`
- Budget check before EACH submission: `/home/user/certora-vault-tutorial/.certora_internal/cvlr/prover-cli --budget --budget-file /home/user/certora-vault-tutorial/certora/logs/budget.json --more-jobs 1` (exit code 3 = it does not fit: stop submitting).
- Submit: `$C prove /home/user/certora-vault-tutorial --component redemption --group-id fc0cffd1-3db1-452e-ae62-0146ed5887f3` (add `--rule <glob>`, repeatable, to iterate on the rules that failed or changed). It prints the rules the job checks and the job link. A rule you wrote that it does not list is not a rule.
- Wait: `$C wait '<link>' --for 480` as a FOREGROUND Bash call with the Bash tool's `timeout` parameter set to 600000 on EVERY wait call. Repeat while it prints `RUNNING`, writing one short progress line between calls. If the shell moves the call to the background, do not rely on a notification: make the foreground call again. NEVER use monitors, timers or a turn that ends while a job is running: nobody will wake you.
- Counterexample: `$C cex '<link>' --rule <rule>`. Vacuity: `$C prove ... --rule <rule> --unsat-core`, wait, then `$C vacuity '<link>' --rule <rule>`.
- Never run `check` or `prove` in the same parallel tool batch as an edit.
- `CERTORAKEY` is set in the environment; never print it. `prove` queues on the crate while another module builds; that is normal.

## Your allowance this round
At most 8 prover jobs and 300 prover minutes (a full `prove`, a `--rule` job and an `--unsat-core` job each count 1). At most two full runs; your LAST job must be a full run (no `--rule`) of the module as you hand it over. No single property may use more than a quarter of the allowance. A rule that has timed out twice is closed as expected-to-fail `prover limitation` with what was tried; do not try a third time. After 2 principled fixes on a rule, stop iterating on it. If the allowance runs out, stop and hand over, listing every rule without a verdict as not proven because of the budget.

## The property list (verbatim from certora/properties/redemption.properties.json; THIS text decides what must be formalized)
```json
[
  {
    "title": "redeem_pays_at_most_proportional_assets",
    "sort": "safety_property",
    "handlers": [
      "process_redeem_shares"
    ],
    "description": "After a successful process_redeem_shares of `amount` shares from a solvent vault, the assets paid to the redeemer never exceed the redeemed shares' proportional part of the recorded assets before the call: paid * shares_before <= amount * assets_before. If this fails, a redeemer takes assets that belong to the remaining holders."
  },
  {
    "title": "redeem_not_short_beyond_rounding",
    "sort": "safety_property",
    "handlers": [
      "process_redeem_shares"
    ],
    "description": "After a successful process_redeem_shares of `amount` shares, the assets paid are the proportional amount rounded down and never less: (paid + 1) * shares_before > amount * assets_before. If this fails, the redeemer is paid less than its shares are worth, beyond the one-atom rounding."
  },
  {
    "title": "redeem_burns_exactly_and_pays_the_redeemer",
    "sort": "safety_property",
    "handlers": [
      "process_redeem_shares"
    ],
    "description": "A successful process_redeem_shares with argument `amount` decreases the user_shares_account balance by exactly `amount`, increases the user_assets_account balance by exactly what the vault's recorded assets decrease by, and never succeeds when user_assets_account is the vault assets account itself. If this fails, shares are burned without the redeemer being paid, or the redeemer is paid without giving up the shares."
  },
  {
    "title": "redeem_can_exit",
    "sort": "safety_property",
    "handlers": [
      "process_redeem_shares"
    ],
    "description": "Something must be possible: in a solvent vault whose assets account holds at least the recorded assets and whose recorded shares equal the mint supply, a holder whose shares account holds `amount` shares can redeem them with process_redeem_shares, both for a partial amount and for all outstanding shares (the last holder's full exit). If not, holders' assets are locked in the vault."
  },
  {
    "title": "deposit_then_redeem_gives_no_profit",
    "sort": "attack_vector",
    "handlers": [
      "process_deposit",
      "process_deposit_exact",
      "process_redeem_shares"
    ],
    "description": "Spans a sequence. A depositor could try to extract value through rounding by depositing and immediately redeeming. Starting from a solvent vault, a successful process_deposit or process_deposit_exact followed immediately by a successful process_redeem_shares of exactly the shares just minted pays out no more assets than the deposit took from the depositor."
  }
]
```

## Rules of the work
- Each property gets its own rule or rules. Formalize every one in the "VERIFIED = good" direction: an `attack_vector` is written as "the attack cannot occur". If you catch yourself writing a rule that passes exactly when the exploit succeeds, invert it.
- Write the STRICT property. A tolerance (a rounding atom, a loss bound) must be one the property's own text or the README states; otherwise the strict rule.
- Do not reason yourself into whether a property is true: write the rule and let the prover rule. NEVER narrow a rule because you judge a case unexploitable or harmless, and NEVER weaken a rule until it passes. A rule that fails because the program does not have the property is a SUCCESS of this work: keep it as it is and mark it expected-to-fail with kind `genuine issue`.
- The code under test is the program's, always: `crate::processor::<handler>` (or, where declared and justified, `crate::operations::<fn>` / a `Vault` method). Never reimplement program logic in the harness and verify that.
- `clog!` every value an assertion reads, before the assertion.
- A property about one handler list is checked at every handler it names; a skipped handler is a `partial` entry with the reason.

## Handling results
- VIOLATED: read the counterexample with `cex`. (1) A rule bug (asserted something the property does not say, a bad harness) → fix the rule. (2) A pre-state no sequence of the program's instructions can produce → that is a missing invariant: if `vault_solvent` excludes it, assume it; otherwise write a request for the barrier and, meanwhile, keep the rule. (3) Values the program cannot produce (`cvlr.md`, *Values the program cannot produce*; a zero-divisor path, above; the Token program accepting what its specification refuses, e.g. one account serving as a token account of two different mints, or a transfer/burn authorised by a key that does not own the source) → the model, not the program: either exclude exactly that with a documented bare assumption naming the Token-program check that refuses it, or mark the rule expected-to-fail `prover limitation`; never present it as a genuine issue. But a check the PROGRAM itself should make (a signer, an account's identity against the vault's recorded keys, the vault account's owner, a guard on its own bookkeeping) is the program's, not the Token program's. (4) A real violation of the property → finding: keep the rule, mark it expected-to-fail `genuine issue` with the pre-state, the call, and who acts.
- SANITY_FAILED: the unsat-core flow, read as `vacuity.md` says. When the assertion is in the core, weakening assumptions is not the fix.
- TIMEOUT: recipe K8 and `author.md` "When a computation will not finish"; read the statistics `wait` prints. Choose the lever after the FIRST timeout (a rule on the accounting function declared as such, a lemma split per K17, bounding operands the program itself bounds). After two jobs in a row with a timed-out rule, stop restating it.
- Prover errors ([3308], [3006], [3001], [6001], [6002], no verdicts): the recipes by code (K9, K10, K11, K16, K18, K19, K20). A points-to summary goes in your `summaries/redemption.txt` in the format K10 gives (`;` lines saying why it is sound, `#[type(...)]` lines, then the pattern). NEVER summarize a function that returns an enum, a `Result` or an `Option`, a handler, or a function that writes what a rule reads.
- Read the notes `wait` prints about functions treated as external; list them in the commentary.
- A property no rule can express, after a real attempt: skip it with the reason; a reason that blames the prover cites the job.

## Advice from the orchestrator for this component (ADVICE ONLY; the property text decides)
- Redeem account positions: 0 vault, 1 vault assets account, 2 assets mint, 3 shares mint, 4 user shares account, 5 authority, 6 user assets account, 7 token program.
- `redeem_can_exit`: reachability probes with controls (`cvlr.md`, *Checking that a call can succeed*), one for a partial amount and one pinned to `amount == all outstanding shares`, under the pre-state the property states.
- `deposit_then_redeem_gives_no_profit` spans a sequence of two handlers and is nonlinear. A rule over the program's accounting functions (`crate::operations::vault_deposit_assets` / `vault_deposit_assets_exact`, then `crate::operations::vault_redeem_shares`, on one nondet `Vault`) is legitimate when declared, with what the narrowing costs stated. If it times out, read recipes K8 and K17 before changing anything (lemma split over free `NativeInt`s).
- Nonlinear products: use `NativeInt` built from u64 values.

## Hand-over (write all of these, then stop)
1. The module `programs/vault/src/certora/specs/redemption.rs`.
2. `/home/user/certora-vault-tutorial/certora/properties/redemption.status.json` in EXACTLY this shape (Phase 7 reads it mechanically):
```json
{
  "property_rules": {
    "<title>": ["<rule>", "..."],
    "<skipped title>": {"skipped": "<reason>"}
  },
  "partial": {"<title>": "<the part of the property its rules do not check>"},
  "expected_failures": {
    "<rule>": {"kind": "genuine issue", "reason": "<why>", "pre_state": "<the pre-state and the call>"}
  },
  "settings": {"loop_iter": 2, "optimistic_loop": null},
  "last_full_job": {"link": "<job link>", "verdicts": {"<rule>": "VERIFIED"}}
}
```
Every property title appears in `property_rules`. `kind` is `genuine issue` or `prover limitation`. A verdict is the status `wait` printed for the rule in your LAST FULL job, unchanged (VERIFIED, VIOLATED, SANITY_FAILED, TIMEOUT, ...); what it means goes in `expected_failures` or the commentary. For a reachability probe, record the status `wait` printed and explain in the commentary how to read it. `partial` and `expected_failures` may be empty objects.
3. `/home/user/certora-vault-tutorial/certora/properties/redemption.commentary.md`: per rule, the program function it drives (spelled `crate::...`), every assumption and why it holds (naming the `vault_solvent` step rules where it is assumed), what narrowing to an accounting function costs where you did that; every summary; the functions the prover treated as external; for every expected failure the counterexample values, how the pre-state is reached through the program's instructions (or why it cannot be), and WHO ACTS (each call's signer, whether it is an authority the vault records, which accounts the caller chose, what any external program had to do); every job link with its outcome; jobs and minutes used; and a section "Requests for the barrier" (possibly empty).
4. As the very LAST step, create the empty file `/home/user/certora-vault-tutorial/certora/properties/redemption.done-round1`.

Your final message: a table of rule → verdict, the last full job link, jobs and minutes used, expected failures with one line each, skips, and requests. Be factual: if something did not verify, say so with the output.
