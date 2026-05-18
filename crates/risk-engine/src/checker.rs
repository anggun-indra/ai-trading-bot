//! Risk checker — validates trading signals against risk config.
//!
//! All monetary comparisons use Decimal. No floats.

use chrono::Utc;
use rust_decimal::Decimal;

use domain::enums::*;
use domain::types::*;

/// Risk checker — deterministic validation of signals and orders.
pub struct RiskChecker {
    config: RiskConfig,
    daily_stats: DailyStats,
}

#[derive(Debug, Clone, Default)]
pub struct DailyStats {
    pub orders_today: i32,
    pub loss_today_idr: Decimal,
    pub open_positions: i32,
}

impl RiskChecker {
    pub fn new(config: RiskConfig) -> Self {
        Self {
            config,
            daily_stats: DailyStats::default(),
        }
    }

    pub fn with_stats(mut self, stats: DailyStats) -> Self {
        self.daily_stats = stats;
        self
    }

    /// Update daily stats.
    pub fn update_stats(&mut self, stats: DailyStats) {
        self.daily_stats = stats;
    }

    /// Check a trading signal against risk rules.
    /// Returns violations if any — empty violations = approved.
    pub fn check_signal(&self, signal: &TradingSignal) -> RiskCheckResult {
        let mut violations = Vec::new();

        // 1. Check daily order limit
        if self.daily_stats.orders_today >= self.config.max_daily_orders {
            violations.push(format!(
                "daily order limit reached: {}/{}",
                self.daily_stats.orders_today, self.config.max_daily_orders
            ));
        }

        // 2. Check open position limit
        if self.daily_stats.open_positions >= self.config.max_open_positions {
            violations.push(format!(
                "max open positions reached: {}/{}",
                self.daily_stats.open_positions, self.config.max_open_positions
            ));
        }

        // 3. Check daily loss limit
        if self.daily_stats.loss_today_idr >= self.config.max_daily_loss_idr {
            violations.push(format!(
                "daily loss limit exceeded: {} >= {} IDR",
                self.daily_stats.loss_today_idr, self.config.max_daily_loss_idr
            ));
        }

        // 4. Check spread (requires order book)
        // 5. Check liquidity — requires market data
        // 6. Check pair whitelist
        if !self.config.allowed_pairs.is_empty()
            && !self.config.allowed_pairs.contains(&signal.pair)
        {
            violations.push(format!("pair {} not in allowed list", signal.pair));
        }

        // 7. Check stop loss requirement
        if self.config.stop_loss_required && signal.stop_loss.is_zero() {
            violations.push("stop loss required but not set".to_string());
        }

        // 8. Check take profit requirement
        if self.config.take_profit_required && signal.take_profit.is_zero() {
            violations.push("take profit required but not set".to_string());
        }

        // 9. Check estimated risk
        if signal.estimated_risk_idr > self.config.max_risk_per_trade_idr {
            violations.push(format!(
                "estimated risk {} IDR exceeds max {} IDR",
                signal.estimated_risk_idr, self.config.max_risk_per_trade_idr
            ));
        }

        // 10. Check signal not expired
        if signal.expires_at < Utc::now() {
            violations.push("signal has expired".to_string());
        }

        let outcome = if violations.is_empty() {
            RiskOutcome::Passed
        } else {
            RiskOutcome::Rejected
        };

        tracing::info!(
            signal_id = %signal.id,
            pair = %signal.pair,
            outcome = ?outcome,
            violations = ?violations,
            "risk check completed"
        );

        RiskCheckResult {
            outcome,
            signal_id: signal.id,
            checked_at: Utc::now(),
            violations,
            constraints: None,
        }
    }

    /// Validate price sanity for a signal.
    pub fn validate_prices(&self, ticker: &Ticker, signal: &TradingSignal) -> Vec<String> {
        let mut violations = Vec::new();

        let spread_bps = if !ticker.ask.is_zero() {
            ((ticker.ask - ticker.bid) / ticker.ask * Decimal::new(10000, 0))
                .round_dp(0)
                .to_string()
                .parse::<i32>()
                .unwrap_or(0)
        } else {
            0
        };

        if spread_bps > self.config.max_spread_bps as i32 {
            violations.push(format!(
                "spread {} bps exceeds max {} bps",
                spread_bps, self.config.max_spread_bps
            ));
        }

        // Entry price must be within reasonable range of last price
        if !signal.entry_price.is_zero() {
            let deviation = ((signal.entry_price - ticker.last).abs() / ticker.last
                * Decimal::new(10000, 0))
            .round_dp(0);
            if deviation > Decimal::new(200, 0) {
                // 2%
                violations.push(format!(
                    "entry price deviation {:.2}% too large from last",
                    deviation
                ));
            }
        }

        violations
    }

    /// Get current risk level based on stats.
    pub fn current_risk_level(&self) -> RiskLevel {
        let loss_ratio = self.daily_stats.loss_today_idr / self.config.max_daily_loss_idr;

        if loss_ratio >= Decimal::new(9, 1) {
            RiskLevel::Critical // ≥90%
        } else if loss_ratio >= Decimal::new(7, 1) {
            RiskLevel::High // ≥70%
        } else if loss_ratio >= Decimal::new(5, 1) {
            RiskLevel::Medium // ≥50%
        } else {
            RiskLevel::Low
        }
    }

    /// Get the current risk config.
    pub fn config(&self) -> &RiskConfig {
        &self.config
    }

    /// Update risk config at runtime.
    pub fn update_config(&mut self, config: RiskConfig) {
        self.config = config;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_signal(pair: &str) -> TradingSignal {
        TradingSignal {
            id: uuid::Uuid::new_v4(),
            pair: pair.into(),
            direction: TradeDirection::Long,
            strength: Decimal::new(7000, 4),
            entry_price: Decimal::new(1_500_000_000_000, 0),
            stop_loss: Decimal::new(1_400_000_000_000, 0),
            take_profit: Decimal::new(1_700_000_000_000, 0),
            position_size: Decimal::new(10_000_000, 0),
            estimated_risk_idr: Decimal::new(30_000, 0),
            features: Default::default(),
            status: SignalStatus::Generated,
            created_at: Utc::now(),
            expires_at: Utc::now() + chrono::Duration::minutes(5),
            ai_reviewed: false,
            ai_vote: None,
            ai_confidence: None,
            ai_reason: None,
        }
    }

    fn make_config() -> RiskConfig {
        RiskConfig {
            max_risk_per_trade_idr: Decimal::new(50_000, 0),
            max_daily_loss_idr: Decimal::new(200_000, 0),
            max_daily_orders: 20,
            max_open_positions: 5,
            max_allocation_per_asset_idr: Decimal::new(500_000, 0),
            min_liquidity_idr: Decimal::new(10_000_000, 0),
            max_spread_bps: 50,
            stop_loss_required: true,
            take_profit_required: true,
            allowed_pairs: vec![],
        }
    }

    #[test]
    fn test_signal_approved_with_valid_config() {
        let checker = RiskChecker::new(make_config());
        let signal = make_signal("btc_idr");
        let result = checker.check_signal(&signal);
        assert_eq!(result.outcome, RiskOutcome::Passed);
        assert!(result.violations.is_empty());
    }

    #[test]
    fn test_signal_rejected_when_daily_limit_reached() {
        let config = make_config();
        let checker = RiskChecker::new(config).with_stats(DailyStats {
            orders_today: 20,
            ..Default::default()
        });
        let signal = make_signal("btc_idr");
        let result = checker.check_signal(&signal);
        assert_eq!(result.outcome, RiskOutcome::Rejected);
        assert!(result
            .violations
            .iter()
            .any(|v| v.contains("daily order limit")));
    }

    #[test]
    fn test_signal_rejected_when_risk_exceeds_limit() {
        let config = make_config();
        let mut signal = make_signal("btc_idr");
        signal.estimated_risk_idr = Decimal::new(100_000, 0); // 100K > 50K max
        let checker = RiskChecker::new(config);
        let result = checker.check_signal(&signal);
        assert_eq!(result.outcome, RiskOutcome::Rejected);
        assert!(result.violations.iter().any(|v| v.contains("risk")));
    }

    #[test]
    fn test_signal_rejected_when_pair_not_allowed() {
        let mut config = make_config();
        config.allowed_pairs = vec!["eth_idr".into()];
        let checker = RiskChecker::new(config);
        let signal = make_signal("btc_idr"); // not in allowed list
        let result = checker.check_signal(&signal);
        assert_eq!(result.outcome, RiskOutcome::Rejected);
        assert!(result.violations.iter().any(|v| v.contains("allowed")));
    }

    #[test]
    fn test_signal_rejected_without_stop_loss() {
        let config = make_config();
        let mut signal = make_signal("btc_idr");
        signal.stop_loss = Decimal::ZERO;
        let checker = RiskChecker::new(config);
        let result = checker.check_signal(&signal);
        assert_eq!(result.outcome, RiskOutcome::Rejected);
        assert!(result.violations.iter().any(|v| v.contains("stop loss")));
    }

    #[test]
    fn test_risk_level_calculation() {
        let config = make_config();
        let checker = RiskChecker::new(config).with_stats(DailyStats {
            loss_today_idr: Decimal::new(100_000, 0),
            ..Default::default()
        });
        // 100K / 200K = 50% → Medium
        assert_eq!(checker.current_risk_level(), RiskLevel::Medium);
    }
}
