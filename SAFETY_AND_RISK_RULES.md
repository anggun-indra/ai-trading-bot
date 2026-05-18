# Safety and Risk Rules

## Non-Negotiable Rules

1. Default mode is paper trading.
2. Live trading must be explicitly enabled by multiple config flags.
3. AI cannot directly execute trades.
4. Risk engine can veto any trade.
5. Every decision must be logged.
6. Every order must be idempotent.
7. API secrets must never be exposed to frontend logs, browser, or git.
8. Withdraw permission is not required and must not be requested.
9. Use Decimal/NUMERIC, never float, for money.
10. Stop loss and take profit are required for every live trade.

## Required Risk Config

Example fields:

```json
{
  "paper_only": true,
  "live_trading_enabled": false,
  "exchange_trading_enabled": false,
  "kill_switch": false,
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

## Risk Decision Output

The risk engine must return:

```json
{
  "status": "approved",
  "reason": "All checks passed",
  "checks": [
    {
      "name": "allowed_pair",
      "status": "passed",
      "message": "Pair is allowed"
    }
  ]
}
```

or:

```json
{
  "status": "rejected",
  "reason": "Max spread exceeded",
  "checks": [
    {
      "name": "max_spread",
      "status": "failed",
      "message": "Spread 0.75% exceeds maximum 0.3%"
    }
  ]
}
```

## Kill Switch

Emergency stop must:

- immediately block new orders
- persist state to PostgreSQL
- cache state in Redis
- show red status in dashboard
- write journal event

## Live Trading Gate

Before real order execution, all must be true:

```text
paper_only == false
live_trading_enabled == true
exchange_trading_enabled == true
kill_switch == false
risk_engine_healthy == true
order.has_stop_loss == true
order.has_take_profit == true
```

## AI Council Safety

AI council can recommend but not execute.

Even if all AI agents approve, risk engine may reject.

If AI output cannot be parsed as strict JSON, treat as reject.

If AI confidence is missing or invalid, treat as reject.

## Daily Loss Limit

When daily loss limit is hit:

- reject all new trades
- set bot state to `risk_locked`
- notify user
- require manual reset

## Pair Whitelist

Only allowed pairs can be traded.

Default:

```text
btc_idr
eth_idr
usdt_idr
```

## Dangerous Strategies Not Allowed in MVP

Do not implement:

- martingale
- unlimited grid trading
- averaging down
- leverage
- futures
- short selling
- borrowing
- withdrawal automation

