//! Indodax AI Trading Bot — Worker
//!
//! Background worker that:
//! - Periodically fetches market data
//! - Generates trading signals
//! - Reviews with AI council
//! - Executes via paper executor
//! - Records to journal
//! - Responds to graceful shutdown

// All logic is in main.rs (binary entry point).
// This lib.rs is intentionally minimal.
