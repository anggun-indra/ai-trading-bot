//! Core utilities and shared types for the trading bot.
//!
//! This crate provides:
//! - Common error types
//! - Result type aliases
//! - Logging utilities
//! - Testing helpers
//! - Constants

pub mod error;
pub mod result;

pub use error::*;
pub use result::*;

/// Bot version — embedded from Cargo.toml at compile time.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Default trading pairs for Indodax.
pub const DEFAULT_PAIRS: &[&str] = &[
    "btc_idr",
    "eth_idr",
    "usdt_idr",
    "bnb_idr",
    "sol_idr",
    "xrp_idr",
    "ada_idr",
    "doge_idr",
    "matic_idr",
    "dot_idr",
];

/// Maximum signal age before expiration (5 minutes).
pub const SIGNAL_EXPIRY_SECS: i64 = 300;

/// Journal retention days (30 days).
pub const JOURNAL_RETENTION_DAYS: i32 = 30;

#[cfg(test)]
pub mod test {
    //! Testing utilities.

    use rust_decimal::Decimal;

    /// Create a test price in IDR.
    pub fn idr(value: i64) -> Decimal {
        Decimal::new(value, 0)
    }

    /// Create a test quantity.
    pub fn qty(value: i64, scale: u32) -> Decimal {
        Decimal::new(value, scale)
    }
}
