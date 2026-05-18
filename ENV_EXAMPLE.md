# Environment Example

Create `.env.example` with:

```env
APP_ENV=development
APP_NAME=indodax-ai-trading-bot
APP_VERSION=0.1.0

API_HOST=0.0.0.0
API_PORT=8080

DATABASE_URL=postgres://postgres:postgres@localhost:5432/trading_bot
REDIS_URL=redis://localhost:6379

PAPER_ONLY=true
LIVE_TRADING_ENABLED=false
EXCHANGE_TRADING_ENABLED=false
KILL_SWITCH=false

EXCHANGE_PROVIDER=mock
INDODAX_API_KEY=
INDODAX_API_SECRET=

DEFAULT_ALLOWED_PAIRS=btc_idr,eth_idr,usdt_idr
MAX_RISK_PER_TRADE_PCT=0.5
MAX_DAILY_LOSS_PCT=2.0
MAX_OPEN_POSITIONS=2
MAX_DAILY_ORDERS=10
MAX_POSITION_SIZE_IDR=50000
MIN_ORDER_SIZE_IDR=10000
MAX_SPREAD_PCT=0.3
REQUIRE_STOP_LOSS=true
REQUIRE_TAKE_PROFIT=true

AI_PROVIDER=mock
OPENAI_API_KEY=
OPENAI_BASE_URL=
DEEPSEEK_API_KEY=
QWEN_API_KEY=

TELEGRAM_BOT_TOKEN=
TELEGRAM_CHAT_ID=

RUST_LOG=info
```

## Notes

- Real exchange credentials must not be committed.
- `.env` must be gitignored.
- Live trading must require explicit flags.
- Use mock exchange by default.

