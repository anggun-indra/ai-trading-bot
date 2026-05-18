# Tasks

## Phase 0 — Project Bootstrap

- [ ] Create Rust workspace
- [ ] Create React + Vite dashboard
- [ ] Add Docker Compose
- [ ] Add PostgreSQL service
- [ ] Add Redis service
- [ ] Add `.env.example`
- [ ] Add README run instructions
- [ ] Add basic CI-friendly commands

## Phase 1 — Backend Skeleton

- [ ] Create Axum API app
- [ ] Create worker app
- [ ] Add structured logging
- [ ] Add config loader
- [ ] Add database connection
- [ ] Add Redis connection
- [ ] Add `/health`
- [ ] Add `/api/bot/status`

## Phase 2 — Domain Models

- [ ] Create core domain types
- [ ] Add Decimal wrappers
- [ ] Add order enums
- [ ] Add signal model
- [ ] Add risk decision model
- [ ] Add journal event model

## Phase 3 — Database

- [ ] Create migrations
- [ ] Add `bot_state`
- [ ] Add `risk_config`
- [ ] Add `signals`
- [ ] Add `ai_votes`
- [ ] Add `risk_decisions`
- [ ] Add `orders`
- [ ] Add `journal_events`
- [ ] Add seed/default risk config

## Phase 4 — Exchange Layer

- [ ] Define `ExchangeClient` trait
- [ ] Implement `MockExchangeClient`
- [ ] Add fake ticker
- [ ] Add fake balance
- [ ] Add fake place order
- [ ] Add fake order status
- [ ] Add Indodax client skeleton
- [ ] Keep real trading disabled

## Phase 5 — Strategy Engine

- [ ] Add simple EMA strategy
- [ ] Add simple RSI helper if feasible
- [ ] Add signal generator API
- [ ] Store signal to database
- [ ] Add signal table in dashboard

## Phase 6 — Risk Engine

- [ ] Add risk config loader
- [ ] Add allowed pair check
- [ ] Add max order size check
- [ ] Add stop loss required check
- [ ] Add take profit required check
- [ ] Add max spread check
- [ ] Add kill switch check
- [ ] Add tests

## Phase 7 — Paper Execution

- [ ] Create paper order endpoint
- [ ] Simulate order fill
- [ ] Store order
- [ ] Store journal event
- [ ] Show paper orders in dashboard

## Phase 8 — AI Council Skeleton

- [ ] Add AI agent trait
- [ ] Add mock agents
- [ ] Add strict JSON schema
- [ ] Add vote aggregation
- [ ] Store votes
- [ ] Show votes in dashboard

## Phase 9 — Dashboard

- [ ] Add main layout
- [ ] Add sidebar
- [ ] Add top status bar
- [ ] Add overview cards
- [ ] Add market watch
- [ ] Add signals page
- [ ] Add paper orders page
- [ ] Add AI council page
- [ ] Add risk config page
- [ ] Add journal page
- [ ] Add emergency stop modal

## Phase 10 — Hardening

- [ ] Add integration tests
- [ ] Add error handling
- [ ] Add request validation
- [ ] Add idempotency key for order creation
- [ ] Add audit logs
- [ ] Add API docs
- [ ] Add Docker build validation

## Later Phase — Real Indodax Integration

Do only after MVP paper trading is stable.

- [ ] Implement public market data
- [ ] Implement authenticated balance
- [ ] Implement order placement
- [ ] Implement order cancel
- [ ] Implement order reconciliation
- [ ] Add live mode gated by multiple flags
- [ ] Add Telegram approval
- [ ] Add IP whitelist documentation
- [ ] Add production secret handling

