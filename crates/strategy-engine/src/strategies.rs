//! Deterministic strategy implementations.
//!
//! Each strategy takes feature vectors and returns a signal or None.
//! No external state, no randomness, fully auditable.

use domain::enums::*;
use domain::types::*;
use rust_decimal::Decimal;

/// Strategy trait — implement this to add new signal-generating strategies.
pub trait Strategy: Send + Sync {
    fn evaluate(&self, features: &FeatureVector) -> Option<SignalRecommendation>;
}

/// RSI-based mean reversion strategy.
/// Generates BUY when RSI < oversold, SELL when RSI > overbought.
pub struct RsiStrategy {
    pub oversold_threshold: Decimal,
    pub overbought_threshold: Decimal,
}

impl Default for RsiStrategy {
    fn default() -> Self {
        Self {
            oversold_threshold: Decimal::new(3000, 4),   // 30.00
            overbought_threshold: Decimal::new(7000, 4), // 70.00
        }
    }
}

impl Strategy for RsiStrategy {
    fn evaluate(&self, features: &FeatureVector) -> Option<SignalRecommendation> {
        let rsi = features.rsi_14?;
        let pair = &features.pair;

        if rsi < self.oversold_threshold {
            // Oversold → potential long
            let strength = (self.oversold_threshold - rsi) / self.oversold_threshold;
            return Some(SignalRecommendation {
                pair: pair.clone(),
                direction: TradeDirection::Long,
                strength: strength.min(Decimal::ONE),
                reason: format!("RSI oversold at {}", rsi),
            });
        }

        if rsi > self.overbought_threshold {
            // Overbought → potential short
            let strength = (rsi - self.overbought_threshold) / Decimal::new(3000, 4);
            return Some(SignalRecommendation {
                pair: pair.clone(),
                direction: TradeDirection::Short,
                strength: strength.min(Decimal::ONE),
                reason: format!("RSI overbought at {}", rsi),
            });
        }

        None
    }
}

/// MACD crossover strategy.
pub struct MacdStrategy {
    pub min_histogram_threshold: Decimal,
}

impl Default for MacdStrategy {
    fn default() -> Self {
        Self {
            min_histogram_threshold: Decimal::new(100_000, 0), // 100K IDR min move
        }
    }
}

impl Strategy for MacdStrategy {
    fn evaluate(&self, features: &FeatureVector) -> Option<SignalRecommendation> {
        let hist = features.macd_hist?;
        let pair = &features.pair;

        if hist.abs() < self.min_histogram_threshold {
            return None;
        }

        let direction = if hist > Decimal::ZERO {
            TradeDirection::Long
        } else {
            TradeDirection::Short
        };

        let strength = (hist.abs() / Decimal::new(1_000_000_000, 0)).min(Decimal::ONE);
        let reason = if hist > Decimal::ZERO {
            format!("MACD histogram positive: {}", hist)
        } else {
            format!("MACD histogram negative: {}", hist)
        };

        Some(SignalRecommendation {
            pair: pair.clone(),
            direction,
            strength: strength.max(Decimal::new(3000, 4)),
            reason,
        })
    }
}

/// Bollinger Band mean reversion.
pub struct BollingerStrategy {
    pub band_width_threshold: Decimal,
}

impl Default for BollingerStrategy {
    fn default() -> Self {
        Self {
            band_width_threshold: Decimal::new(500, 0), // price within 500 IDR of band
        }
    }
}

impl Strategy for BollingerStrategy {
    fn evaluate(&self, features: &FeatureVector) -> Option<SignalRecommendation> {
        let lower = features.bb_lower?;
        let upper = features.bb_upper?;
        let sma = features.bb_middle?;

        let _band_width = upper - lower;
        let price = sma; // simplified

        let dist_from_lower = price - lower;
        let dist_from_upper = upper - price;

        if dist_from_lower < self.band_width_threshold {
            return Some(SignalRecommendation {
                pair: features.pair.clone(),
                direction: TradeDirection::Long,
                strength: Decimal::new(5000, 4),
                reason: format!("Price near lower BB at {}", lower),
            });
        }

        if dist_from_upper < self.band_width_threshold {
            return Some(SignalRecommendation {
                pair: features.pair.clone(),
                direction: TradeDirection::Short,
                strength: Decimal::new(5000, 4),
                reason: format!("Price near upper BB at {}", upper),
            });
        }

        None
    }
}

/// Recommendation from a single strategy.
#[derive(Debug, Clone)]
pub struct SignalRecommendation {
    pub pair: String,
    pub direction: TradeDirection,
    pub strength: Decimal,
    pub reason: String,
}
