REJECT

## Required changes
R1. `deposit_then_redeem_round_trip_no_profit` / `rule_round_trip_redeem_then_deposit`: the rule excludes the full exit (`cvlr_assume!(vault.num_shares() > 0)` after the redemption). The property says "Redeeming s shares and immediately depositing the proceeds yields at most s shares", from any consistent state, and it is FALSE in the excluded case: shares 4, assets 6 (solvent, reachable): redeem 4 -> 6 assets, vault 0/0; deposit 6 -> 6 shares > 4. The only trace is a code comment; `partial` names only deposit_with_fee_exact and the commentary is silent, so a false clause reads as verified.
   Fix: say in `partial` and in the commentary that the clause does not hold after a full exit, with these values, and that it is no profit in assets (the 6 shares are worth 6). A rule for the full-exit case asserting no gain in assets would be better still.
R2. Same property, clause "does not lower the other holders' assets per share": no mapped rule asserts it and `partial` does not say so. For deposit and deposit_exact it follows from paid-out <= assets_to_vault (assets_to_fee is 0). For deposit_with_fee the rule only bounds the payout by assets_to_vault + assets_to_fee, which allows the fee part to come out of the other holders' assets.
   Fix: assert `r.assets_to_user <= d.assets_to_vault` in the round_trip macro (stronger for all three variants, should verify), or state the gap in `partial` and cite rule_share_price_deposit_with_fee and rule_share_price_redeem_shares (protocol, both VERIFIED).

## Checklist
1. Code under test: no issue. Rules drive process_redeem_shares, vault_redeem_shares, vault_deposit_* and Vault::convert_shares_to_assets, all program code. The token stand-ins move balances. They are named in the commentary. The zero-divisor edit in math_certora matches checked_div in math_native. The arithmetic stand-in is the exact floor.
2. Vacuity / assumptions: apart from R1, no issue. `solvent` has a base case and a step per writer, all VERIFIED. The jobs ran with rule_sanity basic. require! panics do not prune the Err paths of vault_redeem_shares (it uses ok_or only), so the is_ok/is_err rules are meaningful. amount <= Vault.shares is explained.
3. Assertion strength: R2. The rest match their property or a declared part of it.
4. Coverage: all 11 properties mapped. See R1, R2 and the notes.
5. Loops: no issue, optimistic_loop not used.
6. Satisfy rules: no issue. Both are probes beside assertion rules. rule_probe_redeem_handler_succeeds crosses the token model, so it is a reachability check for the harness, not a witness for the deployed code.
7. clog: rule_redeem_rejects_vault_as_destination and rule_redeem_from_empty_vault_refused log nothing; both verify, so no issue now.
8. Expected failures: none. R1 is a failing clause that was assumed away and not reported.
9. Granularity: rule_redeem_burns_exactly_and_pays_pro_rata serves two properties; acceptable while green.

## Notes (not blocking)
- redeem_burns_exactly_amount_shares: "No other share account changes" is not asserted and has no `partial` entry.
- redeem_rejects_aliased_account_roles: "type checks" is imprecise. user_shares_account == vault assets account, or == user_assets_account, are all token accounts; the refusal comes from the mint match, given a vault account of assets_mint.
- split_redemption: monotonicity in assets is left out without a reason; it is a short rule over convert_shares_to_assets. Monotonicity in amount does follow from the split rule.
- no_panic: redeem_shares(0) leaving state unchanged is checkable. By reading, VaultInfo::get panics on account data shorter than Vault, so the property is false there; worth saying.
- every_holder_can_redeem_all_shares: "The accounting step." should say that the token side is rule_backed_redeem_shares (protocol) and that account checks are not covered.
