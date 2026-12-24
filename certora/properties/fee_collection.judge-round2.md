ACCEPT

- C1 confirmed. `collect_fee_idempotent_second_call_zero` maps all three supporting rules, and its partial says the handler and transfer are not compiled.
- C2 confirmed. `collect_fee_vault_accounting_unchanged` has a partial: Vault fields only, mint supply and share accounts not covered, handler not compiled.

Checklist points 1 to 9: no issue. The rules are as judged in round 1, and all four are VERIFIED in fee_collection.2.res.

Commentary note, not blocking: none of the four rules reaches the token model, the PDA stand-in or the 256-bit arithmetic that the commentary lists as on the path.
