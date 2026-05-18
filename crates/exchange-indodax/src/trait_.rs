//! `ExchangeClient` trait — abstraction boundary so any exchange can be plugged in.

use async_trait::async_trait;
use domain::error::Result;
use domain::types::*;

/// Minimum interface every exchange client must implement.
///
/// Implement this for Indodax, Binance, Mock, etc.
#[async_trait]
pub trait ExchangeClient: Send + Sync {
    /// Get current ticker for a pair.
    async fn get_ticker(&self, pair: &str) -> Result<Ticker>;

    /// Get order book for a pair.
    async fn get_order_book(&self, pair: &str) -> Result<OrderBook>;

    /// Get recent trades for a pair.
    async fn get_trades(&self, pair: &str) -> Result<Vec<MarketTrade>>;

    /// Get account balances.
    async fn get_balance(&self) -> Result<BalanceSnapshot>;

    /// Place an order.
    async fn place_order(&self, request: PlaceOrderRequest) -> Result<Order>;

    /// Cancel an open order.
    async fn cancel_order(&self, order_id: &str) -> Result<Order>;

    /// Get order status from exchange.
    async fn get_order_status(&self, order_id: &str) -> Result<Order>;

    /// Get list of supported trading pairs.
    async fn get_pairs(&self) -> Result<Vec<TradingPair>>;
}
