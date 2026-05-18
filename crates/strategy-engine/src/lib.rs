//! Strategy engine — generates trading signals from feature vectors.
//!
//! Deterministic: same inputs → same outputs. No AI, no randomness.
//! All strategy decisions are auditable.

pub mod signal_generator;
pub mod strategies;

pub use signal_generator::*;
pub use strategies::Strategy;
pub use strategies::*;
