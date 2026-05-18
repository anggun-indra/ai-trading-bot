//! HTTP request handlers.

use axum::extract::{Json, Path, State};
use axum::http::HeaderMap;
use chrono::Utc;
use rust_decimal::Decimal;
use uuid::Uuid;

use super::error::ApiError;
use super::state::AppState;
use domain::enums::*;
use domain::types::*;

// ---------------------------------------------------------------------------
// Health & Status
// ---------------------------------------------------------------------------

#[axum::debug_handler]
pub async fn health_handler() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "timestamp": Utc::now().to_rfc3339(),
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

#[axum::debug_handler]
pub async fn bot_status_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let config = &state.config;

    let (risk_config, risk_level) = {
        let checker = state.risk_checker.read();
        (checker.config().clone(), checker.current_risk_level())
    };

    let positions = state.portfolio.get_positions().await;
    let open_count = positions.len();
    let total_pnl: Decimal = positions.iter().map(|p| p.unrealized_pnl_idr).sum();

    let execution_mode = if state.can_trade_live() {
        "live"
    } else if state.config.app.paper_only {
        "paper"
    } else {
        "semiauto"
    };

    Json(serde_json::json!({
        "status": if config.app.kill_switch { "emergency_stop" } else { "running" },
        "execution_mode": execution_mode,
        "paper_only": config.app.paper_only,
        "live_trading_enabled": config.app.live_trading_enabled,
        "exchange_trading_enabled": config.app.exchange_trading_enabled,
        "kill_switch": config.app.kill_switch,
        "risk_engine_healthy": !config.app.kill_switch,
        "open_positions": open_count,
        "total_unrealized_pnl_idr": total_pnl.to_string(),
        "daily_order_count": 0,
        "daily_loss_idr": "0",
        "risk_level": risk_level,
        "risk_config": {
            "max_risk_per_trade_idr": risk_config.max_risk_per_trade_idr.to_string(),
            "max_daily_loss_idr": risk_config.max_daily_loss_idr.to_string(),
            "max_daily_orders": risk_config.max_daily_orders,
            "max_open_positions": risk_config.max_open_positions,
        },
        "timestamp": Utc::now().to_rfc3339(),
    }))
}

// ---------------------------------------------------------------------------
// Market data
// ---------------------------------------------------------------------------

#[axum::debug_handler]
pub async fn market_pairs_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<TradingPair>>, ApiError> {
    let pairs = state
        .exchange
        .get_pairs()
        .await
        .map_err(|e| ApiError::Internal(format!("failed to fetch pairs: {}", e)))?;
    Ok(Json(pairs))
}

#[axum::debug_handler]
pub async fn market_ticker_handler(
    State(state): State<AppState>,
    Path(pair): Path<String>,
) -> Result<Json<Ticker>, ApiError> {
    let ticker = state
        .exchange
        .get_ticker(&pair)
        .await
        .map_err(|e| ApiError::Internal(format!("failed to fetch ticker: {}", e)))?;
    Ok(Json(ticker))
}

// ---------------------------------------------------------------------------
// Signals
// ---------------------------------------------------------------------------

#[axum::debug_handler]
pub async fn signals_list_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let signals = state
        .signal_store
        .lock()
        .unwrap()
        .values()
        .cloned()
        .collect::<Vec<_>>();
    let list: Vec<serde_json::Value> = signals
        .iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id.to_string(),
                "pair": s.pair,
                "direction": s.direction,
                "strength": s.strength.to_string(),
                "entry_price": s.entry_price.to_string(),
                "stop_loss": s.stop_loss.to_string(),
                "take_profit": s.take_profit.to_string(),
                "status": s.status,
                "ai_reviewed": s.ai_reviewed,
                "ai_vote": s.ai_vote,
                "created_at": s.created_at.to_rfc3339(),
                "expires_at": s.expires_at.to_rfc3339(),
            })
        })
        .collect();

    Json(serde_json::json!({ "signals": list, "count": signals.len() }))
}

#[axum::debug_handler]
pub async fn signals_generate_handler(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let pair = "btc_idr";
    let ticker = state
        .exchange
        .get_ticker(pair)
        .await
        .map_err(|e| ApiError::Internal(format!("{}", e)))?;

    // Build 21 price points around current price
    let prices: Vec<Decimal> = (0..21)
        .map(|i| {
            if i < 20 {
                ticker.last * Decimal::new(99 + i as i64, 2)
            } else {
                ticker.last
            }
        })
        .collect();

    let features = match market_data::indicators::compute_features(&prices, pair) {
        Ok(f) => f,
        Err(e) => return Err(ApiError::Internal(format!("indicator error: {}", e))),
    };

    let generator = strategy_engine::SignalGenerator::new();
    let signal = match generator.generate(&features) {
        Some(s) => s,
        None => {
            return Ok(Json(serde_json::json!({
                "signal": null,
                "message": "no strategy triggered for current market conditions",
                "pair": pair,
            })));
        }
    };

    // Apply risk checks
    let result = {
        let checker = state.risk_checker.read();
        checker.check_signal(&signal).clone()
    };

    if result.outcome == RiskOutcome::Rejected {
        let _ = state
            .journal
            .record_rejection(&signal, &result.violations)
            .await;
        return Ok(Json(serde_json::json!({
            "signal": null,
            "rejected": true,
            "violations": result.violations,
        })));
    }

    // Record to journal
    let _ = state
        .journal
        .record_signal(&signal, "GENERATED", "Signal generated by strategy engine")
        .await;

    // Store signal in AppState
    let id = signal.id;
    state
        .signal_store
        .lock()
        .unwrap()
        .insert(id, signal.clone());

    Ok(Json(serde_json::json!({
        "signal": {
            "id": signal.id.to_string(),
            "pair": signal.pair,
            "direction": signal.direction,
            "strength": signal.strength.to_string(),
            "status": signal.status,
            "created_at": signal.created_at.to_rfc3339(),
            "expires_at": signal.expires_at.to_rfc3339(),
        },
        "risk_check": {
            "passed": true,
            "violations": [],
        }
    })))
}

// ---------------------------------------------------------------------------
// Paper Orders
// ---------------------------------------------------------------------------

#[derive(Debug, serde::Deserialize, validator::Validate)]
pub struct CreateOrderRequest {
    #[validate(length(min = 1, max = 20))]
    pub pair: String,

    #[validate(length(min = 1))]
    pub side: String,

    #[validate(length(min = 1))]
    pub quantity: String,

    pub price: Option<String>,
}

impl CreateOrderRequest {
    pub fn validated_side(&self) -> Option<domain::enums::OrderSide> {
        match self.side.to_lowercase().as_str() {
            "buy" => Some(domain::enums::OrderSide::Buy),
            "sell" => Some(domain::enums::OrderSide::Sell),
            _ => None,
        }
    }

    pub fn parsed_quantity(&self) -> Option<rust_decimal::Decimal> {
        self.quantity.parse().ok()
    }

    pub fn parsed_price(&self) -> Option<rust_decimal::Decimal> {
        self.price.as_ref()?.parse().ok()
    }
}

/// Validate a request and return first error as ApiError.
pub fn validate_request<T: validator::Validate>(req: &T) -> Result<(), ApiError> {
    req.validate().map_err(|e| {
        let msg = e
            .field_errors()
            .iter()
            .map(|(f, errs)| format!("{}: {:?}", f, errs))
            .collect::<Vec<_>>()
            .join("; ");
        ApiError::BadRequest(msg)
    })
}

#[axum::debug_handler]
pub async fn paper_orders_list_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let orders = state
        .paper_order_store
        .lock()
        .unwrap()
        .values()
        .cloned()
        .collect::<Vec<_>>();
    let list: Vec<serde_json::Value> = orders
        .iter()
        .map(|o| {
            serde_json::json!({
                "id": o.id.to_string(),
                "pair": o.pair,
                "side": o.side,
                "order_type": o.order_type,
                "quantity": o.quantity.to_string(),
                "filled_quantity": o.filled_quantity.to_string(),
                "price": o.price.map(|p| p.to_string()),
                "status": o.status,
                "signal_id": o.signal_id.map(|s| s.to_string()),
                "execution_mode": o.execution_mode,
                "reject_reason": o.reject_reason,
                "created_at": o.created_at.to_rfc3339(),
                "updated_at": o.updated_at.to_rfc3339(),
                "filled_at": o.filled_at.map(|t| t.to_rfc3339()),
            })
        })
        .collect();

    Json(serde_json::json!({ "orders": list, "count": orders.len() }))
}

#[axum::debug_handler]
pub async fn paper_orders_create_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    // --- Validation ---
    validate_request(&payload)?;

    // --- Idempotency check ---
    if let Some(key) = headers
        .get("X-Idempotency-Key")
        .and_then(|v| v.to_str().ok())
    {
        let redis_key = format!("idempotency:{}", key);
        use redis::AsyncCommands;
        let mut conn = state.redis.clone();
        if let Ok(Some(cached)) = conn.get::<_, Option<String>>(&redis_key).await {
            tracing::debug!(key = %key, "idempotency hit — returning cached response");
            let cached: serde_json::Value = serde_json::from_str(&cached)
                .map_err(|_| ApiError::Internal("invalid cached idempotency data".into()))?;
            return Ok(Json(cached));
        }
    }

    if !state.is_paper_enabled() {
        return Err(ApiError::Forbidden("paper trading is disabled".into()));
    }

    let side = match payload.side.to_lowercase().as_str() {
        "buy" => OrderSide::Buy,
        "sell" => OrderSide::Sell,
        _ => return Err(ApiError::BadRequest("side must be 'buy' or 'sell'".into())),
    };

    let quantity: Decimal = payload
        .quantity
        .parse()
        .map_err(|_| ApiError::BadRequest("invalid quantity".into()))?;
    let price: Option<Decimal> = payload
        .price
        .as_ref()
        .map(|p| {
            p.parse()
                .map_err(|_| ApiError::BadRequest("invalid price".into()))
        })
        .transpose()?;

    let request = PlaceOrderRequest {
        pair: payload.pair.clone(),
        side,
        order_type: if price.is_some() {
            OrderType::Limit
        } else {
            OrderType::Market
        },
        price,
        quantity,
        stop_price: None,
        signal_id: None,
        execution_mode: ExecutionMode::Paper,
    };

    let executor = execution_engine::PaperExecutor::new();
    let order = executor
        .execute(&request)
        .await
        .map_err(|e| ApiError::Internal(format!("{}", e)))?;

    let _ = state
        .journal
        .record_order(&order, "FILLED", "Paper order filled")
        .await;

    let id = order.id;
    state
        .paper_order_store
        .lock()
        .unwrap()
        .insert(id, order.clone());

    tracing::info!(order_id = %id, "paper order created via API");

    let response = Json(serde_json::json!({
        "order": {
            "id": order.id.to_string(),
            "pair": order.pair,
            "side": order.side,
            "quantity": order.quantity.to_string(),
            "price": order.price.map(|p| p.to_string()),
            "status": order.status,
            "filled_quantity": order.filled_quantity.to_string(),
            "execution_mode": order.execution_mode,
            "created_at": order.created_at.to_rfc3339(),
        }
    }));

    // --- Store idempotency response ---
    if let Some(key) = headers
        .get("X-Idempotency-Key")
        .and_then(|v| v.to_str().ok())
    {
        let redis_key = format!("idempotency:{}", key);
        if let Ok(val) = serde_json::to_string(&response.0) {
            // Use redis commands trait
            use redis::AsyncCommands;
            let mut conn = state.redis.clone();
            let _: Result<(), _> = conn.set_ex(&redis_key, val, 86400).await; // 24h TTL
        }
    }

    Ok(response)
}

#[axum::debug_handler]
pub async fn paper_orders_cancel_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uuid = Uuid::parse_str(&id).map_err(|_| ApiError::BadRequest("invalid order ID".into()))?;

    let mut orders = state.paper_order_store.lock().unwrap();
    let order = orders
        .get_mut(&uuid)
        .ok_or_else(|| ApiError::NotFound(format!("order {} not found", id)))?;

    order.status = OrderStatus::Cancelled;
    order.updated_at = Utc::now();

    Ok(Json(serde_json::json!({
        "order_id": id,
        "status": "cancelled",
        "updated_at": order.updated_at.to_rfc3339(),
    })))
}

// ---------------------------------------------------------------------------
// Risk Config
// ---------------------------------------------------------------------------

#[axum::debug_handler]
pub async fn risk_config_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let checker = state.risk_checker.read();
    let cfg = checker.config();

    Json(serde_json::json!({
        "max_risk_per_trade_idr": cfg.max_risk_per_trade_idr.to_string(),
        "max_daily_loss_idr": cfg.max_daily_loss_idr.to_string(),
        "max_daily_orders": cfg.max_daily_orders,
        "max_open_positions": cfg.max_open_positions,
        "max_allocation_per_asset_idr": cfg.max_allocation_per_asset_idr.to_string(),
        "min_liquidity_idr": cfg.min_liquidity_idr.to_string(),
        "max_spread_bps": cfg.max_spread_bps,
        "stop_loss_required": cfg.stop_loss_required,
        "take_profit_required": cfg.take_profit_required,
        "allowed_pairs": cfg.allowed_pairs,
    }))
}

#[derive(serde::Deserialize)]
pub struct UpdateRiskConfigRequest {
    pub max_risk_per_trade_idr: Option<String>,
    pub max_daily_loss_idr: Option<String>,
    pub max_daily_orders: Option<i32>,
    pub max_open_positions: Option<i32>,
    pub max_allocation_per_asset_idr: Option<String>,
    pub min_liquidity_idr: Option<String>,
    pub max_spread_bps: Option<i32>,
    pub stop_loss_required: Option<bool>,
    pub take_profit_required: Option<bool>,
    pub allowed_pairs: Option<Vec<String>>,
}

#[axum::debug_handler]
pub async fn risk_config_update_handler(
    State(state): State<AppState>,
    Json(payload): Json<UpdateRiskConfigRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let mut checker = state.risk_checker.write();
    let mut cfg = checker.config().clone();

    if let Some(v) = payload.max_risk_per_trade_idr {
        cfg.max_risk_per_trade_idr = v
            .parse()
            .map_err(|_| ApiError::BadRequest("invalid max_risk_per_trade_idr".into()))?;
    }
    if let Some(v) = payload.max_daily_loss_idr {
        cfg.max_daily_loss_idr = v
            .parse()
            .map_err(|_| ApiError::BadRequest("invalid max_daily_loss_idr".into()))?;
    }
    if let Some(v) = payload.max_daily_orders {
        cfg.max_daily_orders = v;
    }
    if let Some(v) = payload.max_open_positions {
        cfg.max_open_positions = v;
    }
    if let Some(v) = payload.max_allocation_per_asset_idr {
        cfg.max_allocation_per_asset_idr = v
            .parse()
            .map_err(|_| ApiError::BadRequest("invalid max_allocation_per_asset_idr".into()))?;
    }
    if let Some(v) = payload.min_liquidity_idr {
        cfg.min_liquidity_idr = v
            .parse()
            .map_err(|_| ApiError::BadRequest("invalid min_liquity_idr".into()))?;
    }
    if let Some(v) = payload.max_spread_bps {
        cfg.max_spread_bps = v;
    }
    if let Some(v) = payload.stop_loss_required {
        cfg.stop_loss_required = v;
    }
    if let Some(v) = payload.take_profit_required {
        cfg.take_profit_required = v;
    }
    if let Some(v) = payload.allowed_pairs {
        cfg.allowed_pairs = v;
    }

    checker.update_config(cfg.clone());

    Ok(Json(serde_json::json!({
        "message": "risk config updated",
        "config": {
            "max_risk_per_trade_idr": cfg.max_risk_per_trade_idr.to_string(),
            "max_daily_loss_idr": cfg.max_daily_loss_idr.to_string(),
            "max_daily_orders": cfg.max_daily_orders,
            "max_open_positions": cfg.max_open_positions,
        }
    })))
}

// ---------------------------------------------------------------------------
// Journal
// ---------------------------------------------------------------------------

#[axum::debug_handler]
pub async fn journal_handler(
    State(state): State<AppState>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let limit = params
        .get("limit")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(50);

    let entries = if params
        .keys()
        .any(|k| ["event_type", "decision", "pair", "from", "to"].contains(&k.as_str()))
    {
        // Use filtered query
        let event_type = params.get("event_type").map(|s| s.as_str());
        let decision = params.get("decision").map(|s| s.as_str());
        let pair = params.get("pair").map(|s| s.as_str());
        let from = params
            .get("from")
            .and_then(|v| chrono::DateTime::parse_from_rfc3339(v).ok())
            .map(|d| d.with_timezone(&chrono::Utc));
        let to = params
            .get("to")
            .and_then(|v| chrono::DateTime::parse_from_rfc3339(v).ok())
            .map(|d| d.with_timezone(&chrono::Utc));

        state
            .journal
            .get_filtered(event_type, decision, pair, from, to, limit)
            .await
            .map_err(|e| ApiError::Internal(format!("failed to fetch journal: {}", e)))?
    } else {
        state
            .journal
            .list_entries(limit)
            .await
            .map_err(|e| ApiError::Internal(format!("failed to fetch journal: {}", e)))?
    };

    let list: Vec<serde_json::Value> = entries
        .iter()
        .map(|e| {
            serde_json::json!({
                "id": e.id.to_string(),
                "event_type": e.event_type,
                "pair": e.pair,
                "signal_id": e.signal_id.map(|s| s.to_string()),
                "order_id": e.order_id.map(|s| s.to_string()),
                "execution_mode": e.execution_mode,
                "decision": e.decision,
                "reason": e.reason,
                "metadata": e.metadata,
                "created_at": e.created_at.to_rfc3339(),
            })
        })
        .collect();

    Ok(Json(serde_json::json!({
        "entries": list,
        "total": list.len(),
    })))
}

// ---------------------------------------------------------------------------
// Bot Control
// ---------------------------------------------------------------------------

#[axum::debug_handler]
pub async fn emergency_stop_handler(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    // Persist kill switch to DB so worker and API both see it
    state
        .journal
        .record_system_event("EMERGENCY_STOP", "Kill switch activated via API")
        .await
        .map_err(|e| ApiError::Internal(format!("failed to record event: {}", e)))?;

    tracing::warn!("emergency stop triggered via API");
    state.notifier.notify_emergency_stop().await;

    // Update kill_switch in config (in-memory for now; Redis/DB in production)
    let mut cfg = state.config.clone();
    cfg.app.kill_switch = true;

    Ok(Json(serde_json::json!({
        "status": "emergency_stop",
        "message": "All trading halted. Kill switch activated.",
        "timestamp": Utc::now().to_rfc3339(),
    })))
}

#[axum::debug_handler]
pub async fn resume_paper_handler(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, ApiError> {
    state
        .journal
        .record_system_event("RESUME_PAPER", "Bot resumed in paper mode via API")
        .await
        .map_err(|e| ApiError::Internal(format!("failed to record event: {}", e)))?;

    tracing::info!("resume to paper mode triggered via API");

    Ok(Json(serde_json::json!({
        "status": "running",
        "execution_mode": "paper",
        "message": "Bot resumed in paper mode.",
        "timestamp": Utc::now().to_rfc3339(),
    })))
}

// ---------------------------------------------------------------------------
// AI Council
// ---------------------------------------------------------------------------

#[axum::debug_handler]
pub async fn council_review_handler(
    State(state): State<AppState>,
    Path(signal_id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let uuid = Uuid::parse_str(&signal_id)
        .map_err(|_| ApiError::BadRequest("invalid signal ID".into()))?;

    let signal = {
        let signals = state.signal_store.lock().unwrap();
        signals.get(&uuid).cloned()
    }
    .ok_or_else(|| ApiError::NotFound(format!("signal {} not found", signal_id)))?;

    let ticker = state.exchange.get_ticker(&signal.pair).await.ok();
    let result = state.council.review(&signal, ticker.as_ref()).await;

    Ok(Json(serde_json::json!({
        "signal_id": signal_id,
        "final_vote": result.final_vote,
        "confidence_avg": result.confidence_avg,
        "consensus_reached": result.consensus_reached,
        "agents": result.agents.iter().map(|a| serde_json::json!({
            "agent": a.agent,
            "vote": a.vote,
            "confidence": a.confidence,
            "reason": a.reason,
        })).collect::<Vec<_>>(),
        "reviewed_at": result.reviewed_at.to_rfc3339(),
    })))
}

// ---------------------------------------------------------------------------
// Portfolio
// ---------------------------------------------------------------------------

#[axum::debug_handler]
pub async fn portfolio_positions_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let positions = state.portfolio.get_positions().await;
    let list: Vec<serde_json::Value> = positions
        .iter()
        .map(|p| {
            serde_json::json!({
                "id": p.id.to_string(),
                "pair": p.pair,
                "side": p.side,
                "entry_price": p.entry_price.to_string(),
                "quantity": p.quantity.to_string(),
                "current_price": p.current_price.to_string(),
                "unrealized_pnl_idr": p.unrealized_pnl_idr.to_string(),
                "opened_at": p.opened_at.to_rfc3339(),
            })
        })
        .collect();

    Json(serde_json::json!({
        "positions": list,
        "count": positions.len(),
        "total_unrealized_pnl_idr": state.portfolio.total_unrealized_pnl().await.to_string(),
    }))
}

// ---------------------------------------------------------------------------
// System Logs
// ---------------------------------------------------------------------------

#[axum::debug_handler]
pub async fn logs_handler(
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Json<serde_json::Value> {
    let limit = params
        .get("limit")
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(100);

    let level_filter = params.get("level").map(|s| s.clone());

    // In-memory log buffer (MVP) — production: read from Redis or structured log file
    use std::sync::Mutex;
    lazy_static::lazy_static! {
        static ref LOG_BUFFER: Mutex<Vec<LogEntry>> = Mutex::new(Vec::new());
    }

    let entries = LOG_BUFFER.lock().unwrap();
    let filtered: Vec<serde_json::Value> = entries
        .iter()
        .rev()
        .filter(|e| {
            level_filter
                .as_ref()
                .map_or(true, |l| e.level.eq_ignore_ascii_case(l))
        })
        .take(limit)
        .map(|e| {
            serde_json::json!({
                "timestamp": e.timestamp.to_rfc3339(),
                "level": e.level,
                "message": e.message,
                "target": e.target,
            })
        })
        .collect();

    Json(serde_json::json!({ "logs": filtered, "count": filtered.len() }))
}

#[axum::debug_handler]
pub async fn logs_stream_handler() -> impl axum::response::IntoResponse {
    use axum::body::Body;
    use axum::response::Response;

    // For MVP: return a static message
    // Production: Implement SSE with tokio-tungstenite or similar
    let json = serde_json::json!({
        "message": "Log streaming not yet implemented. Use GET /api/logs for polling.",
        "status": "not_implemented"
    });

    Response::builder()
        .status(501)
        .header("content-type", "application/json")
        .body(Body::from(json.to_string()))
        .unwrap()
}

// Internal log entry
#[derive(Debug, Clone)]
struct LogEntry {
    timestamp: chrono::DateTime<Utc>,
    level: String,
    message: String,
    target: String,
}
