ACCEPT

Checked against job 8dec27e4 (`certora/logs/rs4.out`): 11 VERIFIED, 6 VIOLATED, equal to the status file and to rs3. The job's source snapshot has the same `reward_slash.rs`, shared specs and program sources as the working tree, and it ran with `rule_sanity: basic`.

**Round 1 blocking issues: all resolved.**
- B1: the status now says that plain `transfer` takes no mint, that the slash succeeds with any account passed as the mint, and what SPL Token still checks. Correct.
- B2: the slash is gone from the actors.
- B3: both slash rules assert sums with `exact(...)`, so a record or balance that moves the wrong way, or wraps, now fails. Both VERIFIED. This covers "fails without wrapping" for `amount > Vault.assets`.
- B4: `partial` discloses the violated recorded-account part and the uncovered PDA and signer seeds.
- B5: `partial` and commentary say that the handler's success is reached in the model only.

**Points of judge.md**
1. Code under test: no issue; unchanged.
2. Vacuity and over-assumption: no issue; unchanged.
3. Assertion against property: no issue.
4. Coverage: no issue; 13 titles mapped, gaps stated.
5. Loops: no issue.
6. Satisfy rules: no issue.
7. `clog!`: no issue.
8. Expected failures: no issue. The rs3 counterexamples match the stated values (donation 1, assets 4925 to 4926; amount 0).
9. Granularity: no issue.

**Correction to round 1.** I suggested saying that anyone can slash zero on a forged vault. That was wrong: `check_vault` requires the forged key's PDA, and no token account can exist there, because only the program could sign its creation. Keeping "the slash admin" is right, and so is the `prover limitation` marking in protocol.

**Report (`certora/report/report.md`)**
- F10: accurate.
- F11: accurate, including the actors and the four rules.
- "Changes to the crate": accurate for the crate. The `Cargo.lock` diff only adds lines.
- "What limits confidence": accurate, with the three wording notes below.

**Blocking issues:** none.

**Non-blocking (text only)**
- `update_reward_credits_once_per_epoch`, actors: the status says "any signer"; the commentary correctly says the update needs no signature. Align the status.
- "What limits confidence" leaves out a limit the commentaries state: two account entries with equal keys keep separate data in the model.
- "No summaries" should read "no summaries added": the stock CVLR summaries are active, and the unconstrained derived address is one of them.
- "No rule checks a PDA or a bump" is too broad: `*_keeps_configuration` compares the stored bumps. Say "no rule checks that an address is the right PDA".
