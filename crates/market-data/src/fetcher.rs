//! Market data fetcher — pulls data from exchange client.

use std::sync::Arc;

use domain::error::Result;
use domain::types::*;
use exchange_indodax::trait_::ExchangeClient;

/// Fetcher for market data.
pub struct MarketFetcher<E: ExchangeClient> {
    exchange: Arc<E>,
}

impl<E: ExchangeClient> MarketFetcher<E> {
    pub fn new(exchange: Arc<E>) -> Self {
        Self { exchange }
    }

    pub async fn fetch_ticker(&self, pair: &str) -> Result<Ticker> {
        self.exchange.get_ticker(pair).await
    }

    pub async fn fetch_order_book(&self, pair: &str) -> Result<OrderBook> {
        self.exchange.get_order_book(pair).await
    }

    pub async fn fetch_trades(&self, pair: &str) -> Result<Vec<MarketTrade>> {
        self.exchange.get_trades(pair).await
    }

    pub async fn fetch_pairs(&self) -> Result<Vec<TradingPair>> {
        self.exchange.get_pairs().await
    }
}
