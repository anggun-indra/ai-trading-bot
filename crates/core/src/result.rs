//! Result type aliases for domain operations.

use super::error::DomainError;

/// Domain result type — for use in all domain crates.
pub type Result<T> = std::result::Result<T, DomainError>;
