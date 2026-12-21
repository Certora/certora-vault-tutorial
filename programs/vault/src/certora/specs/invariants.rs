//! Structural invariants, assumed by every component's rules.
//!
//! This module is compiled into every component's build, so it also owns the
//! harness code the components share: the SPL Token stand-ins the program's CPI
//! wrappers are replaced with (`token_mocks`), and the `Nondet` and `CvlrLog`
//! impls for the program's types.

pub mod log;
pub mod nondet;
pub mod token_mocks;
