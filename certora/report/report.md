# Vault program: interim verification report

**Status: nothing is proved yet.** No prover job has run. Certora's Solana platform tools (v1.53), which build the
program for the prover, could not be downloaded in the session that wrote this. The 95 rules type-check on the host;
none has been built for SBF, submitted, or reviewed by a judge. Treat every rule as a claim, not a result.

- Properties: 90 from the hosted property generator (commit 68eea87). 49 formalized as 95 rules, 11 skipped, 30 dropped.
  The property-to-rule maps, partial coverage and skip reasons are in `certora/properties/*.status.json`.
- Trusted parties assumed: admin, slash admin, upgrade authority, whoever sets up a vault.

## Defects reproduced by running the native code
These come from unit tests on the program's own functions, not from the prover. Trust class: `unprivileged`.

1. **`vault_deposit_assets_with_fee_exact` never updates the vault.** It returns an effect but does not call
   `mint_shares` or `add_token`. At 100 shares / 100 assets with a 1% fee, depositing 10,000 returns 9,900 shares and
   9,900 assets, and the vault still records 100 / 100. The handler would then move the tokens and mint the shares, so
   the books no longer match, and the next `update_reward` books the deposit as a reward for recorded shares.
   The function also accepts a deposit that yields 0 shares.
   Rules: `fee_exact_deposit_records_effect`, `increases_deposit_with_fee_exact`, `books_match_deposit_with_fee_exact`.
2. **One donated token can block deposits into an empty vault.** With 0 shares, sending 1 token to the assets account
   and calling the permissionless `update_reward` gives 0 shares / 1 asset. All four deposit functions then failed for
   every amount tried (1; 1,000; u64::MAX/2; u64::MAX), because shares are computed as `amount * 0 / 1`. From the
   source, only a slash back to 0 clears it. Rules: `deposit_live_when_no_shares`, `deposit_exact_live_when_no_shares`.
3. **`deposit` has no slippage protection** (the README's inflation attack). At 1 share / 1,000,001 assets, a deposit
   of 1,999,999 mints 1 share worth 1,500,000. Rule: `deposit_slippage_one_atom`.
4. **`deposit_exact` rounds the charge down,** so it dilutes holders by under one atom: at 2 shares / 3 assets it sells
   a share for 1 asset. Rules: `deposit_exact_charges_pro_rata`, `no_dilution_deposit_exact`.
5. **Fee rounding and rate.** A deposit of 99 at 1% pays no fee, so dust deposits avoid it. At 10% and a 1:1 rate the
   exact variant charges 90 for 900 shares where the other charges 100.
   Rules: `fee_deposit_fee_rounds_up`, `fee_exact_same_rate`.

## Seen in the source only (neither run nor proved)
- `deposit` and `deposit_exact` ignore `fee_bps`, so a fee can be avoided by choosing the other instruction. The guard is commented out.
- `process_deposit` has its self-transfer guard commented out. With a real token program the vault PDA would have to sign, so this looks like hardening.
- No loader checks that the vault account is owned by this program. The runtime rejects writes to accounts it does not own, which limits the impact.
- `process_slash` checks neither `assets_mint` nor that the destination differs from the vault account. `trusted_party`: needs the slash admin.
- `process_collect_fee` is not compiled: its file is not declared in `processor/mod.rs`. Nothing writes `fee_amount`.
- The program has no entrypoint, no vault creation, and SPL CPIs that are stubs. Rules use cvlr-solana's token models instead.

## Changes to the crate
- `cvlr` 0.4.1 to 0.6.4 and `cvlr-solana` 0.4.4 to 0.4.7 (`certora/analysis/dependency_moves.json`).
- `lib.rs` now gates `mod certora` on the `certora` feature. `certora-cvlr setup` needs this; without it the normal build fails.
- `setup` added one cargo feature per rule module, rewrote the two tuning files in `certora/envs`, and rewrote two `mod.rs` files.
  The tutorial's modules are declared again in both. Its rules type-check but have not been re-proved.

## To finish
Install the platform tools, then for each of `invariant_rules` (first), `deposits`, `fee_deposits`, `redemptions`,
`valuation` and `protocol`: `certora-cvlr prove . --component <module> --group-id <id>`, then triage and judge.
Re-running `setup` drops the tutorial's module declarations from both `mod.rs` files; add them back.
