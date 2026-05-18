//! Core domain types, enums, and shared functionality.
//!
//! This crate is the foundation — no external exchange or DB dependencies.

pub mod config;
pub mod enums;
pub mod error;
pub mod types;

pub use config::AppConfig;
pub use enums::*;
pub use error::{Error, Result};
pub use types::*;
