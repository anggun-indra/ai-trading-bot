# Definition of Done

## MVP Done

The MVP is done when:

- Project runs locally with Docker Compose.
- API starts successfully.
- Worker starts successfully.
- Dashboard starts successfully.
- PostgreSQL migrations run successfully.
- Redis connection works.
- `/health` returns OK.
- Bot status is visible in dashboard.
- Default mode is paper trading.
- Mock market data is visible.
- A signal can be generated.
- Risk engine can approve/reject signal.
- Paper order can be created.
- Paper order is stored.
- Journal event is created for every signal/order/risk decision.
- Emergency stop blocks new paper orders.
- Tests exist for risk engine.
- No live trading can happen accidentally.

## Code Quality Done

- No secrets committed.
- No floating point used for money.
- Domain types are clear.
- Errors are handled.
- Logs are structured.
- APIs return useful errors.
- Frontend has loading and error states.
- README explains how to run.

## Safety Done

- Default config is safe.
- Live trading requires explicit enablement.
- Risk engine has veto power.
- Stop loss and take profit are required.
- Daily loss limit exists.
- Allowed pairs whitelist exists.
- Kill switch exists.
- All decisions are auditable.

## Not Required for MVP

- Real Indodax order execution
- Real AI provider
- Telegram approval
- Advanced backtesting
- Portfolio tax reporting
- Multi-exchange support
- Mobile app

