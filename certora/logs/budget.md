# Prover budget and hosted-run preferences

- Budget (Phase 0): 500 prover jobs, 5000 prover minutes, group id in `certora/logs/budget.json`.
  No amount was given by the user; these are the defaults.
- Hosted services: none used. A Solana proof drafts its properties locally, and no hosted run
  was requested.

## Counts

| When | Jobs used | Minutes used | Decision |
|---|---|---|---|
| Before Phase 5's first job | 0 | 0 | No job could be submitted: `CERTORAKEY` is not set in the session, and the session's network refuses `prover.certora.com`. One `prove` of `invariant_rules` was attempted to exercise the local build; it built and stopped before upload with "The environment variable CERTORAKEY does not contain a Certora key". |

`prover-cli --budget` was not run: it reads the job group from the same service.

## On resume

Run the count before the first job. Phase 5 (`invariant_rules`, 10 rules) goes first; if it
takes more than a quarter of the budget, say so before the components start. Then split what is
left among `deposits` (2 properties), `fee_deposits` (6), `redemption` (4), `reward_slash` (5)
and `protocol` (10), keeping back a tenth for the barrier and spending at most half in round 1.
