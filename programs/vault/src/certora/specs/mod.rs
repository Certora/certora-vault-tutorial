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
#[cfg(feature = "certora_unit_redemptions")]
pub mod redemptions;
#[cfg(feature = "certora_unit_valuation")]
pub mod valuation;

// The tutorial's own rules, re-declared after `certora-cvlr setup` rewrote this file.
pub mod access_control;
pub mod base;
pub mod base_processor;
pub mod fees;
pub mod inflation_attack;
pub mod integrity;
pub mod no_dilution;
pub mod solvency;
pub mod utils_math;
pub mod vault_consistency;
