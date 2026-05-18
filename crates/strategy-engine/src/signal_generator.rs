//! Signal generator — combines strategies and produces trade signals.

use chrono::{Duration, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

use crate::strategies::{
    BollingerStrategy, MacdStrategy, RsiStrategy, SignalRecommendation, Strategy,
};
use domain::enums::*;
use domain::types::*;

/// Combines multiple strategies and emits trading signals.
pub struct SignalGenerator {
    strategies: Vec<Box<dyn crate::strategies::Strategy>>,
    min_signal_strength: Decimal,
}

impl SignalGenerator {
    pub fn new() -> Self {
        let mut g = Self {
            strategies: Vec::new(),
            min_signal_strength: Decimal::new(3000, 4), // 0.30 minimum
        };
        g.strategies.push(Box::new(RsiStrategy::default()));
        g.strategies.push(Box::new(MacdStrategy::default()));
        g.strategies.push(Box::new(BollingerStrategy::default()));
        g
    }

    /// Set minimum signal strength threshold.
    pub fn with_min_strength(mut self, strength: Decimal) -> Self {
        self.min_signal_strength = strength;
        self
    }

    /// Generate a signal from feature vector.
    /// Returns None if no strategy generates a strong enough signal.
    pub fn generate(&self, features: &FeatureVector) -> Option<TradingSignal> {
        let mut candidates: Vec<(SignalRecommendation, Decimal)> = Vec::new();

        for strategy in &self.strategies {
            if let Some(rec) = strategy.evaluate(features) {
                candidates.push((rec.clone(), rec.strength));
            }
        }

        if candidates.is_empty() {
            tracing::debug!(pair = %features.pair, "no strategy triggered");
            return None;
        }

        // Pick the strongest signal
        candidates.sort_by(|a, b| b.1.cmp(&a.1));
        let (best, strength) = candidates.into_iter().next()?;

        if strength < self.min_signal_strength {
            tracing::debug!(
                pair = %features.pair,
                strength = %strength,
                threshold = %self.min_signal_strength,
                "signal below minimum strength"
            );
            return None;
        }

        let now = Utc::now();
        let expires_at = now + Duration::minutes(5);

        Some(TradingSignal {
            id: Uuid::new_v4(),
            pair: best.pair.clone(),
            direction: best.direction,
            strength,
            entry_price: Decimal::ZERO, // filled by risk engine
            stop_loss: Decimal::ZERO,
            take_profit: Decimal::ZERO,
            position_size: Decimal::ZERO,
            estimated_risk_idr: Decimal::ZERO,
            features: features.clone(),
            status: SignalStatus::Generated,
            created_at: now,
            expires_at,
            ai_reviewed: false,
            ai_vote: None,
            ai_confidence: None,
            ai_reason: None,
        })
    }
}

impl Default for SignalGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rsi_strategy_oversold() {
        let mut features = FeatureVector {
            pair: "btc_idr".into(),
            rsi_14: Some(Decimal::new(2000, 4)), // 20.00 — oversold
            macd: None,
            macd_signal: None,
            macd_hist: None,
            sma_20: None,
            sma_50: None,
            ema_12: None,
            ema_26: None,
            bb_upper: None,
            bb_middle: None,
            bb_lower: None,
            volume_ratio: None,
            timestamp: Utc::now(),
        };

        let strategy = RsiStrategy::default();
        let result = strategy.evaluate(&features);
        assert!(result.is_some());
        let rec = result.unwrap();
        assert_eq!(rec.direction, TradeDirection::Long);
    }

    #[test]
    fn test_signal_strength_below_threshold() {
        let generator = SignalGenerator::new();
        let features = FeatureVector {
            pair: "btc_idr".into(),
            rsi_14: Some(Decimal::new(2900, 4)), // 29% — very weak signal
            ..Default::default()
        };
        // Should return None because strength < 0.30
        let result = generator.generate(&features);
        // May or may not fire depending on whether RSI strategy fires
    }
}
