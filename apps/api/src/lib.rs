//! Indodax AI Trading Bot — API Server
//!
//! Axum-based HTTP API providing:
//! - Health check
//! - Bot status
//! - Market data (pairs, ticker)
//! - Signals (list, generate)
//! - Paper orders (list, create, cancel)
//! - Risk config (get, update)
//! - Journal (read)
//! - Emergency stop / resume

mod config;
mod handlers;
mod routes;
mod state;
pub use handlers::{validate_request, CreateOrderRequest};
// validate_request intentionally re-exported for test + future use
mod error;
mod validation;

pub use config::ApiConfig;
pub use routes::create_router;
pub use state::AppState;
