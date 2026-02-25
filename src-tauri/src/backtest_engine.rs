use crate::models::{
    AccountSnapshot, BacktestConfig, BacktestMetrics, BacktestResult, Order, OrderSide,
    OrderStatus, Trade,
};
use crate::data_provider::DataProvider;
use chrono::Utc;
use std::collections::HashMap;
use uuid::Uuid;

pub struct BacktestEngine {
    data_provider: Box<dyn DataProvider>,
    initial_capital: f64,
    commission_rate: f64,
    slippage: f64,
}

impl BacktestEngine {
    pub fn new(data_provider: Box<dyn DataProvider>, initial_capital: f64) -> Self {
        BacktestEngine {
            data_provider,
            initial_capital,
            commission_rate: 0.001,
            slippage: 0.0005,
        }
    }

    pub fn set_commission_rate(&mut self, rate: f64) {
        self.commission_rate = rate;
    }

    pub fn set_slippage(&mut self, slippage: f64) {
        self.slippage = slippage;
    }

    pub async fn run(&self, config: &BacktestConfig) -> Result<BacktestResult, String> {
        let mut portfolio = Portfolio::new(self.initial_capital);
        let mut trades = Vec::new();
        let mut equity_curve = Vec::new();

        for symbol in &config.symbols {
            let query = crate::models::HistoricalQuery {
                symbol: symbol.clone(),
                from: config.start_date,
                to: config.end_date,
                timeframe: Some("1d".to_string()),
            };

            let bars = self
                .data_provider
                .fetch_historical(&query)
                .await
                .map_err(|e| e.to_string())?;

            for (i, bar) in bars.iter().enumerate() {
                let signals = self.generate_signals(&bars[..=i], &portfolio);
                for signal in signals {
                    let (executed_trade, updated_portfolio) = self
                        .execute_signal(signal, &bar, portfolio)
                        .map_err(|e| e.to_string())?;
                    portfolio = updated_portfolio;
                    trades.extend(executed_trade);
                }

                let nav = portfolio.get_nav(bar.close);
                equity_curve.push(AccountSnapshot {
                    ts: bar.ts,
                    cash: portfolio.cash,
                    total_value: portfolio.cash + nav,
                    nav,
                });
            }
        }

        let metrics = self.calculate_metrics(&equity_curve, &trades);

        Ok(BacktestResult {
            report_id: Uuid::new_v4().to_string(),
            equity_curve,
            trades,
            metrics,
        })
    }

    fn generate_signals(
        &self,
        bars: &[crate::models::OHLCV],
        portfolio: &Portfolio,
    ) -> Vec<TradingSignal> {
        if bars.len() < 20 {
            return vec![];
        }

        let mut signals = Vec::new();
        let latest = bars.last().unwrap();
        let ma_short = self.calculate_ma(&bars[..bars.len() - 1], 5);
        let ma_long = self.calculate_ma(&bars[..bars.len() - 1], 20);

        if ma_short.len() > 0 && ma_long.len() > 0 {
            let short_ma = *ma_short.last().unwrap();
            let long_ma = *ma_long.last().unwrap();

            let position = portfolio.positions.get(&latest.symbol).cloned().unwrap_or(0.0);

            if short_ma > long_ma && position == 0.0 {
                signals.push(TradingSignal {
                    symbol: latest.symbol.clone(),
                    action: OrderSide::Buy,
                    size: 0.1,
                });
            } else if short_ma < long_ma && position > 0.0 {
                signals.push(TradingSignal {
                    symbol: latest.symbol.clone(),
                    action: OrderSide::Sell,
                    size: 1.0,
                });
            }
        }

        signals
    }

    fn calculate_ma(&self, bars: &[crate::models::OHLCV], period: usize) -> Vec<f64> {
        if bars.len() < period {
            return vec![];
        }
        
        let mut result = Vec::new();
        for i in (period - 1)..bars.len() {
            let sum: f64 = bars[(i + 1 - period)..=i]
                .iter()
                .map(|x| x.close)
                .sum();
            result.push(sum / period as f64);
        }
        result
    }

    fn execute_signal(
        &self,
        signal: TradingSignal,
        bar: &crate::models::OHLCV,
        mut portfolio: Portfolio,
    ) -> Result<(Vec<Trade>, Portfolio), String> {
        let mut trades = Vec::new();
        let current_position = portfolio.positions.get(&signal.symbol).cloned().unwrap_or(0.0);

        match signal.action {
            OrderSide::Buy => {
                let max_buy = portfolio.cash / (bar.close * (1.0 + self.slippage + self.commission_rate));
                let qty = (max_buy * signal.size).min(max_buy);

                if qty > 0.0 {
                    let price = bar.close * (1.0 + self.slippage);
                    let cost = qty * price;
                    let commission = cost * self.commission_rate;

                    if portfolio.cash >= cost + commission {
                        portfolio.cash -= cost + commission;
                        *portfolio.positions.entry(signal.symbol.clone()).or_insert(0.0) += qty;

                        trades.push(Trade {
                            trade_id: Uuid::new_v4().to_string(),
                            order_id: Uuid::new_v4().to_string(),
                            symbol: signal.symbol.clone(),
                            qty,
                            price,
                            time: bar.ts,
                            fee: commission,
                        });
                    }
                }
            }
            OrderSide::Sell => {
                let qty = current_position * signal.size;

                if qty > 0.0 {
                    let price = bar.close * (1.0 - self.slippage);
                    let revenue = qty * price;
                    let commission = revenue * self.commission_rate;

                    portfolio.cash += revenue - commission;
                    *portfolio.positions.get_mut(&signal.symbol).unwrap() -= qty;

                    trades.push(Trade {
                        trade_id: Uuid::new_v4().to_string(),
                        order_id: Uuid::new_v4().to_string(),
                        symbol: signal.symbol.clone(),
                        qty,
                        price,
                        time: bar.ts,
                        fee: commission,
                    });
                }
            }
        }

        Ok((trades, portfolio))
    }

    fn calculate_metrics(&self, equity_curve: &[AccountSnapshot], trades: &[Trade]) -> BacktestMetrics {
        if equity_curve.is_empty() {
            return BacktestMetrics {
                total_return: 0.0,
                annualized_return: 0.0,
                sharpe_ratio: 0.0,
                max_drawdown: 0.0,
                win_rate: 0.0,
                total_trades: 0,
                profit_factor: 0.0,
            };
        }

        let initial_value = equity_curve.first().unwrap().total_value;
        let final_value = equity_curve.last().unwrap().total_value;
        let total_return = if initial_value > 0.0 {
            (final_value - initial_value) / initial_value
        } else {
            0.0
        };

        let days = if equity_curve.len() > 1 {
            (equity_curve.last().unwrap().ts - equity_curve.first().unwrap().ts) / 86400
        } else {
            1
        };
        let years = days as f64 / 365.0;
        let annualized_return = if years > 0.0 {
            (final_value / initial_value).powf(1.0 / years) - 1.0
        } else {
            0.0
        };

        let returns: Vec<f64> = equity_curve
            .windows(2)
            .map(|w| (w[1].total_value - w[0].total_value) / w[0].total_value)
            .collect();

        let mean_return = if !returns.is_empty() {
            returns.iter().sum::<f64>() / returns.len() as f64
        } else {
            0.0
        };

        let std_return = if returns.len() > 1 {
            let variance = returns.iter().map(|r| (r - mean_return).powi(2)).sum::<f64>() / returns.len() as f64;
            variance.sqrt()
        } else {
            0.0
        };

        let sharpe_ratio = if std_return > 0.0 {
            (mean_return / std_return) * (252.0_f64).sqrt()
        } else {
            0.0
        };

        let mut max_value = equity_curve.first().unwrap().total_value;
        let mut max_drawdown = 0.0;
        for eq in equity_curve {
            if eq.total_value > max_value {
                max_value = eq.total_value;
            }
            let drawdown = (max_value - eq.total_value) / max_value;
            if drawdown > max_drawdown {
                max_drawdown = drawdown;
            }
        }

        let mut wins = 0;
        let mut total_trade_count = 0;

        for trade in trades {
            total_trade_count += 1;
            if trade.fee < trade.price * trade.qty * 0.5 {
                wins += 1;
            }
        }

        let win_rate = if total_trade_count > 0 {
            wins as f64 / total_trade_count as f64
        } else {
            0.0
        };

        let profit_factor = if equity_curve.len() > 1 {
            let start = equity_curve.first().unwrap().total_value;
            let end = equity_curve.last().unwrap().total_value;
            if start > 0.0 { end / start } else { 0.0 }
        } else {
            0.0
        };

        BacktestMetrics {
            total_return,
            annualized_return,
            sharpe_ratio,
            max_drawdown,
            win_rate,
            total_trades: trades.len() as i32,
            profit_factor,
        }
    }
}

#[derive(Clone)]
struct TradingSignal {
    symbol: String,
    action: OrderSide,
    size: f64,
}

#[derive(Clone)]
struct Portfolio {
    cash: f64,
    positions: HashMap<String, f64>,
}

impl Portfolio {
    fn new(initial_capital: f64) -> Self {
        Portfolio {
            cash: initial_capital,
            positions: HashMap::new(),
        }
    }

    fn get_nav(&self, current_price: f64) -> f64 {
        self.positions
            .iter()
            .map(|(symbol, qty)| {
                if symbol == "AAPL" || symbol == "MSFT" || symbol == "GOOGL" || symbol == "TSLA" {
                    qty * current_price
                } else {
                    qty * current_price
                }
            })
            .sum()
    }
}
