//! Mock exchange client — used for development and paper trading.
//!
//! All monetary values are simulated with Decimal. No real API calls.

use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use async_trait::async_trait;
use chrono::Utc;
use rust_decimal::Decimal;
use uuid::Uuid;

use domain::error::{Error, Result};
use domain::types::*;
use domain::enums::*;
use super::PlaceOrderRequest;
use crate::trait_::ExchangeClient;

/// In-memory order store for mock.
type MockOrderStore = Arc<RwLock<HashMap<Uuid, Order>>>;

/// Mock exchange client — deterministic for testing, friendly for dev.
pub struct MockExchangeClient {
    orders: MockOrderStore,
    balances: Arc<RwLock<HashMap<String, Decimal>>>,
    #[allow(dead_code)]
    paper_mode: bool,
}

impl MockExchangeClient {
    pub fn new() -> Self {
        let mut balances = HashMap::new();
        balances.insert("IDR".into(), Decimal::new(10_000_000_000, 0)); // 10M IDR
        balances.insert("BTC".into(), Decimal::new(100_000_000, 8));   // 1 BTC
        balances.insert("ETH".into(), Decimal::new(5_000_000_000, 8)); // 5 ETH
        balances.insert("XRP".into(), Decimal::new(10_000_000_000, 8)); // 10M XRP
        balances.insert("DOGE".into(), Decimal::new(1_000_000_000_000, 8)); // 1B DOGE
        balances.insert("USDT".into(), Decimal::new(100_000_000_000_000, 8)); // 1M USDT

        Self {
            orders: Arc::new(RwLock::new(HashMap::new())),
            balances: Arc::new(RwLock::new(balances)),
            paper_mode: true,
        }
    }

    fn mock_ticker(&self, pair: &str) -> Ticker {
        let (last, _base) = match pair {
            "btc_idr" => (Decimal::new(1_500_000_000_000, 0), Decimal::new(1, 8)),  // 1.5B IDR/BTC
            "eth_idr" => (Decimal::new(50_000_000_000, 0), Decimal::new(1, 8)),       // 50M IDR/ETH
            "xrp_idr" => (Decimal::new(10_000_000, 0), Decimal::new(1, 8)),          // 10K IDR/XRP
            "doge_idr" => (Decimal::new(5_000, 0), Decimal::new(1, 8)),              // 5K IDR/DOGE
            "sol_idr" => (Decimal::new(3_000_000_000, 0), Decimal::new(1, 8)),       // 3M IDR/SOL
            _ => (Decimal::new(1_000_000_000, 0), Decimal::new(1, 8)),
        };

        let spread = last * Decimal::new(5, 4); // 0.05%
        Ticker {
            pair: pair.to_string(),
            last,
            bid: last - spread,
            ask: last + spread,
            high: last * Decimal::new(105, 2),
            low: last * Decimal::new(95, 2),
            volume: Decimal::new(100_000_000_000, 0),
            timestamp: Utc::now(),
        }
    }

    fn mock_order_book(&self, pair: &str) -> OrderBook {
        let ticker = self.mock_ticker(pair);
        let levels = |base: Decimal, n: i32| -> Vec<OrderBookLevel> {
            (0..n)
                .map(|i| OrderBookLevel {
                    price: base * (Decimal::ONE + Decimal::new((i as i64) * 2, 4)),
                    quantity: Decimal::new(10_000_000_000 >> i, 0),
                })
                .collect()
        };
        OrderBook {
            pair: pair.to_string(),
            bids: levels(ticker.bid, 10),
            asks: levels(ticker.ask, 10),
            timestamp: Utc::now(),
        }
    }
}

impl Default for MockExchangeClient {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl ExchangeClient for MockExchangeClient {
    async fn get_ticker(&self, pair: &str) -> Result<Ticker> {
        Ok(self.mock_ticker(pair))
    }

    async fn get_order_book(&self, pair: &str) -> Result<OrderBook> {
        Ok(self.mock_order_book(pair))
    }

    async fn get_trades(&self, pair: &str) -> Result<Vec<MarketTrade>> {
        let ticker = self.mock_ticker(pair);
        Ok(vec![
            MarketTrade {
                id: Uuid::new_v4().to_string(),
                pair: pair.to_string(),
                price: ticker.last,
                quantity: Decimal::new(1_000_000, 0),
                side: OrderSide::Buy,
                timestamp: Utc::now(),
            },
            MarketTrade {
                id: Uuid::new_v4().to_string(),
                pair: pair.to_string(),
                price: ticker.last * Decimal::new(999, 3),
                quantity: Decimal::new(500_000, 0),
                side: OrderSide::Sell,
                timestamp: Utc::now(),
            },
        ])
    }

    async fn get_balance(&self) -> Result<BalanceSnapshot> {
        let balances = self.balances.read().await;
        let assets: Vec<AssetBalance> = balances
            .iter()
            .map(|(asset, total)| AssetBalance {
                asset: asset.clone(),
                free: *total,
                locked: Decimal::ZERO,
                total: *total,
            })
            .collect();

        Ok(BalanceSnapshot {
            balances: assets,
            timestamp: Utc::now(),
        })
    }

    async fn place_order(&self, request: PlaceOrderRequest) -> Result<Order> {
        let mut order = Order::new(&request);
        order.status = OrderStatus::Filled;
        order.filled_quantity = order.quantity;
        order.exchange_order_id = Some(format!("MOCK-{}", Uuid::new_v4()));

        // Simulate paper fill in mock — no real balance deduction
        let id = order.id;
        let mut orders = self.orders.write().await;
        orders.insert(id, order.clone());

        tracing::info!(
            order_id = %order.id,
            pair = %order.pair,
            side = ?order.side,
            "mock order placed and filled"
        );

        Ok(order)
    }

    async fn cancel_order(&self, order_id: &str) -> Result<Order> {
        let orders = self.orders.read().await;
        let order = orders
            .values()
            .find(|o| o.exchange_order_id.as_deref() == Some(order_id))
            .cloned()
            .ok_or_else(|| Error::NotFound(format!("order {} not found", order_id)))?;

        let mut cancelled = order.clone();
        cancelled.status = OrderStatus::Cancelled;
        Ok(cancelled)
    }

    async fn get_order_status(&self, order_id: &str) -> Result<Order> {
        let orders = self.orders.read().await;
        orders
            .values()
            .find(|o| o.exchange_order_id.as_deref() == Some(order_id))
            .cloned()
            .ok_or_else(|| Error::NotFound(format!("order {} not found", order_id)))
    }

    async fn get_pairs(&self) -> Result<Vec<TradingPair>> {
        Ok(vec![
            TradingPair::new("btc_idr", "BTC", "IDR"),
            TradingPair::new("eth_idr", "ETH", "IDR"),
            TradingPair::new("xrp_idr", "XRP", "IDR"),
            TradingPair::new("doge_idr", "DOGE", "IDR"),
            TradingPair::new("sol_idr", "SOL", "IDR"),
            TradingPair::new("bnb_idr", "BNB", "IDR"),
            TradingPair::new("ada_idr", "ADA", "IDR"),
            TradingPair::new("usdt_idr", "USDT", "IDR"),
        ])
    }
}