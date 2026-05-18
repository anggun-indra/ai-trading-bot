//! Portfolio tracker — in-memory tracking of open positions.
//!
//! For production: use Redis for shared state across workers.

use rust_decimal::Decimal;
use std::collections::HashMap;
use std::sync::RwLock;
use uuid::Uuid;

use domain::enums::*;
use domain::types::*;

/// In-memory portfolio tracker.
pub struct PortfolioTracker {
    positions: RwLock<HashMap<Uuid, Position>>,
}

impl PortfolioTracker {
    pub fn new() -> Self {
        Self {
            positions: RwLock::new(HashMap::new()),
        }
    }

    pub async fn open_position(&self, position: Position) {
        let mut positions = self.positions.write().unwrap();
        positions.insert(position.id, position);
    }

    pub async fn close_position(&self, id: Uuid) -> Option<Position> {
        let mut positions = self.positions.write().unwrap();
        positions.remove(&id)
    }

    pub async fn update_price(&self, pair: &str, current_price: Decimal) {
        let mut positions = self.positions.write().unwrap();
        for pos in positions.values_mut() {
            if pos.pair == pair {
                pos.current_price = current_price;
                let entry = pos.entry_price;
                let qty = pos.quantity;
                let diff = if pos.side == OrderSide::Buy {
                    current_price - entry
                } else {
                    entry - current_price
                };
                pos.unrealized_pnl_idr = diff * qty;
            }
        }
    }

    pub async fn get_positions(&self) -> Vec<Position> {
        let positions = self.positions.read().unwrap();
        positions.values().cloned().collect()
    }

    pub async fn position_count(&self) -> usize {
        let positions = self.positions.read().unwrap();
        positions.len()
    }

    pub async fn total_unrealized_pnl(&self) -> Decimal {
        let positions = self.positions.read().unwrap();
        positions.values().map(|p| p.unrealized_pnl_idr).sum()
    }
}

impl Default for PortfolioTracker {
    fn default() -> Self {
        Self::new()
    }
}
