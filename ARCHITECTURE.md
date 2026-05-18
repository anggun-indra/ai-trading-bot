# Architecture

## Overview

This system is a modular AI-assisted crypto trading bot for Indodax.

The system must support:

- market data collection
- candle building
- strategy signal generation
- AI council review
- deterministic risk validation
- paper trading
- semi-auto approval
- live execution later
- full journal/audit trail
- dashboard monitoring

## High-Level Flow

```mermaid
flowchart TD
    A[Indodax / Mock Exchange] --> B[Market Data Collector]
    B --> C[Candle Builder]
    C --> D[Feature Engine]
    D --> E[Strategy Engine]
    E --> F[AI Council]
    F --> G[Risk Engine]
    G --> H{Execution Mode}
    H -->|Paper| I[Paper Execution]
    H -->|Semi-Auto| J[Approval Queue]
    H -->|Live| K[Exchange Execution]
    I --> L[Journal]
    J --> L
    K --> L
    L --> M[Dashboard API]
    M --> N[React + Ant Design Dashboard]
```

## Backend Apps

### `apps/api`

Responsible for:

- REST API
- dashboard BFF
- bot status
- risk config
- journal query
- paper order API
- emergency stop

### `apps/worker`

Responsible for:

- scheduled market data collection
- signal generation
- AI council processing
- paper order simulation
- order monitoring
- risk checks

## Domain Crates

### `crates/core`

Shared domain models:

- Pair
- Money
- Price
- Quantity
- OrderSide
- OrderType
- OrderStatus
- ExecutionMode
- Signal
- TradeDecision
- RiskDecision

### `crates/exchange-indodax`

Exchange abstraction and Indodax implementation.

Must contain:

- `ExchangeClient` trait
- `MockExchangeClient`
- `IndodaxClient`
- signing/auth helpers
- DTO mapping
- error handling

### `crates/market-data`

Responsible for:

- ticker normalization
- order book snapshots
- trade events
- candle generation
- market data persistence

### `crates/strategy-engine`

Responsible for:

- indicator calculation
- signal generation
- strategy registry
- deterministic strategy rules

### `crates/ai-council`

Responsible for:

- AI agent definitions
- prompt templates
- strict JSON output parsing
- vote aggregation
- mock AI council for tests

### `crates/risk-engine`

Responsible for deterministic checks:

- allowed pair
- max spread
- minimum volume
- max position size
- max risk per trade
- max daily loss
- stop loss required
- take profit required
- kill switch
- live trading flags

### `crates/execution-engine`

Responsible for:

- paper execution
- live execution later
- order state machine
- order reconciliation
- cancel handling
- idempotency

### `crates/portfolio`

Responsible for:

- balances
- open positions
- realized PnL
- unrealized PnL
- exposure

### `crates/journal`

Responsible for:

- decision logs
- order logs
- AI vote logs
- risk rejection logs
- audit trail

### `crates/notifier`

Responsible for:

- Telegram notification
- approval messages later
- system alerts

## Database

Use PostgreSQL.

Important tables:

- `market_ticks`
- `candles`
- `signals`
- `ai_votes`
- `risk_decisions`
- `orders`
- `positions`
- `portfolio_snapshots`
- `journal_events`
- `risk_config`
- `bot_state`

## Redis

Use Redis for:

- bot status cache
- worker locks
- latest market data cache
- queues if needed
- emergency stop state cache

PostgreSQL remains source of truth.

## Execution Modes

### Paper

Default. No real exchange order.

### Semi-Auto

Requires user approval before real order.

### Live

Only allowed if all explicit flags and risk checks pass.

## Safety Gate

Before placing any real order:

```text
signal.status == approved
ai_council.status != rejected
risk_decision.status == approved
bot_state.kill_switch == false
config.paper_only == false
config.live_trading_enabled == true
config.exchange_trading_enabled == true
pair in allowed_pairs
stop_loss exists
take_profit exists
```

