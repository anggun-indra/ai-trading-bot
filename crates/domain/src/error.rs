//! Shared error types using thiserror.
//!
//! Each crate defines its own errors extending the core Error.

use thiserror::Error;

/// Core error type — root of all domain errors.
#[derive(Debug, Error)]
pub enum Error {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("invalid parameter: {0}")]
    InvalidParam(String),

    #[error("exchange error: {0}")]
    Exchange(String),

    #[error("risk rejected: {0}")]
    RiskRejected(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("internal error: {0}")]
    Internal(String),

    #[error("mode violation: {0}")]
    ModeViolation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Redis error: {0}")]
    Redis(#[from] redis::RedisError),

    #[error("DB error: {0}")]
    Db(#[from] sqlx::Error),
}

/// Result alias using core Error.
pub type Result<T> = std::result::Result<T, Error>;
