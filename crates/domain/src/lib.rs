//! Core domain types, enums, and shared functionality.
//!
//! This crate is the foundation — no external exchange or DB dependencies.

pub mod error;
pub mod types;
pub mod enums;
pub mod config;

pub use error::{Error, Result};
pub use types::*;
pub use enums::*;
pub use config::AppConfig;