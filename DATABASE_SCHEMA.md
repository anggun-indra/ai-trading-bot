# Database Schema Draft

Use PostgreSQL.

Use `NUMERIC(36, 18)` for values requiring precision.

## Tables

### `bot_state`

```sql
CREATE TABLE bot_state (
  id UUID PRIMARY KEY,
  mode TEXT NOT NULL,
  paper_only BOOLEAN NOT NULL DEFAULT TRUE,
  live_trading_enabled BOOLEAN NOT NULL DEFAULT FALSE,
  exchange_trading_enabled BOOLEAN NOT NULL DEFAULT FALSE,
  kill_switch BOOLEAN NOT NULL DEFAULT FALSE,
  status TEXT NOT NULL DEFAULT 'paper',
  status_reason TEXT,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### `risk_config`

```sql
CREATE TABLE risk_config (
  id UUID PRIMARY KEY,
  allowed_pairs TEXT[] NOT NULL,
  max_risk_per_trade_pct NUMERIC(10, 4) NOT NULL,
  max_daily_loss_pct NUMERIC(10, 4) NOT NULL,
  max_open_positions INT NOT NULL,
  max_daily_orders INT NOT NULL,
  max_position_size_idr NUMERIC(36, 18) NOT NULL,
  min_order_size_idr NUMERIC(36, 18) NOT NULL,
  max_spread_pct NUMERIC(10, 4) NOT NULL,
  require_stop_loss BOOLEAN NOT NULL DEFAULT TRUE,
  require_take_profit BOOLEAN NOT NULL DEFAULT TRUE,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### `market_ticks`

```sql
CREATE TABLE market_ticks (
  id UUID PRIMARY KEY,
  exchange TEXT NOT NULL,
  pair TEXT NOT NULL,
  last_price NUMERIC(36, 18) NOT NULL,
  bid NUMERIC(36, 18),
  ask NUMERIC(36, 18),
  volume NUMERIC(36, 18),
  source_ts TIMESTAMPTZ,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### `candles`

```sql
CREATE TABLE candles (
  id UUID PRIMARY KEY,
  exchange TEXT NOT NULL,
  pair TEXT NOT NULL,
  timeframe TEXT NOT NULL,
  open NUMERIC(36, 18) NOT NULL,
  high NUMERIC(36, 18) NOT NULL,
  low NUMERIC(36, 18) NOT NULL,
  close NUMERIC(36, 18) NOT NULL,
  volume NUMERIC(36, 18) NOT NULL,
  candle_start TIMESTAMPTZ NOT NULL,
  candle_end TIMESTAMPTZ NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  UNIQUE(exchange, pair, timeframe, candle_start)
);
```

### `signals`

```sql
CREATE TABLE signals (
  id UUID PRIMARY KEY,
  exchange TEXT NOT NULL,
  pair TEXT NOT NULL,
  strategy_name TEXT NOT NULL,
  side TEXT NOT NULL,
  status TEXT NOT NULL,
  entry_price NUMERIC(36, 18),
  stop_loss NUMERIC(36, 18),
  take_profit NUMERIC(36, 18),
  confidence NUMERIC(10, 4),
  reason TEXT,
  raw_payload JSONB,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### `ai_votes`

```sql
CREATE TABLE ai_votes (
  id UUID PRIMARY KEY,
  signal_id UUID NOT NULL REFERENCES signals(id),
  agent_name TEXT NOT NULL,
  vote TEXT NOT NULL,
  confidence NUMERIC(10, 4),
  reason TEXT NOT NULL,
  raw_response JSONB,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### `risk_decisions`

```sql
CREATE TABLE risk_decisions (
  id UUID PRIMARY KEY,
  signal_id UUID REFERENCES signals(id),
  status TEXT NOT NULL,
  reason TEXT NOT NULL,
  checks JSONB NOT NULL,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### `orders`

```sql
CREATE TABLE orders (
  id UUID PRIMARY KEY,
  signal_id UUID REFERENCES signals(id),
  exchange TEXT NOT NULL,
  pair TEXT NOT NULL,
  mode TEXT NOT NULL,
  side TEXT NOT NULL,
  order_type TEXT NOT NULL,
  status TEXT NOT NULL,
  price NUMERIC(36, 18),
  quantity NUMERIC(36, 18) NOT NULL,
  notional_idr NUMERIC(36, 18),
  stop_loss NUMERIC(36, 18),
  take_profit NUMERIC(36, 18),
  exchange_order_id TEXT,
  idempotency_key TEXT UNIQUE,
  raw_request JSONB,
  raw_response JSONB,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

### `journal_events`

```sql
CREATE TABLE journal_events (
  id UUID PRIMARY KEY,
  event_type TEXT NOT NULL,
  severity TEXT NOT NULL,
  entity_type TEXT,
  entity_id UUID,
  message TEXT NOT NULL,
  payload JSONB,
  created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
```

## Indexes

```sql
CREATE INDEX idx_market_ticks_pair_created ON market_ticks(pair, created_at DESC);
CREATE INDEX idx_candles_pair_timeframe_start ON candles(pair, timeframe, candle_start DESC);
CREATE INDEX idx_signals_pair_created ON signals(pair, created_at DESC);
CREATE INDEX idx_orders_pair_created ON orders(pair, created_at DESC);
CREATE INDEX idx_journal_events_created ON journal_events(created_at DESC);
```

