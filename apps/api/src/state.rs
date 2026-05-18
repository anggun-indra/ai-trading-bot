//! Shared application state — injected into all handlers.

use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use sqlx::PgPool;
use redis::aio::ConnectionManager;
use uuid::Uuid;

use domain::config::AppConfig;
use domain::types::{Order, TradingSignal};
use exchange_indodax::{trait_::ExchangeClient, MockExchangeClient};
use risk_engine::RiskChecker;
use domain::types::RiskConfig;
use ai_council::MockCouncil;
use journal::JournalRepository;
use portfolio::PortfolioTracker;
use notifier::Notifier;

/// In-memory signal store — production: replace with DB-backed store.
pub type SignalStore = Arc<Mutex<HashMap<Uuid, TradingSignal>>>;

/// In-memory paper order store — production: replace with DB-backed store.
pub type PaperOrderStore = Arc<Mutex<HashMap<Uuid, Order>>>;

/// Application state — shared across all request handlers.
#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub exchange: Arc<dyn ExchangeClient>,
    pub risk_checker: Arc<parking_lot::RwLock<RiskChecker>>,
    pub council: Arc<MockCouncil>,
    pub journal: Arc<JournalRepository>,
    pub portfolio: Arc<portfolio::PortfolioTracker>,
    pub notifier: Arc<Notifier>,
    pub db_pool: PgPool,
    pub redis: ConnectionManager,
    /// In-memory signal store (MVP). Thread-safe.
    pub signal_store: SignalStore,
    /// In-memory paper order store (MVP). Thread-safe.
    pub paper_order_store: PaperOrderStore,
}

impl AppState {
    pub fn new(
        config: AppConfig,
        db_pool: PgPool,
        redis: ConnectionManager,
    ) -> Self {
        // Always use mock exchange in MVP
        let exchange: Arc<dyn ExchangeClient> = Arc::new(MockExchangeClient::new());

        let risk_config = RiskConfig::default();
        let risk_checker = Arc::new(parking_lot::RwLock::new(RiskChecker::new(risk_config)));

        let council = Arc::new(MockCouncil::new());
        let journal = Arc::new(JournalRepository::new(db_pool.clone()));
        let portfolio = Arc::new(PortfolioTracker::new());
        let notifier = Arc::new(Notifier::new());

        // Initialize in-memory stores
        let signal_store: SignalStore = Arc::new(Mutex::new(HashMap::new()));
        let paper_order_store: PaperOrderStore = Arc::new(Mutex::new(HashMap::new()));

        Self {
            config,
            exchange,
            risk_checker,
            council,
            journal,
            portfolio,
            notifier,
            db_pool,
            redis,
            signal_store,
            paper_order_store,
        }
    }

    /// Check if live trading is allowed.
    pub fn can_trade_live(&self) -> bool {
        !self.config.app.paper_only
            && self.config.app.live_trading_enabled
            && self.config.app.exchange_trading_enabled
            && !self.config.app.kill_switch
    }

    /// Check if paper trading is available.
    pub fn is_paper_enabled(&self) -> bool {
        self.config.app.paper_only || self.can_trade_live()
    }
}
