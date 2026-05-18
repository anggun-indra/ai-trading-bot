//! Request validation using validator crate.
//!
//! Applies to: create order, update risk config, generate signal.

use validator::Validate;

/// Validated payload for paper order creation.
#[derive(Debug, Clone, Validate)]
pub struct CreateOrderRequest {
    #[validate(length(min = 1, max = 20))]
    pub pair: String,

    #[validate(length(min = 1))]
    pub side: String,

    pub quantity: String, // decimal as string to avoid float

    // Optional
    pub price: Option<String>,
    pub stop_price: Option<String>,
    pub signal_id: Option<String>,
}

impl CreateOrderRequest {
    /// Convert side string to OrderSide enum, validating value.
    pub fn validated_side(&self) -> Option<domain::enums::OrderSide> {
        match self.side.to_lowercase().as_str() {
            "buy" => Some(domain::enums::OrderSide::Buy),
            "sell" => Some(domain::enums::OrderSide::Sell),
            _ => None,
        }
    }

    /// Parse quantity as Decimal.
    pub fn parsed_quantity(&self) -> Option<rust_decimal::Decimal> {
        self.quantity.parse().ok()
    }

    /// Parse optional price as Decimal.
    pub fn parsed_price(&self) -> Option<rust_decimal::Decimal> {
        self.price.as_ref()?.parse().ok()
    }

    /// Parse optional stop price as Decimal.
    pub fn parsed_stop_price(&self) -> Option<rust_decimal::Decimal> {
        self.stop_price.as_ref()?.parse().ok()
    }

    /// Parse optional signal_id as UUID.
    pub fn parsed_signal_id(&self) -> Option<uuid::Uuid> {
        self.signal_id.as_ref()?.parse().ok()
    }
}

/// Validated payload for risk config update.
#[derive(Debug, Clone, Validate)]
pub struct UpdateRiskConfigRequest {
    #[validate(range(min = 0.0))]
    pub max_risk_per_trade_pct: Option<f64>,

    #[validate(range(min = 0.0))]
    pub max_daily_loss_idr: Option<f64>,

    #[validate(range(min = 0))]
    pub max_daily_orders: Option<i32>,

    #[validate(range(min = 0))]
    pub max_open_positions: Option<i32>,

    pub allowed_pairs: Option<Vec<String>>,
    pub min_liquidity_volume: Option<f64>,
    pub max_spread_pct: Option<f64>,
}

/// Validated payload for signal generation request.
#[derive(Debug, Clone, Validate)]
pub struct GenerateSignalRequest {
    #[validate(length(min = 1, max = 20))]
    pub pair: String,

    pub force: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_order_request() {
        let req = CreateOrderRequest {
            pair: "btc_idr".into(),
            side: "buy".into(),
            quantity: "0.001".into(),
            price: Some("500000000".into()),
            stop_price: None,
            signal_id: None,
        };
        assert!(req.validate().is_ok());
        assert_eq!(req.validated_side(), Some(domain::enums::OrderSide::Buy));
    }

    #[test]
    fn test_invalid_side() {
        let req = CreateOrderRequest {
            pair: "btc_idr".into(),
            side: "invalid".into(),
            quantity: "0.001".into(),
            price: None,
            stop_price: None,
            signal_id: None,
        };
        assert!(req.validate().is_ok()); // validator only checks length
        assert_eq!(req.validated_side(), None); // business logic rejects
    }

    #[test]
    fn test_parse_quantity() {
        let req = CreateOrderRequest {
            pair: "btc_idr".into(),
            side: "buy".into(),
            quantity: "1.5".into(),
            price: None,
            stop_price: None,
            signal_id: None,
        };
        assert_eq!(
            req.parsed_quantity(),
            Some(rust_decimal::Decimal::new(15, 1))
        );
    }

    #[test]
    fn test_pair_too_long() {
        let req = CreateOrderRequest {
            pair: "a".repeat(30), // > 20 chars
            side: "buy".into(),
            quantity: "0.001".into(),
            price: None,
            stop_price: None,
            signal_id: None,
        };
        assert!(req.validate().is_err());
    }
}
