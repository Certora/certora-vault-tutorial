//! The rules. One module per unit, each gated on its own cargo feature, so a
//! build selects exactly one unit's rules.
//! The ungated modules are compiled with every unit.

pub mod invariants;
#[cfg(feature = "certora_unit_deposits")]
pub mod deposits;
#[cfg(feature = "certora_unit_fee_deposits")]
pub mod fee_deposits;
#[cfg(feature = "certora_unit_invariant_rules")]
pub mod invariant_rules;
#[cfg(feature = "certora_unit_protocol")]
pub mod protocol;
#[cfg(feature = "certora_unit_redemption")]
pub mod redemption;
#[cfg(feature = "certora_unit_vault_maintenance")]
pub mod vault_maintenance;
