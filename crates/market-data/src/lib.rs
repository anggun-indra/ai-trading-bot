//! Market data crate — fetches, normalizes, and caches market data.
//!
//! Responsibilities:
//! - Fetch ticker, order book, trades from exchange
//! - Compute technical indicators (RSI, MACD, Bollinger, SMA/EMA)
//! - Maintain in-memory cache with TTL
//! - Feed feature vectors to strategy engine

pub mod indicators;
pub mod fetcher;
pub mod cache;

pub use indicators::*;
pub use indicators::{compute_rsi, compute_ema, compute_sma, compute_macd, compute_bollinger, compute_features};
pub use fetcher::*;
pub use cache::*;
pub use domain::types::FeatureVector;