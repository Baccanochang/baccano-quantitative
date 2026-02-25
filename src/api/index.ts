import { invoke } from "@tauri-apps/api/core";

export interface Symbol {
  symbol: string;
  exchange: string;
  name?: string;
}

export interface OHLCV {
  symbol: string;
  ts: number;
  open: number;
  high: number;
  low: number;
  close: number;
  volume: number;
  available_at?: number;
}

export interface HistoricalQuery {
  symbol: string;
  from: number;
  to: number;
  timeframe?: string;
}

export interface BacktestConfig {
  strategy_id: string;
  start_date: number;
  end_date: number;
  initial_capital: number;
  symbols: string[];
}

export interface BacktestMetrics {
  total_return: number;
  annualized_return: number;
  sharpe_ratio: number;
  max_drawdown: number;
  win_rate: number;
  total_trades: number;
  profit_factor: number;
}

export interface BacktestResult {
  report_id: string;
  equity_curve: { ts: number; cash: number; total_value: number; nav: number }[];
  trades: Trade[];
  metrics: BacktestMetrics;
}

export interface Trade {
  trade_id: string;
  order_id: string;
  symbol: string;
  qty: number;
  price: number;
  time: number;
  fee: number;
}

export interface Strategy {
  strategy_id: string;
  name: string;
  code: string;
  config?: string;
  created_at: number;
  updated_at: number;
}

export interface Order {
  order_id: string;
  strategy_id: string;
  symbol: string;
  side: "buy" | "sell";
  qty: number;
  price?: number;
  status: string;
  created_at: number;
  filled_qty: number;
}

export interface Position {
  symbol: string;
  qty: number;
  avg_price: number;
  current_price: number;
  market_value: number;
  pnl: number;
}

export interface AccountSummary {
  cash: number;
  positions: Position[];
  total_value: number;
  nav: number;
  total_pnl: number;
  daily_pnl: number;
}

export const api = {
  fetchHistorical: (query: HistoricalQuery): Promise<OHLCV[]> =>
    invoke("fetch_historical", { query }),

  listSymbols: (): Promise<Symbol[]> => invoke("list_symbols"),

  getLatestPrice: (symbol: string): Promise<number | null> =>
    invoke("get_latest_price", { symbol }),

  runBacktest: (config: BacktestConfig): Promise<BacktestResult> =>
    invoke("run_backtest", { config }),

  saveStrategy: (
    name: string,
    code: string,
    config?: string
  ): Promise<Strategy> =>
    invoke("save_strategy", { name, code, config }),

  listStrategies: (): Promise<Strategy[]> => invoke("list_strategies"),

  getStrategy: (strategyId: string): Promise<Strategy | null> =>
    invoke("get_strategy", { strategyId }),

  deleteStrategy: (strategyId: string): Promise<void> =>
    invoke("delete_strategy", { strategyId }),

  placeOrder: (
    strategyId: string,
    symbol: string,
    side: string,
    qty: number,
    price?: number
  ): Promise<Order> =>
    invoke("place_order", { strategyId, symbol, side, qty, price }),

  cancelOrder: (orderId: string): Promise<void> =>
    invoke("cancel_order", { orderId }),

  getOrder: (orderId: string): Promise<Order> =>
    invoke("get_order", { orderId }),

  getAccount: (): Promise<AccountSummary> => invoke("get_account"),

  setBrokerPrice: (symbol: string, price: number): Promise<void> =>
    invoke("set_broker_price", { symbol, price }),

  getPositions: (): Promise<Position[]> => invoke("get_positions"),

  calculateFactors: (symbol: string, period: number): Promise<number[]> =>
    invoke("calculate_factors", { symbol, period }),
};
