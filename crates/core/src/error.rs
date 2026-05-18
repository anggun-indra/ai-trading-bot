//! Common domain errors.

use thiserror::Error;

/// Domain-level error type for trading operations.
/// Used across all crates. Application errors use `anyhow`.
#[derive(Debug, Error)]
pub enum DomainError {
    #[error("invalid trading pair: {0}")]
    InvalidPair(String),

    #[error("order not found: {0}")]
    OrderNotFound(String),

    #[error("signal not found: {0}")]
    SignalNotFound(String),

    #[error("insufficient balance: need {need}, have {have}")]
    InsufficientBalance { need: String, have: String },

    #[error("price out of range: {0}")]
    PriceOutOfRange(String),

    #[error("position not found: {0}")]
    PositionNotFound(String),

    #[error("risk limit exceeded: {0}")]
    RiskLimitExceeded(String),

    #[error("exchange error: {0}")]
    ExchangeError(String),

    #[error("invalid order side: {0}")]
    InvalidOrderSide(String),

    #[error("invalid execution mode: {0}")]
    InvalidExecutionMode(String),
}
