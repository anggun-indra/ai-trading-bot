//! AI council agents — individual review agents.
//!
//! Each agent specializes in one aspect of risk review.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use domain::types::*;
use domain::enums::*;

/// Response from a single council agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub agent: String,
    pub vote: CouncilVote,
    pub confidence: f64,
    pub reason: String,
    pub constraints: Option<serde_json::Value>,
}

impl AgentResponse {
    pub fn reject(agent: &str, confidence: f64, reason: &str) -> Self {
        Self {
            agent: agent.into(),
            vote: CouncilVote::Reject,
            confidence,
            reason: reason.into(),
            constraints: None,
        }
    }

    pub fn approve(agent: &str, confidence: f64, reason: &str) -> Self {
        Self {
            agent: agent.into(),
            vote: CouncilVote::Approve,
            confidence,
            reason: reason.into(),
            constraints: None,
        }
    }

    pub fn abstain(agent: &str, reason: &str) -> Self {
        Self {
            agent: agent.into(),
            vote: CouncilVote::Abstain,
            confidence: 0.0,
            reason: reason.into(),
            constraints: None,
        }
    }
}

/// Trait for a council agent.
#[async_trait]
pub trait Agent: Send + Sync {
    /// Unique name of this agent.
    fn name(&self) -> &str;

    /// Review a trading signal.
    async fn review(&self, signal: &TradingSignal, ticker: Option<&Ticker>) -> AgentResponse;
}

/// Market regime agent — checks if market conditions are suitable.
pub struct MarketRegimeAgent {
    max_volatility: rust_decimal::Decimal,
}

impl MarketRegimeAgent {
    pub fn new() -> Self {
        Self {
            max_volatility: rust_decimal::Decimal::new(500_000_000, 0), // 500M IDR daily range
        }
    }
}

impl Default for MarketRegimeAgent {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Agent for MarketRegimeAgent {
    fn name(&self) -> &str {
        "market_regime_agent"
    }

    async fn review(&self, signal: &TradingSignal, ticker: Option<&Ticker>) -> AgentResponse {
        if let Some(t) = ticker {
            let daily_range = t.high - t.low;
            if daily_range > self.max_volatility {
                return AgentResponse::reject(
                    self.name(),
                    0.85,
                    &format!("Market volatility too high: daily range {} exceeds max {}",
                        daily_range, self.max_volatility),
                );
            }
        }

        // Check signal expiry
        if signal.expires_at < chrono::Utc::now() {
            return AgentResponse::reject(
                self.name(),
                0.95,
                "Signal has expired",
            );
        }

        // Check signal strength
        if signal.strength < rust_decimal::Decimal::new(3000, 4) {
            return AgentResponse::reject(
                self.name(),
                0.70,
                "Signal strength below minimum threshold",
            );
        }

        AgentResponse::approve(
            self.name(),
            0.80,
            "Market conditions acceptable",
        )
    }
}

/// Risk limit agent — checks against risk config limits.
pub struct RiskLimitAgent {
    max_position_idr: rust_decimal::Decimal,
}

impl RiskLimitAgent {
    pub fn new(max_position_idr: rust_decimal::Decimal) -> Self {
        Self { max_position_idr }
    }
}

impl Default for RiskLimitAgent {
    fn default() -> Self {
        Self {
            max_position_idr: rust_decimal::Decimal::new(500_000, 0),
        }
    }
}

#[async_trait]
impl Agent for RiskLimitAgent {
    fn name(&self) -> &str {
        "risk_limit_agent"
    }

    async fn review(&self, signal: &TradingSignal, _ticker: Option<&Ticker>) -> AgentResponse {
        if signal.estimated_risk_idr > self.max_position_idr {
            return AgentResponse::reject(
                self.name(),
                0.90,
                &format!(
                    "Estimated risk {} IDR exceeds limit {} IDR",
                    signal.estimated_risk_idr, self.max_position_idr
                ),
            );
        }

        if signal.stop_loss.is_zero() {
            return AgentResponse::reject(
                self.name(),
                0.95,
                "No stop loss defined",
            );
        }

        if signal.take_profit.is_zero() {
            return AgentResponse::reject(
                self.name(),
                0.95,
                "No take profit defined",
            );
        }

        AgentResponse::approve(
            self.name(),
            0.85,
            "Risk parameters within limits",
        )
    }
}

/// Technical quality agent — checks feature quality.
pub struct TechnicalQualityAgent;

impl TechnicalQualityAgent {
    pub fn new() -> Self {
        Self
    }
}

impl Default for TechnicalQualityAgent {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Agent for TechnicalQualityAgent {
    fn name(&self) -> &str {
        "technical_quality_agent"
    }

    async fn review(&self, signal: &TradingSignal, _ticker: Option<&Ticker>) -> AgentResponse {
        let features = &signal.features;

        // Check RSI is in valid range
        if let Some(rsi) = features.rsi_14 {
            if rsi > rust_decimal::Decimal::new(10000, 4) {
                return AgentResponse::reject(
                    self.name(),
                    0.75,
                    "RSI value out of valid range",
                );
            }
        }

        // Check we have enough indicators for confidence
        let indicator_count = [
            features.rsi_14.is_some(),
            features.macd.is_some(),
            features.sma_20.is_some(),
            features.bb_upper.is_some(),
        ].iter().filter(|&&x| x).count();

        if indicator_count < 2 {
            return AgentResponse::abstain(
                self.name(),
                "Insufficient technical indicators for review",
            );
        }

        AgentResponse::approve(
            self.name(),
            0.78,
            "Technical quality acceptable",
        )
    }
}