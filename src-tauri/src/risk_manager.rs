use crate::models::{AccountSummary, Order, OrderSide, Position};
use std::collections::HashMap;

pub struct RiskManager {
    max_position_size: f64,
    max_total_position: f64,
    max_single_order: f64,
    max_daily_loss: f64,
    enable_position_limit: bool,
    enable_daily_loss_limit: bool,
}

impl RiskManager {
    pub fn new() -> Self {
        RiskManager {
            max_position_size: 0.2,
            max_total_position: 0.8,
            max_single_order: 0.1,
            max_daily_loss: 0.05,
            enable_position_limit: true,
            enable_daily_loss_limit: true,
        }
    }

    pub fn with_config(
        max_position_size: f64,
        max_total_position: f64,
        max_single_order: f64,
        max_daily_loss: f64,
    ) -> Self {
        RiskManager {
            max_position_size,
            max_total_position,
            max_single_order,
            max_daily_loss,
            enable_position_limit: true,
            enable_daily_loss_limit: true,
        }
    }

    pub fn check_order(&self, order: &Order, account: &AccountSummary) -> RiskCheckResult {
        let mut violations = Vec::new();

        if let Some(qty) = self.check_position_limit(order, account) {
            violations.push(RiskViolation {
                rule: "position_limit".to_string(),
                message: format!(
                    "Order size {} would exceed max position size {}",
                    qty, self.max_position_size
                ),
            });
        }

        if let Some(qty) = self.check_order_size_limit(order, account) {
            violations.push(RiskViolation {
                rule: "order_size_limit".to_string(),
                message: format!(
                    "Order size {} exceeds max single order size {}",
                    qty, self.max_single_order
                ),
            });
        }

        if let Some(msg) = self.check_sufficient_balance(order, account) {
            violations.push(RiskViolation {
                rule: "insufficient_balance".to_string(),
                message: msg,
            });
        }

        RiskCheckResult {
            allowed: violations.is_empty(),
            violations,
        }
    }

    fn check_position_limit(&self, order: &Order, account: &AccountSummary) -> Option<f64> {
        if !self.enable_position_limit {
            return None;
        }

        if order.side == OrderSide::Sell {
            return None;
        }

        let current_position = account
            .positions
            .iter()
            .find(|p| p.symbol == order.symbol)
            .map(|p| p.qty)
            .unwrap_or(0.0);

        let max_allowed = account.total_value * self.max_position_size;
        let projected_position = current_position + order.qty;

        if projected_position > max_allowed {
            Some(max_allowed - current_position)
        } else {
            None
        }
    }

    fn check_order_size_limit(&self, order: &Order, account: &AccountSummary) -> Option<f64> {
        let order_value = order.qty * order.price.unwrap_or(0.0);
        let max_order_value = account.total_value * self.max_single_order;

        if order_value > max_order_value {
            Some(max_order_value / order.price.unwrap_or(1.0))
        } else {
            None
        }
    }

    fn check_sufficient_balance(&self, order: &Order, account: &AccountSummary) -> Option<String> {
        if order.side == OrderSide::Sell {
            return None;
        }

        if let Some(price) = order.price {
            let required = order.qty * price;
            if required > account.cash {
                Some(format!(
                    "Insufficient cash: required {}, available {}",
                    required, account.cash
                ))
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn check_daily_loss(&self, account: &AccountSummary) -> Option<RiskViolation> {
        if !self.enable_daily_loss_limit {
            return None;
        }

        if account.daily_pnl < -(account.total_value * self.max_daily_loss) {
            Some(RiskViolation {
                rule: "daily_loss_limit".to_string(),
                message: format!(
                    "Daily loss {} exceeds max daily loss {}",
                    account.daily_pnl,
                    account.total_value * self.max_daily_loss
                ),
            })
        } else {
            None
        }
    }

    pub fn check_total_exposure(&self, account: &AccountSummary) -> Option<RiskViolation> {
        if !self.enable_position_limit {
            return None;
        }

        let total_exposure: f64 = account.positions.iter().map(|p| p.market_value).sum();
        let max_exposure = account.total_value * self.max_total_position;

        if total_exposure > max_exposure {
            Some(RiskViolation {
                rule: "total_exposure_limit".to_string(),
                message: format!(
                    "Total exposure {} exceeds max {}",
                    total_exposure, max_exposure
                ),
            })
        } else {
            None
        }
    }
}

impl Default for RiskManager {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct RiskCheckResult {
    pub allowed: bool,
    pub violations: Vec<RiskViolation>,
}

#[derive(Debug, Clone)]
pub struct RiskViolation {
    pub rule: String,
    pub message: String,
}

pub struct Accounting {
    initial_capital: f64,
    trades: Vec<TradeRecord>,
    snapshots: Vec<AccountSnapshot>,
}

impl Accounting {
    pub fn new(initial_capital: f64) -> Self {
        Accounting {
            initial_capital,
            trades: Vec::new(),
            snapshots: Vec::new(),
        }
    }

    pub fn record_trade(&mut self, record: TradeRecord) {
        self.trades.push(record);
    }

    pub fn record_snapshot(&mut self, snapshot: AccountSnapshot) {
        self.snapshots.push(snapshot);
    }

    pub fn calculate_pnl(&self) -> f64 {
        self.trades.iter().map(|t| t.pnl).sum()
    }

    pub fn calculate_realized_pnl(&self) -> f64 {
        self.trades.iter().map(|t| t.realized_pnl).sum()
    }

    pub fn calculate_unrealized_pnl(&self, current_prices: &HashMap<String, f64>) -> f64 {
        self.trades
            .iter()
            .filter(|t| t.closed)
            .map(|t| t.realized_pnl)
            .sum()
    }

    pub fn get_trades(&self) -> &[TradeRecord] {
        &self.trades
    }

    pub fn get_snapshots(&self) -> &[AccountSnapshot] {
        &self.snapshots
    }
}

#[derive(Debug, Clone)]
pub struct TradeRecord {
    pub trade_id: String,
    pub symbol: String,
    pub entry_price: f64,
    pub exit_price: f64,
    pub qty: f64,
    pub pnl: f64,
    pub realized_pnl: f64,
    pub fee: f64,
    pub entry_time: i64,
    pub exit_time: i64,
    pub closed: bool,
}

#[derive(Debug, Clone)]
pub struct AccountSnapshot {
    pub ts: i64,
    pub equity: f64,
    pub cash: f64,
    pub position_value: f64,
    pub daily_pnl: f64,
    pub total_pnl: f64,
}
