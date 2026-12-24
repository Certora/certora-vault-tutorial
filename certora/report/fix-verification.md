# Verification of the fixes for F1 and F2

`report.md` describes the vault before these fixes. Both findings are fixed.

## Changes to the program

- **F1:** `vault_deposit_assets_with_fee_exact` now calls `mint_shares` and `add_token`. It also charges for the shares rounded up. Rounding down, as `vault_deposit_assets_exact` does, would have carried F7 into this handler, which the first re-run showed.
- **F2:** shares are priced as `(assets + 1) / (shares + 1)`, that is, with one virtual share and one virtual asset. A donation then costs the attacker at least what the attack can return.

## Results

131 rules: 109 verified, 22 violated. Every violated rule belongs to a finding that was not part of this fix.

| Module | Verified | Violated | Job |
|---|---|---|---|
| deposits | 38 | 10 | https://prover.certora.com/output/60724/905e4d3f24c34ffaae7b3cff9aeae74a |
| redemption | 16 | 0 | https://prover.certora.com/output/60724/99f395daca784d538effc74b570c086d |
| rewards_slashing | 8 | 3 | https://prover.certora.com/output/60724/04892d8a3e0d41219f301947c58fb780 |
| fee_collection | 4 | 0 | https://prover.certora.com/output/60724/584eda135cd444ad9d1e8b589185a559 |
| protocol | 30 | 9 | https://prover.certora.com/output/60724/ffda0eaffd61494b90ce72fbd56cb4ad |
| invariant_rules | 13 | 0 | https://prover.certora.com/output/60724/67334d0fb04f4a2b9b03a94c5aae228b |
| tutorial CI rules | 44 of 44 as in `ci/expected.json` | | https://prover.certora.com/output/60724/6afc60cebb904f038459a7b0c65c0dfc |

| Finding | Status |
|---|---|
| F1 | Fixed. All its rules verify except `rule_zero_fee_equivalent_exact`, which now differs only because `deposit_exact` still rounds down (F7). |
| F2 | Fixed. No profit from any vault priced 1:1, for all four deposit variants. |
| F3 | Reduced. An empty vault holding a donation of D now accepts every deposit above D (`rule_deposit_above_donation_accepted`). Smaller ones can still be refused. |
| F9 | Fixed as part of F1. |
| F4 to F8, F10 to F14 | Unchanged and still open. |

## How the F2 result is put together

- Plain deposit: `rule_inflation_attack` in the tutorial's rules (was violated, now verified).
- `deposit_with_fee`: `rule_fee_deposit_is_plain_deposit_of_net` shows it affects the vault as a plain deposit of the net amount.
- The two exact variants: `rule_inflation_any_par_vault_deposit_exact` and `rule_inflation_any_par_vault_deposit_with_fee_exact`.
- `rule_virtual_price_math_matches_native` shows that the prover's arithmetic for the new round-down price equals the deployed u128 code. The round-up version was not compared.

## Consequences of the new price

- An attacker cannot profit, but can still spend their own money to make a victim lose some. A plain depositor's rounding loss stays below one share's price (`rule_deposit_loss_below_one_share`). A minimum-shares argument would let users refuse such a deposit.
- When every holder leaves a vault that has earned rewards, up to `assets / (shares + 1)` stays behind (`rule_full_exit_leaves_at_most_one_share_part`). That is negligible with many shares, and nothing stays behind at a 1:1 price.

## Rules that were restated

These rules had the old price formula written into them, so they failed on the fixed code and were changed to the new one:

- Ours: `rule_shares_to_assets_is_floor`. `rule_full_exit_empties_vault` became `rule_full_exit_leaves_at_most_one_share_part`, and `rule_share_price_*` became `rule_redemption_value_*`.
- Tutorial: the no-dilution rules and `rule_inflation_max_loss`. In `ci/expected.json`, `rule_inflation_attack` is now expected to succeed.

The restated and new rules have not been through the independent review that the first set had.

## Tests

`programs/vault/tests/deposit_fixes.rs` has 7 regression tests. All pass on the fixed code. Six of them were also run on the old code, and all six failed there.
