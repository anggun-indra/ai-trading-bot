//! API server entry point.

use axum::serve;
use std::path::Path;
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

use api::{create_router, ApiConfig, AppState};
use domain::config::AppConfig;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,trading_bot=debug"));

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().with_ansi(true))
        .init();

    tracing::info!("Starting Indodax AI Trading Bot API");

    // Load config
    let config = AppConfig::default();
    tracing::info!(
        paper_only = config.app.paper_only,
        live_trading = config.app.live_trading_enabled,
        kill_switch = config.app.kill_switch,
        "configuration loaded"
    );

    // Safety check: warn if live trading might be enabled
    if !config.app.paper_only {
        tracing::warn!(
            "PAPER_ONLY is FALSE — bot may execute real trades. Ensure this is intentional."
        );
    }

    // Connect to PostgreSQL
    let db_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database.url)
        .await
        .map_err(|e| anyhow::anyhow!("failed to connect to database: {}", e))?;

    tracing::info!("connected to PostgreSQL");

    // Run migrations
    run_migrations(&db_pool).await?;

    // Connect to Redis
    let redis_client = redis::Client::open(config.redis.url.as_str())
        .map_err(|e| anyhow::anyhow!("failed to create Redis client: {}", e))?;
    let redis = redis::aio::ConnectionManager::new(redis_client)
        .await
        .map_err(|e| anyhow::anyhow!("failed to connect to Redis: {}", e))?;

    tracing::info!("connected to Redis");

    // Build application state
    let state = AppState::new(config, db_pool, redis);

    // Create router
    let app = create_router(state).layer(TraceLayer::new_for_http());

    // Start server
    let api_config = ApiConfig::default();
    let addr = api_config.addr();
    let listener = TcpListener::bind(&addr)
        .await
        .map_err(|e| anyhow::anyhow!("failed to bind to {}: {}", addr, e))?;

    tracing::info!("API server listening on http://{}", addr);

    serve(listener, app).await?;

    Ok(())
}

async fn run_migrations(pool: &sqlx::PgPool) -> anyhow::Result<()> {
    // Run all SQL migrations from the migrations directory
    let migration_files = ["migrations/001_initial_schema.sql"];

    for file in migration_files {
        if Path::new(file).exists() {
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
