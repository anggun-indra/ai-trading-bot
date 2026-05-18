//! Execution engine — routes order to paper or live execution.
//!
//! Never executes without passing through risk engine first.

pub mod executor;
pub mod mode;

pub use executor::*;
pub use mode::*;
