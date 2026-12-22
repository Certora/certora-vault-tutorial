//! Certora verification harness.
//!
//! Compiled only under the `certora` feature, which `lib.rs` gates this module on.

pub mod specs;

// The tutorial's own harness, re-declared after `certora-cvlr setup` rewrote this file.
pub mod constants;
pub mod log;
pub mod mocks;
pub mod nondet;
