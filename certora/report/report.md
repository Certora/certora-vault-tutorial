# Verification report: certora_vault_tutorial (interim)

**Status: nothing is proved yet.** The run reached the first prover job and stopped there. The
rules are written and type-check against the program, and no rule has a verdict, because the
session that wrote them could not reach the Certora cloud prover:

- `CERTORAKEY` is not set in the session's environment.
- The session's network refuses `prover.certora.com`.

Every outcome below is therefore UNKNOWN. Nothing in this document is a verification result.

| | |
|---|---|
| Target | Solana program `certora_vault_tutorial` (`programs/vault`), `solana-program` 1.18, no framework |
| Design document | `README.md` |
| Phases done | 0 preflight, 1 design document, 2 component analysis, 3 setup, 4 properties |
| Phase 5 (shared invariants) | written and type-checked, not proved |
| Phase 6 (rules) | round 1 drafted for all five components and type-checked; no prover run, no judge pass |
| Phase 7 | this interim report |
| Properties | 28, in 5 components plus the shared invariant |
| Rules | 118 (116 for properties, 2 that check the verification build's arithmetic) |
| Prover budget | 0 of 500 jobs, 0 of 5000 minutes |
| Hosted services | none used |

## Properties

† marks a property whose rules check only part of it; the part left out is listed under
"Partial coverage".

### Solvency and accounting integrity

The vault never owes more shares than it has assets, and its records match the token accounts: every handler moves exactly what it records.

| Property | Sort | Component | Handlers | Rules | Outcome |
|---|---|---|---|---|---|
| `vault_solvent` † | invariant | invariant_rules | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact`, `redeem_shares`, `update_reward`, `slash` | 8 | UNKNOWN |
| `vault_consistent_with_token_accounts` | invariant | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact`, `redeem_shares`, `update_reward`, `slash` | 7 | UNKNOWN |
| `deposit_takes_exactly_what_it_credits` | safety property | deposits | `deposit`, `deposit_exact` | 3 | UNKNOWN |
| `fee_deposit_takes_exactly_what_it_credits` | safety property | fee_deposits | `deposit_with_fee`, `deposit_with_fee_exact` | 2 | UNKNOWN |
| `redeem_pays_exactly_what_it_records` | safety property | redemption | `redeem_shares` | 1 | UNKNOWN |
| `slash_moves_exactly_the_recorded_amount` | safety property | reward_slash | `slash` | 1 | UNKNOWN |
| `reward_sync_sets_assets_to_account_balance` | safety property | reward_slash | `update_reward` | 1 | UNKNOWN |
| `reward_and_slash_leave_shares_unchanged` | safety property | reward_slash | `update_reward`, `slash` | 2 | UNKNOWN |

### Share pricing and rounding

Conversions round in the vault's favor, no handler but the slash dilutes holders, and neither a depositor nor a redeemer loses more than rounding dust.

| Property | Sort | Component | Handlers | Rules | Outcome |
|---|---|---|---|---|---|
| `no_dilution_except_slash` | safety property | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact`, `redeem_shares`, `update_reward` | 6 | UNKNOWN |
| `depositor_rounding_loss_at_most_one_atom` | safety property | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact` | 4 | UNKNOWN |
| `redeem_pays_proportional_claim_rounded_down` | safety property | redemption | `redeem_shares` | 1 | UNKNOWN |
| `deposit_never_takes_more_than_offered` | safety property | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact` | 4 | UNKNOWN |

### Profitable sequences

No sequence of calls lets a caller take value from other holders: inflation by the first depositor, a deposit-redeem round trip, or a deposit just before a reward sync.

| Property | Sort | Component | Handlers | Rules | Outcome |
|---|---|---|---|---|---|
| `first_depositor_inflation_not_profitable` † | attack vector | deposits | `deposit`, `deposit_exact`, `update_reward`, `redeem_shares` | 2 | UNKNOWN |
| `deposit_then_redeem_returns_no_more_than_deposited` † | attack vector | redemption | `deposit`, `deposit_exact`, `redeem_shares` | 2 | UNKNOWN |
| `reward_not_capturable_by_late_depositor` † | attack vector | reward_slash | `deposit`, `update_reward`, `redeem_shares` | 1 | UNKNOWN |

### Fees

The fee charged is the configured rate of what the depositor paid, never more and never skipped, and a zero rate leaves the deposit unchanged.

| Property | Sort | Component | Handlers | Rules | Outcome |
|---|---|---|---|---|---|
| `fee_never_exceeds_configured_rate` | safety property | fee_deposits | `deposit_with_fee`, `deposit_with_fee_exact` | 2 | UNKNOWN |
| `fee_not_undercharged` † | safety property | fee_deposits | `deposit_with_fee`, `deposit_with_fee_exact` | 2 | UNKNOWN |
| `nonzero_fee_rate_charges_nonzero_fee` † | safety property | fee_deposits | `deposit_with_fee`, `deposit_with_fee_exact` | 2 | UNKNOWN |
| `zero_fee_rate_matches_feeless_deposit` † | safety property | fee_deposits | `deposit_with_fee`, `deposit_with_fee_exact`, `deposit`, `deposit_exact` | 2 | UNKNOWN |
| `fee_computation_never_blocks_valid_deposit` † | safety property | fee_deposits | `deposit_with_fee`, `deposit_with_fee_exact` | 3 | UNKNOWN |

### Authority and account validation

Only the right signer acts, every account is the one the vault names, the vault account is the program's own, and token calls go to the SPL Token program.

| Property | Sort | Component | Handlers | Rules | Outcome |
|---|---|---|---|---|---|
| `only_slash_admin_can_slash` | safety property | reward_slash | `slash` | 1 | UNKNOWN |
| `user_operations_require_signature` | safety property | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact`, `redeem_shares` | 5 | UNKNOWN |
| `accounts_match_vault_record` | safety property | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact`, `redeem_shares`, `update_reward`, `slash` | 20 | UNKNOWN |
| `vault_account_owned_by_program` | safety property | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact`, `redeem_shares`, `update_reward`, `slash` | 7 | UNKNOWN |
| `token_cpi_targets_spl_token_program` | safety property | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact`, `redeem_shares`, `slash` | 6 | UNKNOWN |
| `vault_asset_account_not_usable_as_user_account` | attack vector | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact`, `redeem_shares` | 5 | UNKNOWN |

### Availability

Deposits and redemptions that should succeed can.

| Property | Sort | Component | Handlers | Rules | Outcome |
|---|---|---|---|---|---|
| `share_holder_can_redeem` † | safety property | redemption | `redeem_shares` | 3 | UNKNOWN |
| `deposit_possible_with_no_shares_outstanding` † | safety property | protocol | `deposit`, `deposit_exact`, `deposit_with_fee`, `deposit_with_fee_exact`, `update_reward` | 13 | UNKNOWN |
## Findings

None can be reported: a finding is a rule the prover violated, with a counterexample that was
read and judged real, and no rule has run.

## What reading the code suggests (not prover results)

These came up while reading the source to write the properties. Each has a rule that will test
it. They are listed so that a reader knows what to look at first, and they are not verdicts.

- `process_deposit_with_fee_exact` transfers assets and mints shares but never writes the vault:
  `vault_deposit_assets_with_fee_exact` computes the effect and calls neither `mint_shares` nor
  `add_token`. Rules: `vault_consistent_with_token_accounts_process_deposit_with_fee_exact`,
  `fee_deposit_takes_exactly_what_it_credits_process_deposit_with_fee_exact`.
- `process_deposit` does not refuse the vault's own asset account as the depositor's source; the
  check is commented out, and the other three deposit handlers have it. Rule:
  `vault_asset_account_not_usable_as_user_account_process_deposit`. Whether a counterexample is a
  defect of the program or of the token stand-in, which checks no authority, has to be read off
  the counterexample.
- No handler checks that the vault account is owned by the program; the loader's comment says
  "owned by vault program" and the code does not. Rules: `vault_account_owned_by_program_*`.
- `vault_deposit_assets_exact` charges `floor(shares * assets / total shares)`, which rounds in
  the depositor's favor. The tutorial's own `ci/expected.json` expects its no-dilution rule to
  fail at `process_deposit_exact`. Rule: `no_dilution_except_slash_process_deposit_exact`.
- A vault with no shares and positive recorded assets, which a reward sync on an empty vault
  produces, converts every deposit to zero shares, and `mint_shares` refuses zero. Rules:
  `deposit_possible_with_no_shares_outstanding_*`.
- The fee rounds down, so a small enough deposit pays no fee at a non-zero rate; the tutorial's
  `ci/expected.json` expects that rule to fail too. Rules:
  `nonzero_fee_rate_charges_nonzero_fee_*`.
- The exact fee deposit computes the fee on the net amount, the plain one on the gross amount.
  Rules: `fee_not_undercharged_*`.
- `process_collect_fee` is not compiled: `processor/mod.rs` does not declare the module, and the
  file has no imports. `Vault.fee_amount` is never written. No rule can reach it.
- The CPI wrappers in `processor/spl_token_utils.rs` are empty functions that return `Ok` in the
  ordinary build. The program as shipped moves no tokens; every rule about a balance is about the
  token stand-in that replaces them under the `certora` feature.

## Partial coverage

- `vault_solvent` (invariant_rules): The base case is the program's constructor, Vault::new. No instruction creates a Vault, so that the vault a real initializer writes is solvent is assumed, not proved.
- `first_depositor_inflation_not_profitable` (deposits): The sequence is driven on the accounting functions the handlers call on the vault record (vault_deposit_assets, vault_deposit_assets_exact, vault_update_reward, vault_redeem_shares), not on the four handlers with their accounts. The token movements are the arithmetic in the rule; that each handler moves exactly what its accounting function returns is the subject of the *_takes_exactly_* and redeem_pays_exactly_* properties.
- `fee_not_undercharged` (fee_deposits): Not checked where the fee account is the depositor's own asset account or the vault's asset account (assumed distinct keys; see the commentary).
- `nonzero_fee_rate_charges_nonzero_fee` (fee_deposits): Not checked where the fee account is the depositor's own asset account or the vault's asset account (assumed distinct keys; see the commentary).
- `zero_fee_rate_matches_feeless_deposit` (fee_deposits): Compared on the accounting functions (the effect each returns and the vault's totals), not on the handlers' token movements.
- `fee_computation_never_blocks_valid_deposit` (fee_deposits): The never-errors rule is about FeeBps::apply for every amount and every accepted rate. At the handlers, the two probes show only that some fee deposit succeeds.
- `deposit_then_redeem_returns_no_more_than_deposited` (redemption): Driven on the accounting functions (vault_deposit_assets or vault_deposit_assets_exact, then vault_redeem_shares), not on the handlers with their accounts.
- `share_holder_can_redeem` (redemption): The rule shows the handler never returns an error under the stated conditions, and the probe that some such redemption succeeds. An execution in which a loader guard panics, or in which the token stand-in drops a burn or transfer whose source balance is too small, never reaches the assertion, so success for every such input is not shown.
- `reward_not_capturable_by_late_depositor` (reward_slash): Driven on the accounting functions (vault_deposit_assets, vault_update_reward, vault_redeem_shares), not on the handlers with their accounts.
- `deposit_possible_with_no_shares_outstanding` (protocol): An existence claim checked with reachability probes: a reached probe shows one deposit that succeeds, not that every deposit does.

## Skipped properties

None. Stated in Phase 4 as having no rule, with the reason, in
`certora/analysis/phase4_classes.md`: PDA derivation (a syscall the prover leaves
unconstrained; the identity of both PDAs is covered by key equality), and who bears a slash when
a holder redeems first (decided off chain, and the README states no intended attribution).

## What limits confidence, once the rules have run

- **The token model.** The stand-ins move amounts and check no authority, owner, mint or frozen
  state. A transfer between two accounts with the same key moves nothing. A transfer or burn from
  an account that holds too little is dropped from the analysis instead of failing. Two nondet
  accounts can carry one key with separate data, which the runtime never produces.
- **The arithmetic.** Under the `certora` feature `mul_div_floor` and `mul_div_ceil` are computed
  by `utils::math::math_certora`. Two rules check that it agrees with the shipped
  `math_native`. Until they verify, every verdict through a conversion is about the stand-in.
- **Panicking guards.** Under the `certora` feature the program's `require!` macros panic instead
  of returning an error (`utils/guards.rs`). Rejections are therefore stated as "success implies
  the condition", and a rule of the form "this call succeeds" shows only that it never returns
  an error.
- **No initializer.** No instruction creates a vault. The base case of `vault_solvent` is
  `Vault::new`, and that a real initializer writes a solvent vault with sane keys is assumed.
- **Bare assumptions.** `fee_not_undercharged_*` and `nonzero_fee_rate_charges_nonzero_fee_*`
  assume the fee account's key differs from the depositor's and the vault's asset accounts.
  `first_depositor_inflation_not_profitable_*` starts from an empty vault, as the property says.
- **Summaries, optimistic loops:** none. `loop_iter` is 2.
- **Property classes with no property for any component:** lifecycle (the vault has no states,
  pause or close), closing and resizing (no handler does either), unchecked arithmetic
  (`overflow-checks = true` and checked operations throughout), undeclared accounts (none read),
  what a callee can do with the accounts (the only callee is the SPL Token program).
- **Review.** The rule modules have not been through the judge pass.

## Changes made to the crate

All on branch `claude/magical-darwin-lam158`.

- **Dependency move** (`certora/analysis/dependency_moves.json`): `cvlr` 0.4.1 to 0.6.4 and
  `cvlr-solana` 0.4.4 to 0.4.7 in the workspace `Cargo.toml` and `Cargo.lock`, because `setup`
  supports only those releases. Both are verification-only dependencies; no other crate changed
  version. A property proved here is a property of the build with these releases.
- **Setup** (`certora/logs/setup.log`): `programs/vault/src/certora/mod.rs`, `specs/mod.rs`,
  `envs/cvlr_inlining.txt` and `envs/cvlr_summaries.txt` rewritten; six rule modules created;
  six `certora_unit_*` features added to `programs/vault/Cargo.toml`.
- **The tutorial's earlier harness.** Its rule files under `specs/{access_control, fees,
  inflation_attack, integrity, no_dilution, solvency, vault_consistency}`, `specs/base*.rs` and
  `specs/utils_math.rs`, and its `confs/`, `ci/`, `just/` and `scripts/` are still on disk and
  are no longer compiled or runnable on this branch. `mocks/processor.rs`, `nondet.rs` and
  `log.rs` moved, unchanged but for one constant, to `specs/invariants/`.
- **Source edits** (`certora/analysis/source_edits.json`): `lib.rs` gates `pub mod certora` on
  the `certora` feature; `processor/spl_token_utils.rs` points its five `mock_fn` paths at the
  moved stand-ins; `utils/math.rs` makes the verification-only arithmetic fail on a zero divisor
  as the shipped arithmetic does. None changes the ordinary build's behavior.

## How to resume and re-run

In a session whose environment has `CERTORAKEY` set and allows `prover.certora.com`, run the
skill again: it reuses the artifacts under `certora/` and continues at the Phase 5 gate.
`certora/logs/toolchain.md` has the toolchain commands that worked here. By hand, with the group
id of `certora/logs/budget.json`:

```bash
certora-cvlr prove . --component invariant_rules --group-id <group_id>
```

```bash
certora-cvlr wait <link> --for 480
```

and the same for `deposits`, `fee_deposits`, `redemption`, `reward_slash` and `protocol`, once
every rule of `invariant_rules` is VERIFIED. No component needs a setting beyond the defaults.
