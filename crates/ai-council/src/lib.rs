//! AI Council — multi-agent review of trading signals.
//!
//! Architecture:
//! - `Agent` trait defines each council member
//! - `Council` orchestrates review and collects votes
//! - `MockCouncil` for development (no API calls)
//! - `AnthropicCouncil` for real LLM-powered review
//!
//! AI council NEVER directly executes trades.

pub mod agents;
pub mod council;

pub use agents::*;
pub use council::*;
