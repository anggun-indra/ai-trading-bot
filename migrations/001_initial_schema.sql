-- =============================================================================
-- INITIAL SCHEMA — Trading Bot MVP
-- Run this on first startup / via Docker entrypoint
-- =============================================================================

-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- =============================================================================
-- JOURNAL ENTRIES (immutable audit log)
-- =============================================================================
CREATE TABLE IF NOT EXISTS journal_entries (
    id            UUID        NOT NULL DEFAULT uuid_generate_v4(),
    event_type    VARCHAR(50) NOT NULL,
    pair          VARCHAR(20),
    signal_id     UUID,
    order_id      UUID,
    execution_mode VARCHAR(20) NOT NULL DEFAULT 'paper',
    decision      VARCHAR(50) NOT NULL,
    reason        TEXT        NOT NULL,
    metadata      JSONB,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    PRIMARY KEY (id)
);

CREATE INDEX IF NOT EXISTS idx_journal_event_type ON journal_entries (event_type);
CREATE INDEX IF NOT EXISTS idx_journal_signal_id  ON journal_entries (signal_id) WHERE signal_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_journal_order_id   ON journal_entries (order_id)  WHERE order_id  IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_journal_created_at ON journal_entries (created_at DESC);

-- =============================================================================
-- TRADING SIGNALS (signal store)
-- =============================================================================
CREATE TABLE IF NOT EXISTS trading_signals (
    id                   UUID         NOT NULL DEFAULT uuid_generate_v4(),
    pair                 VARCHAR(20)  NOT NULL,
    direction            VARCHAR(10)  NOT NULL,   -- 'long' or 'short'
    strength             DECIMAL(20,8) NOT NULL,   -- 0.0 – 1.0
    entry_price          DECIMAL(24,8) NOT NULL,
    stop_loss            DECIMAL(24,8) NOT NULL,
    take_profit          DECIMAL(24,8) NOT NULL,
    position_size        DECIMAL(24,8) NOT NULL,
    estimated_risk_idr   DECIMAL(24,2) NOT NULL,
    status               VARCHAR(20)   NOT NULL DEFAULT 'generated',
    features             JSONB,
    ai_reviewed          BOOLEAN       NOT NULL DEFAULT FALSE,
    ai_vote              VARCHAR(20),
    ai_confidence        DECIMAL(5,4),
    ai_reason            TEXT,
    created_at           TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    expires_at           TIMESTAMPTZ   NOT NULL,

    PRIMARY KEY (id)
);

CREATE INDEX IF NOT EXISTS idx_signals_pair      ON trading_signals (pair);
CREATE INDEX IF NOT EXISTS idx_signals_status    ON trading_signals (status);
CREATE INDEX IF NOT EXISTS idx_signals_created   ON trading_signals (created_at DESC);
CREATE INDEX IF NOT EXISTS idx_signals_expires   ON trading_signals (expires_at) WHERE status = 'generated';

-- =============================================================================
-- ORDERS (paper and live)
-- =============================================================================
CREATE TABLE IF NOT EXISTS orders (
    id                 UUID         NOT NULL DEFAULT uuid_generate_v4(),
    pair               VARCHAR(20)  NOT NULL,
    side               VARCHAR(10)  NOT NULL,   -- 'buy' or 'sell'
    order_type         VARCHAR(20)  NOT NULL,   -- 'market', 'limit', 'stop_limit'
    price              DECIMAL(24,8),
    quantity           DECIMAL(24,8) NOT NULL,
    filled_quantity   DECIMAL(24,8) NOT NULL DEFAULT 0,
    status             VARCHAR(20)  NOT NULL DEFAULT 'pending',
    signal_id          UUID,
    execution_mode     VARCHAR(20)   NOT NULL DEFAULT 'paper',
    exchange_order_id  VARCHAR(100),
    reject_reason      TEXT,
    created_at         TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    filled_at          TIMESTAMPTZ,

    PRIMARY KEY (id)
);

CREATE INDEX IF NOT EXISTS idx_orders_pair       ON orders (pair);
CREATE INDEX IF NOT EXISTS idx_orders_status     ON orders (status);
CREATE INDEX IF NOT EXISTS idx_orders_signal     ON orders (signal_id) WHERE signal_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_orders_created    ON orders (created_at DESC);

-- =============================================================================
-- POSITIONS (open positions tracking)
-- =============================================================================
CREATE TABLE IF NOT EXISTS positions (
    id                  UUID         NOT NULL DEFAULT uuid_generate_v4(),
    pair                VARCHAR(20)  NOT NULL,
    side                VARCHAR(10)  NOT NULL,
    entry_price         DECIMAL(24,8) NOT NULL,
    quantity            DECIMAL(24,8) NOT NULL,
    current_price       DECIMAL(24,8) NOT NULL,
    unrealized_pnl_idr   DECIMAL(24,2) NOT NULL DEFAULT 0,
    opened_at           TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    closed_at           TIMESTAMPTZ,
    signal_id           UUID,
    order_id            UUID,

    PRIMARY KEY (id)
);

CREATE INDEX IF NOT EXISTS idx_positions_pair    ON positions (pair);
CREATE INDEX IF NOT EXISTS idx_positions_open    ON positions (opened_at DESC) WHERE closed_at IS NULL;

-- =============================================================================
-- RISK CONFIG (mutable configuration)
-- =============================================================================
CREATE TABLE IF NOT EXISTS risk_config (
    id                       SERIAL  PRIMARY KEY,
    max_risk_per_trade_idr   DECIMAL(24,2) NOT NULL DEFAULT 50000,
    max_daily_loss_idr       DECIMAL(24,2) NOT NULL DEFAULT 200000,
    max_daily_orders         INTEGER        NOT NULL DEFAULT 20,
    max_open_positions       INTEGER        NOT NULL DEFAULT 5,
    max_allocation_per_asset DECIMAL(24,2) NOT NULL DEFAULT 500000,
    min_liquidity_idr        DECIMAL(24,2) NOT NULL DEFAULT 10000000,
    max_spread_bps           INTEGER        NOT NULL DEFAULT 50,
    stop_loss_required       BOOLEAN        NOT NULL DEFAULT TRUE,
    take_profit_required     BOOLEAN        NOT NULL DEFAULT TRUE,
    allowed_pairs            TEXT[],        -- array of pair symbols
    updated_at               TIMESTAMPTZ    NOT NULL DEFAULT NOW(),
    updated_by               VARCHAR(100)
);

INSERT INTO risk_config (max_risk_per_trade_idr, max_daily_loss_idr, max_daily_orders,
                         max_open_positions, max_allocation_per_asset, min_liquidity_idr,
                         max_spread_bps, stop_loss_required, take_profit_required, allowed_pairs)
VALUES
    (50000, 200000, 20, 5, 500000, 10000000, 50, TRUE, TRUE, ARRAY[]::TEXT[])
ON CONFLICT DO NOTHING;

-- =============================================================================
-- BOT STATE (ephemeral operational state)
-- =============================================================================
CREATE TABLE IF NOT EXISTS bot_state (
    key    VARCHAR(50) PRIMARY KEY,
    value  TEXT,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO bot_state (key, value) VALUES
    ('status', 'initializing'),
    ('execution_mode', 'paper'),
    ('kill_switch', 'false')
ON CONFLICT DO NOTHING;

-- =============================================================================
-- DAILY STATS (reset each day)
-- =============================================================================
CREATE TABLE IF NOT EXISTS daily_stats (
    date            DATE    PRIMARY KEY,
    orders_count    INTEGER NOT NULL DEFAULT 0,
    loss_today_idr  DECIMAL(24,2) NOT NULL DEFAULT 0,
    win_count       INTEGER NOT NULL DEFAULT 0,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- =============================================================================
-- PAIR INFO (cached market metadata)
-- =============================================================================
CREATE TABLE IF NOT EXISTS pair_info (
    symbol      VARCHAR(20) PRIMARY KEY,
    base        VARCHAR(20) NOT NULL,
    quote       VARCHAR(20) NOT NULL,
    min_order   DECIMAL(24,8),
    price_step  DECIMAL(24,8),
    last_price  DECIMAL(24,8),
    updated_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

COMMENT ON TABLE journal_entries IS 'Immutable audit log — every trade decision, rejection, and system event';
COMMENT ON TABLE trading_signals IS 'Strategy-generated signals with AI review results';
COMMENT ON TABLE orders IS 'All orders (paper and live) with execution lifecycle';
COMMENT ON TABLE positions IS 'Open and closed positions with PnL tracking';
COMMENT ON TABLE risk_config IS 'Current risk parameters (mutable at runtime)';
COMMENT ON TABLE bot_state IS 'Ephemeral bot operational state (kill switch, mode)';
COMMENT ON TABLE daily_stats IS 'Daily trading statistics reset at midnight';
COMMENT ON TABLE pair_info IS 'Cached trading pair metadata';