# CLAUDE.md

You are Claude Code working on a production-quality AI-assisted crypto trading bot for Indodax.

## Project Goal

Build a safe, auditable, modular trading bot using:

- Rust backend
- React + TypeScript frontend
- Ant Design UI
- PostgreSQL database
- Redis for volatile state, queues, and lightweight caching
- Indodax exchange integration
- AI council for trade review
- Paper trading first, semi-auto execution second, full auto only behind explicit config

This project must prioritize **capital protection**, **auditability**, **deterministic risk management**, and **clean architecture** over aggressive profit-seeking.

## Core Principle

AI must never be the only decision maker.

The final execution flow must always be:

```text
Market Data
  -> Feature Engine
  -> Strategy Signal
  -> AI Council Review
  -> Deterministic Risk Engine
  -> Execution Mode Gate
  -> Paper / Semi-Auto / Live Execution
  -> Journal & Monitoring
```

The deterministic risk engine has veto power over AI.

## Tech Stack

### Backend

Use Rust.

Recommended crates:

- `axum` for HTTP API
- `tokio` for async runtime
- `tower` / `tower-http` for middleware
- `serde` / `serde_json` for JSON
- `reqwest` for HTTP clients
- `tokio-tungstenite` if WebSocket integration is needed
- `sqlx` for PostgreSQL
- `redis` or `deadpool-redis` for Redis
- `tracing`, `tracing-subscriber` for structured logging
- `thiserror` for domain errors
- `anyhow` only at application boundary
- `config` for configuration loading
- `rust_decimal` for prices, balances, and money
- `uuid` for IDs
- `chrono` or `time` for timestamps
- `utoipa` optional for OpenAPI docs

### Frontend

Use:

- React
- TypeScript
- Vite
- Ant Design
- TanStack Query
- React Router
- Zustand or Redux Toolkit
- Recharts or ECharts
- Day.js
- Axios or native fetch wrapper

### Database

Use PostgreSQL.

Do not use floating point for money, price, quantity, PnL, balances, fees, or risk values.

Use `NUMERIC` in PostgreSQL and `rust_decimal::Decimal` in Rust.

### Deployment

Start with Docker Compose for local development.

Required services:

- backend API
- worker
- frontend
- PostgreSQL
- Redis

## Repository Structure

Create a monorepo-like structure:

```text
indodax-ai-trading-bot/
  apps/
    api/
    worker/
    dashboard/
  crates/
    core/
    exchange-indodax/
    market-data/
    strategy-engine/
    ai-council/
    risk-engine/
    execution-engine/
    portfolio/
    journal/
    notifier/
  migrations/
  docs/
  scripts/
  docker-compose.yml
  .env.example
  README.md
  CLAUDE.md
```

If workspace complexity becomes too high during MVP, you may start with one Rust workspace containing `api`, `worker`, and domain crates.

## Coding Rules

### Rust Rules

- Use clear domain types.
- Avoid `f64` and `f32` for trading calculations.
- Prefer `Decimal`.
- Use typed enums for order side, order type, order status, execution mode, signal status.
- Avoid large unstructured JSON blobs except for raw exchange payload archive.
- Every order decision must have an audit trail.
- Every rejected trade must include a reason.
- All external API failures must be logged with enough context.
- Never log secrets or API keys.
- Add integration boundaries for Indodax so another exchange can be added later.

### Frontend Rules

- Use TypeScript strictly.
- Use Ant Design components consistently.
- Make dashboard mobile-friendly but optimized for desktop monitoring.
- Avoid hardcoding API URLs.
- Show clear risk state and bot mode.
- Never expose API secret values after creation.
- Make dangerous actions require confirmation modal.
- Show paper/live mode clearly.

### Testing Rules

- Add unit tests for risk engine.
- Add unit tests for position sizing.
- Add unit tests for order state transitions.
- Add integration tests with mocked exchange client.
- Do not require real Indodax keys for tests.
- Backtesting must be deterministic.

## Trading Safety Rules

The bot must support these controls from the beginning:

- `PAPER_ONLY` mode default true
- max risk per trade
- max daily loss
- max daily order count
- max open positions
- max allocation per asset
- allowed pairs whitelist
- minimum liquidity filter
- maximum spread filter
- stop loss required
- take profit required
- emergency stop
- live trading explicit enable flag
- withdrawal permission never required

Live execution must require all of these to be true:

```text
PAPER_ONLY=false
LIVE_TRADING_ENABLED=true
EXCHANGE_TRADING_ENABLED=true
RISK_ENGINE_STATUS=healthy
KILL_SWITCH=false
```

## AI Council Rules

AI council may review, explain, classify, and vote.

AI council must not directly call exchange execution.

Each AI agent must return strict JSON.

Example:

```json
{
  "agent": "risk_reviewer",
  "vote": "reject",
  "confidence": "0.72",
  "reason": "Spread is too wide and volatility is above allowed threshold.",
  "constraints": {
    "max_position_size_idr": "25000"
  }
}
```

The deterministic risk engine must re-validate after AI council result.

## Indodax Integration Rules

Create an abstraction:

```rust
trait ExchangeClient {
    async fn get_ticker(&self, pair: &str) -> Result<Ticker>;
    async fn get_order_book(&self, pair: &str) -> Result<OrderBook>;
    async fn get_trades(&self, pair: &str) -> Result<Vec<MarketTrade>>;
    async fn get_balance(&self) -> Result<BalanceSnapshot>;
    async fn place_order(&self, request: PlaceOrderRequest) -> Result<PlacedOrder>;
    async fn cancel_order(&self, order_id: &str) -> Result<CancelOrderResult>;
    async fn get_order_status(&self, order_id: &str) -> Result<OrderStatus>;
}
```

Implement mock exchange first, then Indodax adapter.

## Required First Milestone

Do not build everything at once.

First milestone must create:

1. Rust workspace
2. API app using Axum
3. Worker app skeleton
4. React + Ant Design dashboard
5. PostgreSQL migrations
6. Redis connection
7. Mock exchange client
8. Paper trading flow
9. Risk engine basics
10. Trading journal table
11. `/health` endpoint
12. `/api/bot/status`
13. `/api/signals`
14. `/api/paper/orders`
15. Dashboard overview page

## Do Not

- Do not create auto trading as the default.
- Do not store API keys in frontend.
- Do not use floats for money.
- Do not skip journal/audit tables.
- Do not implement martingale.
- Do not implement averaging down unless explicitly designed and risk-limited.
- Do not call live Indodax endpoints in tests.
- Do not hardcode secrets.
- Do not hide failed or rejected trade decisions.

## Communication Style

When making code changes:

1. Summarize what you changed.
2. List files changed.
3. Mention tests run.
4. Mention remaining risks or TODOs.

## Definition of Success

A successful MVP is not a bot that claims profit.

A successful MVP is a system that can:

- collect market data,
- generate deterministic signals,
- review them with AI,
- reject unsafe trades,
- simulate paper trades,
- record every decision,
- show current bot state in dashboard,
- and prevent accidental live trading.

