//! The rules. One module per unit, each gated on its own cargo feature, so a
//! build selects exactly one unit's rules.
//! The ungated modules are compiled with every unit.

pub mod invariants;
#[cfg(feature = "certora_unit_deposit")]
pub mod deposit;
#[cfg(feature = "certora_unit_fee")]
pub mod fee;
#[cfg(feature = "certora_unit_invariant_rules")]
pub mod invariant_rules;
#[cfg(feature = "certora_unit_protocol")]
pub mod protocol;
#[cfg(feature = "certora_unit_redeem")]
pub mod redeem;
#[cfg(feature = "certora_unit_reward_slash")]
pub mod reward_slash;
