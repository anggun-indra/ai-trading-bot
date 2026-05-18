//! Risk engine — deterministic trade risk validation.
//!
//! Has veto power over all trade decisions. Every check is logged.
//! Rule: reject fast, approve only when all conditions pass.

pub mod checker;
pub mod position_sizing;

pub use checker::*;
pub use position_sizing::*;
