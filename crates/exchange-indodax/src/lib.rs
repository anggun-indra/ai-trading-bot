//! Exchange integration crate.
//!
//! Provides the `ExchangeClient` trait and implementations:
//! - `MockExchangeClient` — used in development and tests
//! - `IndodaxClient` — real Indodax adapter (behind feature flag)
//!
//! Rule: mock first, real later.

pub mod indodax;
pub mod mock;
pub mod trait_;
pub mod types;

pub use indodax::IndodaxClient;
pub use mock::MockExchangeClient;
pub use types::*;
