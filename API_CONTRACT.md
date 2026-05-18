# API Contract Draft

Base path:

```text
/api
```

## Health

### `GET /health`

Response:

```json
{
  "status": "ok",
  "version": "0.1.0",
  "database": "ok",
  "redis": "ok"
}
```

## Bot Status

### `GET /api/bot/status`

```json
{
  "mode": "paper",
  "paper_only": true,
  "live_trading_enabled": false,
  "exchange_trading_enabled": false,
  "kill_switch": false,
  "status": "healthy",
  "status_reason": "Paper trading mode"
}
```

### `POST /api/bot/emergency-stop`

```json
{
  "reason": "manual emergency stop"
}
```

Response:

```json
{
  "status": "stopped",
  "kill_switch": true
}
```

### `POST /api/bot/resume-paper`

Response:

```json
{
  "status": "paper",
  "kill_switch": false,
  "paper_only": true
}
```

## Market

### `GET /api/market/pairs`

```json
{
  "pairs": ["btc_idr", "eth_idr", "usdt_idr"]
}
```

### `GET /api/market/ticker/:pair`

```json
{
  "exchange": "mock",
  "pair": "btc_idr",
  "last_price": "1000000000",
  "bid": "999000000",
  "ask": "1001000000",
  "volume": "12.5",
  "timestamp": "2026-05-17T00:00:00Z"
}
```

## Signals

### `GET /api/signals`

```json
{
  "items": [
    {
      "id": "uuid",
      "pair": "btc_idr",
      "strategy_name": "ema_cross",
      "side": "buy",
      "status": "candidate",
      "entry_price": "1000000000",
      "stop_loss": "988000000",
      "take_profit": "1018000000",
      "confidence": "0.67",
      "reason": "EMA trend confirmed",
      "created_at": "2026-05-17T00:00:00Z"
    }
  ]
}
```

### `POST /api/signals/generate`

Request:

```json
{
  "pair": "btc_idr",
  "strategy_name": "ema_cross"
}
```

Response:

```json
{
  "signal_id": "uuid",
  "status": "created"
}
```

## Paper Orders

### `GET /api/paper/orders`

```json
{
  "items": []
}
```

### `POST /api/paper/orders`

Request:

```json
{
  "signal_id": "uuid",
  "idempotency_key": "client-generated-key"
}
```

Response:

```json
{
  "order_id": "uuid",
  "status": "filled",
  "mode": "paper"
}
```

## Risk

### `GET /api/risk/config`

Response:

```json
{
  "allowed_pairs": ["btc_idr", "eth_idr", "usdt_idr"],
  "max_risk_per_trade_pct": "0.5",
  "max_daily_loss_pct": "2.0",
  "max_open_positions": 2,
  "max_daily_orders": 10,
  "max_position_size_idr": "50000",
  "min_order_size_idr": "10000",
  "max_spread_pct": "0.3",
  "require_stop_loss": true,
  "require_take_profit": true
}
```

### `PUT /api/risk/config`

Request is same as response.

## Journal

### `GET /api/journal`

```json
{
  "items": [
    {
      "id": "uuid",
      "event_type": "risk_rejected",
      "severity": "warning",
      "message": "Max spread exceeded",
      "created_at": "2026-05-17T00:00:00Z"
    }
  ]
}
```

