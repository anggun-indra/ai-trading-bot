//! Trade executor — coordinates paper vs live execution.
//!
//! Paper executor: simulates fills, records to journal, no real orders.
//! Live executor: places real orders via exchange client.
//!
//! Both go through the same risk validation before execution.

use std::sync::Arc;

use super::mode::ExecutionGate;
use domain::enums::*;
use domain::error::Result;
use domain::types::*;
use exchange_indodax::trait_::ExchangeClient;

/// Paper executor — simulates order execution.
pub struct PaperExecutor;

impl PaperExecutor {
    pub fn new() -> Self {
        Self
    }

    /// Simulate order fill — immediately mark as filled at current price.
    pub async fn execute(&self, request: &PlaceOrderRequest) -> Result<Order> {
        let mut order = Order::new(request);
        order.status = OrderStatus::Filled;
        order.filled_quantity = order.quantity;
        order.exchange_order_id = Some(format!("PAPER-{}", uuid::Uuid::new_v4()));

        tracing::info!(
            order_id = %order.id,
            pair = %order.pair,
            side = ?order.side,
            quantity = %order.quantity,
            mode = ?order.execution_mode,
            "paper order executed"
        );

        Ok(order)
    }
}

impl Default for PaperExecutor {
    fn default() -> Self {
        Self::new()
    }
}

/// Live executor — sends real orders to exchange.
pub struct LiveExecutor<E: ExchangeClient> {
    exchange: Arc<E>,
}

impl<E: ExchangeClient> LiveExecutor<E> {
    pub fn new(exchange: Arc<E>) -> Self {
        Self { exchange }
    }

    pub async fn execute(&self, request: &PlaceOrderRequest) -> Result<Order> {
        let order = self.exchange.place_order(request.clone()).await?;
        tracing::info!(
            order_id = %order.id,
            pair = %order.pair,
            side = ?order.side,
            exchange_id = ?order.exchange_order_id,
            "live order submitted"
        );
        Ok(order)
    }
}

/// Trade executor — routes to paper or live based on execution mode.
pub struct TradeExecutor<E: ExchangeClient> {
    exchange: Arc<E>,
    gate: ExecutionGate,
}

impl<E: ExchangeClient> TradeExecutor<E> {
    pub fn new(exchange: Arc<E>, gate: ExecutionGate) -> Self {
        Self { exchange, gate }
    }

    /// Execute an order according to the execution mode in the request.
    pub async fn execute(&self, request: &PlaceOrderRequest) -> Result<Order> {
        if !self.gate.is_allowed(request.execution_mode) {
            return Err(domain::error::Error::ModeViolation(format!(
                "execution mode {:?} not allowed",
                request.execution_mode
            )));
        }

        match request.execution_mode {
            ExecutionMode::Paper => {
                let paper = PaperExecutor::new();
                paper.execute(request).await
            }
            ExecutionMode::Live | ExecutionMode::SemiAuto => {
                self.exchange.place_order(request.clone()).await
            }
        }
    }
}
