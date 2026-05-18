import { useApi } from '../api/client';

export interface BotStatus {
  status: string;
  execution_mode: string;
  paper_only: boolean;
  live_trading_enabled: boolean;
  exchange_trading_enabled: boolean;
  kill_switch: boolean;
  risk_engine_healthy: boolean;
  open_positions: number;
  total_unrealized_pnl_idr: string;
  daily_order_count: number;
  daily_loss_idr: string;
  risk_level: string;
  risk_config: {
    max_risk_per_trade_idr: string;
    max_daily_loss_idr: string;
    max_daily_orders: number;
    max_open_positions: number;
  };
  timestamp: string;
}

export function useBotStatus() {
  return useApi<BotStatus>('/bot/status', 10000);
}