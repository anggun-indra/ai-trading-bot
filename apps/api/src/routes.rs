//! HTTP route definitions.
//!
//! All API routes are prefixed with /api. Health check is at /health (no prefix).

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use tower_http::cors::CorsLayer;

use super::handlers::*;
use super::state::AppState;

pub fn create_router(state: AppState) -> Router {
    let cors = CorsLayer::permissive();

    Router::new()
        // Health check (no /api/ prefix per standard practice)
        .route("/health", get(health_handler))
        // Bot status
        .route("/api/bot/status", get(bot_status_handler))
        // Market
        .route("/api/market/pairs", get(market_pairs_handler))
        .route("/api/market/ticker/:pair", get(market_ticker_handler))
        // Signals
        .route("/api/signals", get(signals_list_handler))
        .route("/api/signals/generate", post(signals_generate_handler))
        // Paper orders
        .route("/api/paper/orders", get(paper_orders_list_handler))
        .route("/api/paper/orders", post(paper_orders_create_handler))
        .route("/api/paper/orders/:id", delete(paper_orders_cancel_handler))
        // Risk config
        .route("/api/risk/config", get(risk_config_handler))
        .route("/api/risk/config", put(risk_config_update_handler))
        // Journal
        .route("/api/journal", get(journal_handler))
        // Bot control
        .route("/api/bot/emergency-stop", post(emergency_stop_handler))
        .route("/api/bot/resume-paper", post(resume_paper_handler))
        // AI Council
        .route(
            "/api/council/review/:signal_id",
            get(council_review_handler),
        )
        // Portfolio
        .route("/api/portfolio/positions", get(portfolio_positions_handler))
        // System logs (SSE stream + query)
        .route("/api/logs", get(logs_handler))
        .route("/api/logs/stream", get(logs_stream_handler))
        .with_state(state)
        .layer(cors)
}
