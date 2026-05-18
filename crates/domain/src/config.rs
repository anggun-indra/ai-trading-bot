//! Application configuration loaded from environment / config files.
//!
//! Safety flags are always set to safe defaults. Live trading must be
//! explicitly enabled.

use std::env;
use rust_decimal::Decimal;
use serde::Deserialize;


/// Root application configuration.
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub app: AppSection,
    pub database: DatabaseSection,
    pub redis: RedisSection,
    pub exchange: ExchangeSection,
    pub ai_council: AiCouncilSection,
    pub logging: LoggingSection,
    pub risk: RiskSection,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AppSection {
    pub host: String,
    pub port: u16,
    pub paper_only: bool,
    pub live_trading_enabled: bool,
    pub exchange_trading_enabled: bool,
    pub kill_switch: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseSection {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RedisSection {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ExchangeSection {
    pub public_api: String,
    pub trade_api: String,
    pub use_sandbox: bool,
    pub api_key: Option<String>,
    pub api_secret: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AiCouncilSection {
    pub enabled: bool,
    pub api_key: Option<String>,
    pub model: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingSection {
    pub level: String,
    pub format: String,
    pub dir: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RiskSection {
    pub max_risk_per_trade_idr: Decimal,
    pub max_daily_loss_idr: Decimal,
    pub max_daily_orders: i32,
    pub max_open_positions: i32,
    pub max_allocation_per_asset_idr: Decimal,
    pub min_liquidity_idr: Decimal,
    pub max_spread_bps: i32,
    pub stop_loss_required: bool,
    pub take_profit_required: bool,
    pub allowed_pairs: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            app: AppSection {
                host: "0.0.0.0".into(),
                port: 8080,
                paper_only: env::var("PAPER_ONLY")
                    .map(|v| v.parse().unwrap_or(true))
                    .unwrap_or(true),
                live_trading_enabled: env::var("LIVE_TRADING_ENABLED")
                    .map(|v| v.parse().unwrap_or(false))
                    .unwrap_or(false),
                exchange_trading_enabled: env::var("EXCHANGE_TRADING_ENABLED")
                    .map(|v| v.parse().unwrap_or(false))
                    .unwrap_or(false),
                kill_switch: env::var("KILL_SWITCH")
                    .map(|v| v.parse().unwrap_or(false))
                    .unwrap_or(false),
            },
            database: DatabaseSection {
                url: env::var("DATABASE_URL")
                    .unwrap_or_else(|_| "postgres://botuser:botpass@localhost:5432/tradingbot".into()),
            },
            redis: RedisSection {
                url: env::var("REDIS_URL")
                    .unwrap_or_else(|_| "redis://localhost:6379".into()),
            },
            exchange: ExchangeSection {
                public_api: env::var("INDODAX_PUBLIC_API")
                    .unwrap_or_else(|_| "https://indodax.com/api".into()),
                trade_api: env::var("INDODAX_TRADE_API")
                    .unwrap_or_else(|_| "https://indodax.com/t-api".into()),
                use_sandbox: env::var("INDODAX_USE_SANDBOX")
                    .map(|v| v.parse().unwrap_or(true))
                    .unwrap_or(true),
                api_key: env::var("INDODAX_API_KEY").ok(),
                api_secret: env::var("INDODAX_API_SECRET").ok(),
            },
            ai_council: AiCouncilSection {
                enabled: env::var("AI_COUNCIL_ENABLED")
                    .map(|v| v.parse().unwrap_or(false))
                    .unwrap_or(false),
                api_key: env::var("ANTHROPIC_API_KEY").ok(),
                model: env::var("AI_COUNCIL_MODEL")
                    .unwrap_or_else(|_| "claude-3-5-sonnet-latest".into()),
            },
            logging: LoggingSection {
                level: env::var("RUST_LOG")
                    .unwrap_or_else(|_| "info,trading_bot=debug".into()),
                format: env::var("LOG_FORMAT")
                    .unwrap_or_else(|_| "pretty".into()),
                dir: env::var("LOG_DIR")
                    .unwrap_or_else(|_| "./logs".into()),
            },
            risk: RiskSection {
                max_risk_per_trade_idr: env::var("MAX_RISK_PER_TRADE_IDR")
                    .map(|v| v.parse().unwrap_or(Decimal::new(50_000, 0)))
                    .unwrap_or(Decimal::new(50_000, 0)),
                max_daily_loss_idr: env::var("MAX_DAILY_LOSS_IDR")
                    .map(|v| v.parse().unwrap_or(Decimal::new(200_000, 0)))
                    .unwrap_or(Decimal::new(200_000, 0)),
                max_daily_orders: env::var("MAX_DAILY_ORDERS")
                    .map(|v| v.parse().unwrap_or(20))
                    .unwrap_or(20),
                max_open_positions: env::var("MAX_OPEN_POSITIONS")
                    .map(|v| v.parse().unwrap_or(5))
                    .unwrap_or(5),
                max_allocation_per_asset_idr: env::var("MAX_ALLOCATION_PER_ASSET_IDR")
                    .map(|v| v.parse().unwrap_or(Decimal::new(500_000, 0)))
                    .unwrap_or(Decimal::new(500_000, 0)),
                min_liquidity_idr: env::var("MIN_LIQUIDITY_IDR")
                    .map(|v| v.parse().unwrap_or(Decimal::new(10_000_000, 0)))
                    .unwrap_or(Decimal::new(10_000_000, 0)),
                max_spread_bps: env::var("MAX_SPREAD_BPS")
                    .map(|v| v.parse().unwrap_or(50))
                    .unwrap_or(50),
                stop_loss_required: env::var("STOP_LOSS_REQUIRED")
                    .map(|v| v.parse().unwrap_or(true))
                    .unwrap_or(true),
                take_profit_required: env::var("TAKE_PROFIT_REQUIRED")
                    .map(|v| v.parse().unwrap_or(true))
                    .unwrap_or(true),
                allowed_pairs: env::var("ALLOWED_PAIRS")
                    .ok()
                    .map(|v| v.split(',').map(|s| s.trim().to_string()).collect())
                    .unwrap_or_default(),
            },
        }
    }
}

/// Safety gate — all conditions required for live trading.
pub fn can_trade_live(config: &AppConfig) -> bool {
    !config.app.paper_only
        && config.app.live_trading_enabled
        && config.app.exchange_trading_enabled
        && !config.app.kill_switch
}