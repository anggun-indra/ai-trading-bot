//! Market data crate — fetches, normalizes, and caches market data.
//!
//! Responsibilities:
//! - Fetch ticker, order book, trades from exchange
//! - Compute technical indicators (RSI, MACD, Bollinger, SMA/EMA)
//! - Maintain in-memory cache with TTL
//! - Feed feature vectors to strategy engine

pub mod cache;
pub mod fetcher;
pub mod indicators;

pub use cache::*;
pub use domain::types::FeatureVector;
pub use fetcher::*;
pub use indicators::*;
pub use indicators::{
    compute_bollinger, compute_ema, compute_features, compute_macd, compute_rsi, compute_sma,
};
