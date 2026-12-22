# Prover budget log

Budget: 500 jobs, 5000 minutes. Group id in budget.json. No hosted services (PropGen, Timeout Resolver) apply to a Solana target; none were used.

| point | used jobs | used min | left jobs | left min | decision |
|---|---|---|---|---|---|
| Before Phase 5 | 0 | 0 | 500 | 5000 | invariant_rules allowance: 8 jobs, 240 min |
| After Phase 5 / before Phase 6 round 1 | 3 | ~72 (one job still running, counted at 30) | 497 | ~4928 | Phase 5 used under 2% of the budget (well under a quarter). Round 1 may spend at most half of what is left; allowance per component: 8 jobs, 300 min (5 components = 40 jobs, 1500 min), a tenth kept back for the barrier. |
| Barrier after round 1 | 34 | 597 | 466 | 4403 | Round 1 used per unit (jobs/min): deposits 6/110, fee_deposits 6/117, redemption 6/89, vault_maintenance 5/96, protocol 8/129; nobody overran (allowance 8/300). 12% of the minutes are spent. The 25-minute default job limit cut several full runs (fee_deposits job 6, protocol job 8, the invariant re-run); from here `AUTOPROVER_GLOBAL_PROVER_TIMEOUT=3600` is set in the wrapper, which changes how long a job may run and nothing about what a verdict means. Round 2: all five components reopen (the barrier changed the program source under them); allowance per component 8 jobs, 480 min (a full run may now take up to 60); the barrier keeps 1 job for the invariant re-run and a tenth of the rest. |
| Before round 2 generation | 36 | ~660 | 464 | ~4340 | All five components were rejected by their round-1 judges (none for unsoundness; coverage, markings and rules dropped for the old 25-minute limit). Round 2 allowance per component: 8 jobs, 480 min (2400 of the ~4340 left); invariant_rules re-run: 2 more jobs at the barrier. |
