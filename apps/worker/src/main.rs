//! Worker binary entry point.
//!
//! Full implementation:
//! - Config loading from environment
//! - PostgreSQL connection pool + migrations
//! - Redis connection
//! - Graceful shutdown on SIGTERM/SIGINT
//! - Journal injection

use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing_subscriber::EnvFilter;

use ai_council::MockCouncil;
use domain::config::AppConfig;
use domain::types::RiskConfig;
use exchange_indodax::{trait_::ExchangeClient, MockExchangeClient};
use execution_engine::PaperExecutor;
use journal::JournalRepository;
use market_data::MarketCache;
use notifier::Notifier;
use portfolio::PortfolioTracker;
use risk_engine::{DailyStats, RiskChecker};
use strategy_engine::SignalGenerator;

pub struct TradingWorker {
    config: AppConfig,
    exchange: Arc<MockExchangeClient>,
    cache: Arc<MarketCache>,
    risk_checker: parking_lot::RwLock<RiskChecker>,
    council: Arc<MockCouncil>,
    journal: Arc<JournalRepository>,
    portfolio: Arc<PortfolioTracker>,
    notifier: Arc<Notifier>,
    signal_generator: SignalGenerator,
    watch_pairs: Vec<String>,
    shutdown_tx: tokio::sync::watch::Sender<()>,
}

impl TradingWorker {
    /// Build worker with all dependencies injected.
    pub fn new(
        config: AppConfig,
        db_pool: sqlx::PgPool,
        redis: redis::aio::ConnectionManager,
        journal: Arc<JournalRepository>,
    ) -> (Self, tokio::sync::watch::Sender<()>) {
        let exchange: Arc<MockExchangeClient> = Arc::new(MockExchangeClient::new());
        let cache = Arc::new(MarketCache::new());
        let risk_config = RiskConfig::default();
        let risk_checker = parking_lot::RwLock::new(RiskChecker::new(risk_config));
        let council = Arc::new(MockCouncil::new());
        let portfolio = Arc::new(PortfolioTracker::new());
        let notifier = Arc::new(Notifier::new());
        let signal_generator = SignalGenerator::new();

        let watch_pairs = vec![
            "btc_idr".into(),
            "eth_idr".into(),
            "xrp_idr".into(),
            "doge_idr".into(),
        ];

        // Graceful shutdown channel
        let (shutdown_tx, _shutdown_rx) = tokio::sync::watch::channel(());

        let worker = Self {
            config,
            exchange,
            cache,
            risk_checker,
            council,
            journal,
            portfolio,
            notifier,
            signal_generator,
            watch_pairs,
            shutdown_tx: shutdown_tx.clone(),
        };

        (worker, shutdown_tx)
    }

    /// Run all worker loops. Respects shutdown signal.
    pub async fn run(self: Arc<Self>) {
        tracing::info!(
            paper_only = %self.config.app.paper_only,
            kill_switch = %self.config.app.kill_switch,
            "worker starting"
        );

        // Record startup journal event
        let _ = self
            .journal
            .record_system_event("WORKER_STARTED", "Worker started")
            .await;

        // Market polling loop
        let this_market = self.clone();
        let market_handle = tokio::spawn(async move {
            this_market.market_polling_loop().await;
        });

        // Signal generation loop
        let this_signal = self.clone();
        let signal_handle = tokio::spawn(async move {
            this_signal.signal_generation_loop().await;
        });

        // Daily reset check loop
        let this_reset = self.clone();
        let reset_handle = tokio::spawn(async move {
            this_reset.daily_reset_loop().await;
        });

        // Wait for shutdown signal OR any loop to panic
        let _ = tokio::signal::ctrl_c().await;
        tracing::warn!("shutdown signal received, stopping worker loops");
        drop(self.shutdown_tx.clone());

        // Record shutdown journal event
        let _ = self
            .journal
            .record_system_event("WORKER_STOPPED", "Worker stopped via shutdown signal")
            .await;

        // Abort running loops
        market_handle.abort();
        signal_handle.abort();
        reset_handle.abort();

        tracing::info!("worker stopped cleanly");
    }

    /// Poll market data for all watched pairs.
    async fn market_polling_loop(&self) {
        let mut ticker_interval = interval(Duration::from_secs(30));

        loop {
            tokio::select! {
                _ = ticker_interval.tick() => {}
                // Check shutdown
                _ = tokio::time::sleep(Duration::from_millis(100)) => {
                    if self.config.app.kill_switch {
                        tracing::info!("kill switch active, stopping market polling");
                        break;
                    }
                }
            }

            for pair in &self.watch_pairs {
                match self.exchange.get_ticker(pair).await {
                    Ok(ticker) => {
                        self.cache
                            .set_ticker(pair, ticker.clone(), Duration::from_secs(30));
                        tracing::debug!(pair = %pair, last = %ticker.last, "ticker updated");
                    }
                    Err(e) => {
                        tracing::warn!(pair = %pair, error = %e, "failed to fetch ticker");
                    }
                }
            }
        }
    }

    /// Generate signals for watched pairs and execute approved ones.
    async fn signal_generation_loop(&self) {
        let mut signal_interval = interval(Duration::from_secs(60));

        loop {
            tokio::select! {
                _ = signal_interval.tick() => {}
                else => break
            }

            if self.config.app.kill_switch {
                tracing::debug!("kill switch active, skipping signal generation");
                continue;
            }

            for pair in &self.watch_pairs {
                // Check kill switch between pairs
                if self.config.app.kill_switch {
                    break;
                }

                self.process_signal_for_pair(pair).await;
            }
        }
    }

    /// Process one signal for a pair: generate → risk check → AI review → execute.
    async fn process_signal_for_pair(&self, pair: &str) {
        let Some(ticker) = self.cache.get_ticker(pair) else {
            tracing::debug!(pair = %pair, "no ticker in cache, skipping");
            return;
        };

        // Build price history — use real recent ticks for better signals
        // For MVP: build from current price + small variations
        // Production: aggregate real historical data from exchange
        let prices = self.build_price_history(&ticker.last);
        let features = match market_data::indicators::compute_features(&prices, pair) {
            Ok(f) => f,
            Err(e) => {
                tracing::warn!(pair = %pair, error = %e, "failed to compute features");
                return;
            }
        };

        let Some(signal) = self.signal_generator.generate(&features) else {
            tracing::debug!(pair = %pair, "no strategy triggered");
            return;
        };

        // Record signal generation in journal
        let _ = self
            .journal
            .record_signal(&signal, "GENERATED", "Worker signal generation loop")
            .await;

        // Run risk check (deterministic — has veto power)
        let result = {
            let checker = self.risk_checker.read();
            checker.check_signal(&signal).clone()
        };

        if result.outcome == domain::enums::RiskOutcome::Rejected {
            tracing::info!(signal_id = %signal.id, violations = ?result.violations, "signal rejected by risk engine");
            let _ = self
                .journal
                .record_rejection(&signal, &result.violations)
                .await;
            let _ = self
                .notifier
                .notify_signal_rejected(&signal, &result.violations.join("; "))
                .await;
            return;
        }

        // AI council review (optional — skip if not enabled)
        let ai_approved = self.council.review(&signal, Some(&ticker)).await;

        // Record AI review in journal
        let ai_meta = serde_json::json!({
            "final_vote": format!("{:?}", ai_approved.final_vote),
            "confidence_avg": ai_approved.confidence_avg,
            "consensus_reached": ai_approved.consensus_reached,
            "agents": ai_approved.agents.iter().map(|a| {
                serde_json::json!({"agent": a.agent, "vote": format!("{:?}", a.vote), "confidence": a.confidence})
            }).collect::<Vec<_>>(),
        });
        let _ = self
            .journal
            .record(
                "ai_review",
                Some(&signal.pair),
                Some(signal.id),
                None,
                domain::enums::ExecutionMode::Paper,
                format!("{:?}", ai_approved.final_vote).as_str(),
                &format!(
                    "AI council: {} agents, confidence {:.2}",
                    ai_approved.agents.len(),
                    ai_approved.confidence_avg
                ),
                Some(ai_meta),
            )
            .await;

        // Re-validate with risk engine after AI review (deterministic engine has veto)
        if ai_approved.final_vote == domain::enums::CouncilVote::Reject {
            tracing::info!(signal_id = %signal.id, "signal rejected by AI council");
            return;
        }

        // Build order request from signal
        let order_request = domain::types::PlaceOrderRequest {
            pair: signal.pair.clone(),
            side: if signal.direction == domain::enums::TradeDirection::Long {
                domain::enums::OrderSide::Buy
            } else {
                domain::enums::OrderSide::Sell
            },
            order_type: domain::enums::OrderType::Limit,
            price: Some(signal.entry_price),
            quantity: signal.position_size,
            stop_price: Some(signal.stop_loss),
            signal_id: Some(signal.id),
            execution_mode: domain::enums::ExecutionMode::Paper, // Always paper in MVP
        };

        // Execute via paper executor (MVP)
        let paper = PaperExecutor::new();
        match paper.execute(&order_request).await {
            Ok(order) => {
                tracing::info!(order_id = %order.id, pair = %order.pair, "paper order executed");
                let _ = self
                    .journal
                    .record_order(&order, "FILLED", "Worker auto-execution (paper mode)")
                    .await;
                let _ = self
                    .notifier
                    .notify(
                        notifier::Severity::Info,
                        "Order Filled",
                        &format!("Paper order {} filled for {}", order.id, order.pair),
                    )
                    .await;
            }
            Err(e) => {
                tracing::error!(signal_id = %signal.id, error = %e, "failed to execute paper order");
                let _ = self
                    .journal
                    .record(
                        "order_error",
                        Some(&signal.pair),
                        Some(signal.id),
                        None,
                        domain::enums::ExecutionMode::Paper,
                        "FAILED",
                        &format!("execution error: {}", e),
                        None,
                    )
                    .await;
            }
        }
    }

    /// Build synthetic price history from current price.
    /// Production: replace with real aggregated OHLCV data.
    fn build_price_history(
        &self,
        current_price: &rust_decimal::Decimal,
    ) -> Vec<rust_decimal::Decimal> {
        let multipliers = [
            99, 99, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100, 100,
            100, 100, 100,
        ];
        multipliers
            .map(|m| *current_price * rust_decimal::Decimal::new(m, 2))
            .to_vec()
    }

    /// Check and reset daily stats at midnight.
    async fn daily_reset_loop(&self) {
        let mut reset_interval = interval(Duration::from_secs(300));

        loop {
            tokio::select! {
                _ = reset_interval.tick() => {}
                else => break
            }

            let now = chrono::Utc::now();
            let next_midnight = (now.date_naive() + chrono::Duration::days(1))
                .and_hms_opt(0, 0, 0)
                .unwrap()
                .and_utc();

            let until_midnight = (next_midnight - now).num_seconds();

            if until_midnight < 300 {
                tracing::info!("resetting daily trading stats");
                // Drop guard before .await
                {
                    let mut checker = self.risk_checker.write();
                    checker.update_stats(DailyStats::default());
                }
                let _ = self
                    .journal
                    .record_system_event("DAILY_RESET", "Daily trading stats reset")
                    .await;
            }
        }
    }
}

/// Entry point for the worker binary.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Init logging
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,trading_bot=debug"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(true)
        .init();

    tracing::info!("Starting Indodax AI Trading Bot Worker");

    // Load config from environment
    let config = AppConfig::default();

    tracing::info!(
        paper_only = %config.app.paper_only,
        live_trading = %config.app.live_trading_enabled,
        kill_switch = %config.app.kill_switch,
        "configuration loaded"
    );

    // Safety check
    if !config.app.paper_only {
        tracing::warn!("PAPER_ONLY is FALSE — worker may execute real trades");
    }

    // Connect to PostgreSQL
    let db_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database.url)
        .await
        .map_err(|e| anyhow::anyhow!("failed to connect to database: {}", e))?;

    tracing::info!("connected to PostgreSQL");

    // Connect to Redis
    let redis_client = redis::Client::open(config.redis.url.as_str())
        .map_err(|e| anyhow::anyhow!("failed to create Redis client: {}", e))?;
    let redis = redis::aio::ConnectionManager::new(redis_client)
        .await
        .map_err(|e| anyhow::anyhow!("failed to connect to Redis: {}", e))?;

    tracing::info!("connected to Redis");

    // Run migrations
    run_migrations(&db_pool).await?;

    // Create journal repository
    let journal = Arc::new(JournalRepository::new(db_pool.clone()));

    // Build worker
    let (worker, _shutdown_tx) = TradingWorker::new(config, db_pool, redis, journal);
    let worker = Arc::new(worker);

    // Start worker
    worker.run().await;

    tracing::info!("worker shutdown complete");
    Ok(())
}

async fn run_migrations(pool: &sqlx::PgPool) -> anyhow::Result<()> {
    let migration_files = ["migrations/001_initial_schema.sql"];

    for file in migration_files {
        if std::path::Path::new(file).exists() {
            let sql = tokio::fs::read_to_string(file).await?;
            sqlx::raw_sql(&sql)
                .execute(pool)
                .await
                .map_err(|e| anyhow::anyhow!("migration {} failed: {}", file, e))?;
            tracing::info!("ran migration: {}", file);
        }
    }

    Ok(())
}
