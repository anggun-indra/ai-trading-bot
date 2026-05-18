# Tasks

## Status Summary (as of 2026-05-18)

**MVP COMPLETE + CI.** All core systems implemented, 33 tests pass, CI on every PR.

- Repo: https://github.com/anggun-indra/ai-trading-bot
- Branch: `main` — commits `0bd7d13`, `6a3d8b2`, latest push
- Build: `cargo check` 0 errors
- Tests: 33 passed (18 suites)
- Dashboard: builds clean — 1.3MB → largest page 25KB (gzip 9KB)
- CI: `.github/workflows/ci.yml` — fmt + clippy + test + dashboard build + docker validate

---

## Phase 0 — Project Bootstrap ✅

- [x] Create Rust workspace
- [x] Create React + Vite dashboard
- [x] Add Docker Compose
- [x] Add PostgreSQL service
- [x] Add Redis service
- [x] Add `.env.example`
- [x] Add README run instructions
- [x] Add basic CI-friendly commands

## Phase 1 — Backend Skeleton ✅

- [x] Create Axum API app (`apps/api/`)
- [x] Create worker app (`apps/worker/`)
- [x] Add structured logging (tracing + EnvFilter)
- [x] Add config loader (`crates/domain/src/config.rs`, `AppConfig::default()`)
- [x] Add database connection (sqlx PgPool)
- [x] Add Redis connection (redis ConnectionManager)
- [x] Add `/health`
- [x] Add `/api/bot/status`

## Phase 2 — Domain Models ✅

- [x] Create core domain types (`crates/domain/src/types.rs`)
- [x] Add Decimal wrappers (rust_decimal throughout)
- [x] Add order enums (`crates/domain/src/enums.rs`: OrderSide, OrderType, OrderStatus, ExecutionMode, TradeDirection, SignalStatus, RiskOutcome, CouncilVote)
- [x] Add signal model (TradingSignal, FeatureVector)
- [x] Add risk decision model (RiskDecision, RiskViolation)
- [x] Add journal event model (JournalEntry)

## Phase 3 — Database ✅

- [x] Create migrations (`migrations/001_initial_schema.sql`)
- [x] Add `journal_entries` table (immutable audit log)
- [x] Add `trading_signals` table
- [x] Add `orders` table (paper + live)
- [x] Add `positions` table (open positions tracking)
- [x] Add `bot_state` table
- [x] Add `risk_config` table
- [x] Add seed/default risk config

## Phase 4 — Exchange Layer ✅

- [x] Define `ExchangeClient` trait (`crates/exchange-indodax/src/trait_.rs`)
- [x] Implement `MockExchangeClient` (`crates/exchange-indodax/src/mock.rs`)
- [x] Add fake ticker
- [x] Add fake balance
- [x] Add fake place order
- [x] Add fake order status
- [x] Implement `IndodaxClient` with HMAC-SHA512 signed requests (`crates/exchange-indodax/src/indodax.rs`)
- [x] Keep real trading disabled (PAPER_ONLY=true default)

## Phase 5 — Strategy Engine ✅

- [x] Add EMA strategy (`crates/strategy-engine/src/strategies.rs`)
- [x] Add RSI strategy (`RsiStrategy`)
- [x] Add MACD strategy (`MacdStrategy`)
- [x] Add Bollinger Bands strategy (`BollingerStrategy`)
- [x] Add signal generator API (`crates/strategy-engine/src/signal_generator.rs`)
- [x] Store signal in-memory (AppState.signal_store)
- [x] Add signals page in dashboard (`apps/dashboard/src/pages/Signals.tsx`)

## Phase 6 — Risk Engine ✅

- [x] Add risk config loader (`crates/risk-engine/src/checker.rs`)
- [x] Add allowed pair check
- [x] Add max order size check
- [x] Add stop loss required check
- [x] Add take profit required check
- [x] Add max spread check
- [x] Add kill switch check
- [x] Add position sizing (`crates/risk-engine/src/position_sizing.rs`)
- [x] Add tests (13 tests, all passing)

## Phase 7 — Paper Execution ✅

- [x] Create paper order endpoint (`POST /api/paper/orders`)
- [x] Simulate order fill (`crates/execution-engine/src/paper_executor.rs`)
- [x] Store order in-memory (AppState.paper_order_store)
- [x] Store journal event
- [x] Show paper orders in dashboard (`apps/dashboard/src/pages/PaperOrders.tsx`)

## Phase 8 — AI Council Skeleton ✅

- [x] Add AI agent trait (`crates/ai-council/src/agents.rs`)
- [x] Add mock agents (RiskReviewer, MomentumAgent, TrendAgent, SentimentAgent)
- [x] Add strict JSON schema for agent output
- [x] Add vote aggregation (`crates/ai-council/src/council.rs`)
- [x] Store votes in journal
- [x] Show votes in dashboard (`apps/dashboard/src/pages/AICouncil.tsx`)

## Phase 9 — Dashboard ✅

- [x] Add main layout (`apps/dashboard/src/App.tsx`)
- [x] Add sidebar with navigation
- [x] Add top status bar (mode, kill switch indicator)
- [x] Add overview cards (`apps/dashboard/src/pages/Overview.tsx`)
- [x] Add market watch (`apps/dashboard/src/pages/MarketWatch.tsx`)
- [x] Add signals page (`apps/dashboard/src/pages/Signals.tsx`)
- [x] Add paper orders page (`apps/dashboard/src/pages/PaperOrders.tsx`)
- [x] Add AI council page (`apps/dashboard/src/pages/AICouncil.tsx`)
- [x] Add risk config page (`apps/dashboard/src/pages/RiskConfig.tsx`)
- [x] Add journal page (`apps/dashboard/src/pages/Journal.tsx`)
- [x] Add system logs page (`apps/dashboard/src/pages/SystemLogs.tsx`)
- [x] Add emergency stop modal
- [ ] Dashboard code splitting — bundle 1.3MB → largest page 25KB (React.lazy + manualChunks). ✅ DONE

## Phase 10 — Hardening ⚠️ PARTIAL

- [x] Add integration tests — 16 new tests (validation, routing, 404) at `apps/api/tests/api_test.rs`
- [x] Add error handling (ApiError enum with BadRequest/Forbidden/NotFound/Internal variants)
- [x] Add request validation (`CreateOrderRequest` with validator crate, `#[validate]` attributes, `validate_request()` helper) — `apps/api/src/handlers.rs:228`
- [x] Add idempotency key for order creation (X-Idempotency-Key header → Redis `idempotency:{key}`, 24h TTL) — `apps/api/src/handlers.rs:264`
- [x] Add audit logs — journal table with full event coverage in worker
- [ ] **Add API docs** (utoipa registered but no OpenAPI endpoint wired) — low priority
- [x] Add Docker build validation — `.github/workflows/ci.yml` (api + worker image build)
- [x] Add GitHub Actions CI — `.github/workflows/ci.yml` (fmt + clippy + test + dashboard build)

## Later Phase — Real Indodax Integration

**Do only after MVP paper trading is stable.**

- [ ] Wire IndodaxClient (replace MockExchangeClient in AppState)
- [ ] Implement public market data (ticker, orderbook, trades)
- [ ] Implement authenticated balance
- [ ] Implement order placement
- [ ] Implement order cancel
- [ ] Implement order reconciliation
- [ ] Add live mode gated by multiple flags (PAPER_ONLY=false + LIVE_TRADING_ENABLED=true + RISK_ENGINE_STATUS=healthy + KILL_SWITCH=false)
- [ ] Add Telegram approval flow
- [ ] Add IP whitelist documentation
- [ ] Add production secret handling (Docker secrets / env vars)

---

## Key Files Reference

| File | Purpose |
|------|---------|
| `crates/domain/src/config.rs` | AppConfig — all env vars |
| `crates/risk-engine/src/checker.rs` | RiskChecker — veto logic |
| `crates/risk-engine/src/position_sizing.rs` | Position sizing |
| `crates/strategy-engine/src/signal_generator.rs` | SignalGenerator |
| `crates/ai-council/src/council.rs` | MockCouncil — AI vote aggregation |
| `crates/execution-engine/src/paper_executor.rs` | PaperExecutor |
| `apps/api/src/handlers.rs` | All HTTP handlers + CreateOrderRequest |
| `apps/api/src/state.rs` | AppState — shared state |
| `apps/worker/src/main.rs` | Worker loop — market polling, signal gen, daily reset |
| `apps/dashboard/src/pages/` | All 8 dashboard pages |
| `migrations/001_initial_schema.sql` | Full DB schema |

## How to Run

```bash
# Start all services
docker compose up

# Or locally (requires PostgreSQL + Redis)
cargo run -p api &
cargo run -p worker &

# Dashboard (runs on port 5173)
cd apps/dashboard && npm run dev
```
