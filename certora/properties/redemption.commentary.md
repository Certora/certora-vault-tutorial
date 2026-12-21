# redemption: commentary (round 1 draft, not yet proved)

Module: `programs/vault/src/certora/specs/redemption.rs`.

## What each rule drives

| Rule | Drives |
|---|---|
| `redeem_pays_exactly_what_it_records` | `crate::processor::process_redeem_shares` |
| `redeem_pays_proportional_claim_rounded_down` | `crate::processor::process_redeem_shares` |
| `deposit_then_redeem_returns_no_more_than_deposited_deposit` | `crate::operations::vault_deposit_assets`, `vault_redeem_shares` |
| `deposit_then_redeem_returns_no_more_than_deposited_deposit_exact` | `crate::operations::vault_deposit_assets_exact`, `vault_redeem_shares` |
| `share_holder_can_redeem_never_errors` | `crate::processor::process_redeem_shares` |
| `share_holder_can_redeem_reached` | `crate::processor::process_redeem_shares` (reachability probe) |
| `share_holder_can_redeem_error_reachable` | `crate::processor::process_redeem_shares` (error probe) |

## Assumptions

- `redeem_pays_exactly_what_it_records`: none.
- `redeem_pays_proportional_claim_rounded_down`,
  `deposit_then_redeem_returns_no_more_than_deposited_*`, the three `share_holder_can_redeem_*`
  rules: `vault_solvent` on the pre-state, the shared invariant. Its proof is
  `invariant_rules::vault_solvent_base_new` and the seven `vault_solvent_step_*` rules; this
  module's verdicts stand only if all of those verified.
- `share_holder_can_redeem_never_errors` and `_reached`: the conditions the property names. A
  positive amount at most the vault's recorded shares; the vault names two different mints
  (what `Vault::validate` requires); the vault asset account, asset mint and share mint are the
  ones the vault names; the authority signed; the token program is `spl_token::ID`; the
  redeemer's asset account is not the vault's. Each is a check the handler makes, restated so
  that the claim is "under exactly these conditions the redemption goes through".
- `share_holder_can_redeem_error_reachable`: more shares than the vault records.

## What the rules do not establish

See `partial` in the status file. The amount is bounded by the vault's recorded shares, not by
the share mint's supply or the holder's balance: whether recorded shares cover every share in
circulation is `vault_consistent_with_token_accounts` in `protocol`, and nothing here assumes
it.

## Token model

As in `deposits.commentary.md`. In particular a burn from an account that holds too few shares
is dropped from the analysis, so "the caller holds the shares" is supplied by the model, not
assumed by the rule.

## Summaries

None.

## Requests to the barrier

None.
