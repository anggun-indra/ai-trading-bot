# Prompt for Claude Code — Start Project

Please read `CLAUDE.md` first and follow it strictly.

I want you to create the first milestone of an AI-assisted Indodax crypto trading bot using:

- Rust backend
- React + TypeScript frontend
- Ant Design
- PostgreSQL
- Redis
- Docker Compose
- Paper trading first
- AI council architecture prepared, but not required to call real LLM yet
- Mock exchange first, real Indodax adapter behind feature/config later

## Important Safety Requirements

Do not enable live trading by default.

The default mode must be:

```text
PAPER_ONLY=true
LIVE_TRADING_ENABLED=false
EXCHANGE_TRADING_ENABLED=false
```

Do not implement unrestricted auto-trading.

Every trade decision must be journaled.

The risk engine must be deterministic and must have veto power.

Do not use floating point types for money, price, balance, quantity, PnL, or risk calculation.

Use Decimal in Rust and NUMERIC in PostgreSQL.

## First Milestone Scope

Create:

1. Rust workspace structure
2. `apps/api` Axum app
3. `apps/worker` worker skeleton
4. `apps/dashboard` React + Vite + TypeScript + Ant Design app
5. shared crates:
   - `core`
   - `exchange-indodax`
   - `market-data`
   - `strategy-engine`
   - `risk-engine`
   - `ai-council`
   - `execution-engine`
   - `journal`
   - `notifier`
6. PostgreSQL migrations
7. Docker Compose for local dev
8. `.env.example`
9. Health check endpoints
10. Mock exchange client
11. Paper order API
12. Basic risk config
13. Basic trading journal
14. Dashboard pages:
    - Overview
    - Market Watch
    - Signals
    - Paper Orders
    - AI Council
    - Risk Config
    - Journal
    - System Logs

## API Endpoints for MVP

Create at least:

```text
GET  /health
GET  /api/bot/status
GET  /api/market/pairs
GET  /api/market/ticker/:pair
GET  /api/signals
POST /api/signals/generate
GET  /api/paper/orders
POST /api/paper/orders
GET  /api/journal
GET  /api/risk/config
PUT  /api/risk/config
POST /api/bot/emergency-stop
POST /api/bot/resume-paper
```

## Frontend Requirements

Use Ant Design layout with:

- sidebar navigation
- top status bar
- clear paper/live mode badge
- emergency stop button
- risk summary card
- latest signal table
- paper order table
- journal table
- system status cards

Make it clean, enterprise-style, responsive, and practical.

## Deliverables

After implementation, provide:

1. Summary of created structure
2. How to run locally
3. Commands for backend, worker, frontend
4. Database migration instructions
5. What is mocked
6. What remains TODO
7. Tests added and how to run them

Start by creating the repository structure and first milestone implementation.
