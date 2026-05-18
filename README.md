# Indodax AI Trading Bot

Production-quality AI-assisted crypto trading bot for Indodax with capital protection, auditability, and deterministic risk management as primary goals.

**Current Mode: PAPER ONLY** — No real trades execute by default.

## Quick Start

```bash
# 1. Copy environment config
cp .env.example .env

# 2. Start all services
docker-compose up -d

# 3. Verify all services healthy
curl http://localhost:8080/health

# 4. Open dashboard
open http://localhost:5173

# 5. View API docs
curl http://localhost:8080/api/bot/status | jq
```

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      Dashboard (React)                      │
│          Ant Design · React Query · React Router            │
└──────────────────────────┬────────────────────────────────┘
                           │ http
┌──────────────────────────▼────────────────────────────────┐
│                    API Server (Axum)                        │
│   Bot Status · Market Data · Signals · Paper Orders         │
│   Risk Config · Journal · Emergency Stop                    │
└──────┬──────────────┬──────────────┬──────────────────────┘
       │              │              │
 ┌─────▼────┐   ┌─────▼────┐   ┌─────▼────┐
 │PostgreSQL│   │  Redis   │   │  Worker  │
 │ Journal  │   │ Cache    │   │ Signals  │
 │ Positions│   │ Queues   │   │ Market   │
 └──────────┘   └──────────┘   └���─────────┘
```

## Components

| Service | Port | Description |
|---------|------|-------------|
| API | 8080 | HTTP API — all bot operations |
| Worker | 8081 | Background signal generation |
| Dashboard | 5173 | React frontend |
| PostgreSQL | 5432 | Persistent storage |
| Redis | 6379 | Cache, queues, state |

## API Endpoints

### Health & Status
```
GET  /health                      — Service health
GET  /api/bot/status              — Bot operational status
POST /api/bot/emergency-stop       — Halt all trading
POST /api/bot/resume-paper        — Resume in paper mode
```

### Market Data
```
GET  /api/market/pairs            — Available trading pairs
GET  /api/market/ticker/:pair     — Live ticker data
```

### Signals
```
GET  /api/signals                 — List generated signals
POST /api/signals/generate        — Trigger signal generation
GET  /api/council/review/:id      — AI council review result
```

### Paper Orders
```
GET  /api/paper/orders            — List paper orders
POST /api/paper/orders           — Place paper order
DELETE /api/paper/orders/:id     — Cancel paper order
```

### Risk & Journal
```
GET  /api/risk/config             — Current risk parameters
PUT  /api/risk/config             — Update risk parameters
GET  /api/journal                 — Audit trail entries
GET  /api/portfolio/positions     — Open positions
```

## Safety Features

**Paper Mode Default**: `PAPER_ONLY=true` by default — no real funds at risk.

**Deterministic Risk Engine**: All trade decisions pass through risk checks with veto power.

**Multi-Agent AI Council**: Signals reviewed by Market Regime, Risk Limit, and Technical Quality agents before execution.

**Live Trading Gates**: All of these must be true simultaneously:
```
PAPER_ONLY=false
LIVE_TRADING_ENABLED=true
EXCHANGE_TRADING_ENABLED=true
RISK_ENGINE_STATUS=healthy
KILL_SWITCH=false
```

## Development

### Prerequisites
- Rust 1.75+
- Node.js 20+
- Docker & Docker Compose

### Run Backend Only
```bash
# Start database services
docker-compose up -d postgres redis

# Run API
cargo run --package api

# Run Worker (separate terminal)
cargo run --package worker
```

### Run Frontend Only
```bash
cd apps/dashboard
npm install
npm run dev
```

### Run Tests
```bash
cargo test --workspace
```

### Database Migrations
```bash
# Migrations run automatically on API startup
# Or run manually:
psql $DATABASE_URL < migrations/001_initial_schema.sql
```

## Default Risk Parameters

| Parameter | Value |
|-----------|-------|
| Max risk per trade | 50,000 IDR |
| Max daily loss | 200,000 IDR |
| Max daily orders | 20 |
| Max open positions | 5 |
| Stop loss required | true |
| Take profit required | true |

## What's Mocked

- Exchange data: Mock exchange returns simulated prices
- AI council: Rule-based agents (no real LLM calls)
- Order execution: Paper simulation (no real orders)

## What's Real

- PostgreSQL: Full schema with journal, signals, orders, positions
- Redis: Connection and caching infrastructure
- Risk engine: Deterministic validation logic
- Strategy engine: Technical indicators (RSI, MACD, Bollinger)
- API: All endpoints fully implemented

## TODO (Production Readiness)

- [ ] Real Indodax adapter (HMAC-SHA512 signing)
- [ ] Anthropic API integration for AI council
- [ ] Telegram / email notifications
- [ ] Redis pub/sub for worker→API state sync
- [ ] WebSocket for real-time dashboard updates
- [ ] Full backtesting framework
- [ ] Historical chart in dashboard

## Environment Variables

See `.env.example` for all configuration options.

**Never commit `.env` with real API keys.**