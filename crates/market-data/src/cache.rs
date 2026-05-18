//! Simple in-memory cache for market data with TTL.
//!
//! For production: replace with Redis-based cache.

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use domain::types::*;

/// Cache entry with expiration.
struct CacheEntry<T> {
    value: T,
    expires_at: Instant,
}

impl<T> CacheEntry<T> {
    fn is_expired(&self) -> bool {
        Instant::now() > self.expires_at
    }
}

/// Thread-safe in-memory market data cache.
pub struct MarketCache {
    tickers: RwLock<HashMap<String, CacheEntry<Ticker>>>,
    order_books: RwLock<HashMap<String, CacheEntry<OrderBook>>>,
}

impl MarketCache {
    pub fn new() -> Self {
        Self {
            tickers: RwLock::new(HashMap::new()),
            order_books: RwLock::new(HashMap::new()),
        }
    }

    /// Cache a ticker with TTL.
    pub fn set_ticker(&self, pair: &str, ticker: Ticker, ttl: Duration) {
        let mut tickers = self.tickers.write().unwrap();
        tickers.insert(
            pair.to_string(),
            CacheEntry {
                value: ticker,
                expires_at: Instant::now() + ttl,
            },
        );
    }

    /// Get cached ticker if not expired.
    pub fn get_ticker(&self, pair: &str) -> Option<Ticker> {
        let tickers = self.tickers.read().unwrap();
        tickers.get(pair).and_then(|e| {
            if e.is_expired() {
                None
            } else {
                Some(e.value.clone())
            }
        })
    }

    /// Cache an order book with TTL.
    pub fn set_order_book(&self, pair: &str, book: OrderBook, ttl: Duration) {
        let mut books = self.order_books.write().unwrap();
        books.insert(
            pair.to_string(),
            CacheEntry {
                value: book,
                expires_at: Instant::now() + ttl,
            },
        );
    }

    /// Get cached order book if not expired.
    pub fn get_order_book(&self, pair: &str) -> Option<OrderBook> {
        let books = self.order_books.read().unwrap();
        books.get(pair).and_then(|e| {
            if e.is_expired() {
                None
            } else {
                Some(e.value.clone())
            }
        })
    }

    /// Clear all expired entries.
    pub fn cleanup(&self) {
        let mut tickers = self.tickers.write().unwrap();
        tickers.retain(|_, e| !e.is_expired());

        let mut books = self.order_books.write().unwrap();
        books.retain(|_, e| !e.is_expired());
    }
}

impl Default for MarketCache {
    fn default() -> Self {
        Self::new()
    }
}
