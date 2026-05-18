//! Position sizing — deterministic position sizing calculations.
//!
//! Uses fixed fractional sizing. No Kelly criterion, no Martingale.
//! All values in Decimal.

use rust_decimal::Decimal;

use domain::enums::*;

/// Position sizing calculator.
pub struct PositionSizer {
    /// Fraction of capital risked per trade (e.g., 0.01 = 1%)
    risk_fraction: Decimal,
    /// Maximum position size in IDR
    max_position_idr: Decimal,
}

impl Default for PositionSizer {
    fn default() -> Self {
        Self {
            risk_fraction: Decimal::new(1, 2),          // 1%
            max_position_idr: Decimal::new(500_000, 0), // 500K IDR
        }
    }
}

impl PositionSizer {
    pub fn new(risk_fraction: Decimal, max_position_idr: Decimal) -> Self {
        Self {
            risk_fraction,
            max_position_idr,
        }
    }

    /// Calculate position size from entry, stop loss, and available capital.
    /// Returns the quantity to trade.
    pub fn calculate_size(
        &self,
        entry_price: Decimal,
        stop_loss: Decimal,
        available_capital_idr: Decimal,
    ) -> Decimal {
        if entry_price <= Decimal::ZERO || stop_loss <= Decimal::ZERO {
            return Decimal::ZERO;
        }

        let risk_per_unit = if entry_price > stop_loss {
            entry_price - stop_loss
        } else {
            stop_loss - entry_price
        };

        if risk_per_unit.is_zero() {
            return Decimal::ZERO;
        }

        // Risk amount = available_capital * risk_fraction
        let risk_amount = available_capital_idr * self.risk_fraction;

        // Size = risk_amount / risk_per_unit
        let raw_size = risk_amount / risk_per_unit;

        // Cap at max position
        raw_size.min(self.max_position_idr / entry_price)
    }

    /// Calculate stop loss price given entry, direction, and max risk IDR.
    pub fn calculate_stop_loss(
        &self,
        entry_price: Decimal,
        direction: TradeDirection,
        max_risk_idr: Decimal,
        position_size: Decimal,
    ) -> Decimal {
        if position_size.is_zero() || entry_price.is_zero() {
            return Decimal::ZERO;
        }

        let risk_per_unit = max_risk_idr / position_size;

        match direction {
            TradeDirection::Long => entry_price - risk_per_unit,
            TradeDirection::Short => entry_price + risk_per_unit,
        }
    }

    /// Calculate take profit price given entry, direction, and risk:reward ratio.
    pub fn calculate_take_profit(
        &self,
        entry_price: Decimal,
        direction: TradeDirection,
        stop_loss: Decimal,
        risk_reward_ratio: Decimal,
    ) -> Decimal {
        let risk = if entry_price > stop_loss {
            entry_price - stop_loss
        } else {
            stop_loss - entry_price
        };

        let reward = risk * risk_reward_ratio;

        match direction {
            TradeDirection::Long => entry_price + reward,
            TradeDirection::Short => entry_price - reward,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::enums::TradeDirection;

    #[test]
    fn test_position_size_calculation() {
        let sizer = PositionSizer::default();
        // Entry 100,000, stop 95,000, risk 5,000/currency unit
        // Capital 10M, 1% risk = 100K
        // Size = 100K / 5K = 20 units
        let size = sizer.calculate_size(
            Decimal::new(100_000, 0),
            Decimal::new(95_000, 0),
            Decimal::new(10_000_000, 0),
        );
        assert!(size > Decimal::ZERO);
    }

    #[test]
    fn test_stop_loss_calculation_long() {
        let sizer = PositionSizer::default();
        let sl = sizer.calculate_stop_loss(
            Decimal::new(1_500_000_000_000, 0),
            TradeDirection::Long,
            Decimal::new(30_000, 0), // 30K IDR risk
            Decimal::new(10, 0),     // 10 units
        );
        assert!(sl < Decimal::new(1_500_000_000_000, 0)); // long stop below entry
    }

    #[test]
    fn test_take_profit_calculation() {
        let sizer = PositionSizer::default();
        let tp = sizer.calculate_take_profit(
            Decimal::new(100_000, 0),
            TradeDirection::Long,
            Decimal::new(95_000, 0),
            Decimal::new(2, 0), // 2:1 R:R
        );
        // Risk = 5,000. Reward = 10,000. TP = 100,000 + 10,000 = 110,000
        assert_eq!(tp, Decimal::new(110_000, 0));
    }
}
