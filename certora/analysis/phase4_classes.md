# Property classes considered (one local round over the generated list)
The local round added no property: each class below is already covered by a generated one or not exposed.
- Value conservation: books_match_* (protocol), fee_deposit_conserves_value.
- Change in value over time / going first: deposit_slippage_one_atom, donation_no_gain_*, deposit_before_sync_earns_nothing. No minimum-out argument exists on any instruction.
- Rounding: deposit_share_formula, deposit_exact_charges_pro_rata, redeem_payout_pro_rata, fee_*_rounds_up.
- Empty state / first participant: deposit_live_when_no_shares, no_shares_state_is_reachable, donation rules.
- Who signed / which account / who owns it: *_binds_accounts, slash_only_by_slash_admin, genuine_vault_*.
- PDA origin: partial, because create_program_address is summarized.
- Which program a CPI calls, closing or resizing accounts, remaining accounts: not exposed. CPIs are stubs, nothing closes or resizes, and no account beyond the declared ones is read.
- Unchecked arithmetic: overflow-checks is true and the code uses checked operations.
- Two roles, one account: self-transfer rules for deposits, fee deposits, redemption and slash.
## invariant_rules
Solvency (shares <= assets) is the only shared invariant. "fee_amount is 0" also holds, but no rule needs it.
