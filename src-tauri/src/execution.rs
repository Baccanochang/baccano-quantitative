use crate::models::{AccountSummary, BrokerConfig, Order, OrderSide, OrderStatus, Position, Trade};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[async_trait]
pub trait Broker: Send + Sync {
    async fn place_order(&self, order: Order) -> Result<Order, String>;
    async fn cancel_order(&self, order_id: &str) -> Result<(), String>;
    async fn query_order(&self, order_id: &str) -> Result<Order, String>;
    async fn get_account(&self) -> Result<AccountSummary, String>;
}

pub mod simulator {
    use super::*;
    use chrono::Utc;
    use uuid::Uuid;

    pub struct SimulatorBroker {
        cash: RwLock<f64>,
        positions: RwLock<HashMap<String, f64>>,
        orders: RwLock<HashMap<String, Order>>,
        trades: RwLock<Vec<Trade>>,
        prices: RwLock<HashMap<String, f64>>,
    }

    impl SimulatorBroker {
        pub fn new(initial_cash: f64) -> Self {
            SimulatorBroker {
                cash: RwLock::new(initial_cash),
                positions: RwLock::new(HashMap::new()),
                orders: RwLock::new(HashMap::new()),
                trades: RwLock::new(Vec::new()),
                prices: RwLock::new(HashMap::new()),
            }
        }

        pub fn set_price(&self, symbol: &str, price: f64) {
            let mut prices = self.prices.write().unwrap();
            prices.insert(symbol.to_string(), price);
        }

        pub fn get_positions(&self) -> HashMap<String, f64> {
            self.positions.read().unwrap().clone()
        }

        pub fn get_trades(&self) -> Vec<Trade> {
            self.trades.read().unwrap().clone()
        }

        fn execute_order(&self, order: &Order) -> Option<Trade> {
            let prices = self.prices.read().unwrap();
            let price = prices.get(&order.symbol)?;

            let execution_price = match order.side {
                OrderSide::Buy => price * 1.001,
                OrderSide::Sell => price * 0.999,
            };

            let mut positions = self.positions.write().unwrap();
            let mut cash = self.cash.write().unwrap();

            let cost = order.qty * execution_price;
            let commission = cost * 0.0003;

            match order.side {
                OrderSide::Buy => {
                    if *cash >= cost + commission {
                        *cash -= cost + commission;
                        *positions.entry(order.symbol.clone()).or_insert(0.0) += order.qty;

                        Some(Trade {
                            trade_id: Uuid::new_v4().to_string(),
                            order_id: order.order_id.clone(),
                            symbol: order.symbol.clone(),
                            qty: order.qty,
                            price: execution_price,
                            time: Utc::now().timestamp(),
                            fee: commission,
                        })
                    } else {
                        None
                    }
                }
                OrderSide::Sell => {
                    let position = positions.get(&order.symbol).cloned().unwrap_or(0.0);
                    if position >= order.qty {
                        *positions.get_mut(&order.symbol).unwrap() -= order.qty;
                        *cash += cost - commission;

                        Some(Trade {
                            trade_id: Uuid::new_v4().to_string(),
                            order_id: order.order_id.clone(),
                            symbol: order.symbol.clone(),
                            qty: order.qty,
                            price: execution_price,
                            time: Utc::now().timestamp(),
                            fee: commission,
                        })
                    } else {
                        None
                    }
                }
            }
        }
    }

    #[async_trait]
    impl Broker for SimulatorBroker {
        async fn place_order(&self, order: Order) -> Result<Order, String> {
            let mut orders = self.orders.write().unwrap();
            orders.insert(order.order_id.clone(), order.clone());

            if let Some(trade) = self.execute_order(&order) {
                let mut trades = self.trades.write().unwrap();
                trades.push(trade);

                let mut updated_order = order;
                updated_order.status = OrderStatus::Filled;
                updated_order.filled_qty = updated_order.qty;
                let order_id = updated_order.order_id.clone();
                orders.insert(order_id, updated_order.clone());
                return Ok(updated_order);
            }

            Ok(order)
        }

        async fn cancel_order(&self, order_id: &str) -> Result<(), String> {
            let mut orders = self.orders.write().unwrap();
            if let Some(order) = orders.get_mut(order_id) {
                if order.status == OrderStatus::Pending || order.status == OrderStatus::Submitted {
                    order.status = OrderStatus::Cancelled;
                    return Ok(());
                }
            }
            Err("Order not found or cannot be cancelled".to_string())
        }

        async fn query_order(&self, order_id: &str) -> Result<Order, String> {
            let orders = self.orders.read().unwrap();
            orders
                .get(order_id)
                .cloned()
                .ok_or_else(|| "Order not found".to_string())
        }

        async fn get_account(&self) -> Result<AccountSummary, String> {
            let positions = self.positions.read().unwrap();
            let cash = *self.cash.read().unwrap();
            let prices = self.prices.read().unwrap();

            let mut position_list = Vec::new();
            let mut total_value = cash;
            let mut total_pnl = 0.0;

            for (symbol, qty) in positions.iter() {
                if *qty != 0.0 {
                    let current_price = prices.get(symbol).copied().unwrap_or(0.0);
                    let market_value = qty * current_price;
                    total_value += market_value;

                    position_list.push(Position {
                        symbol: symbol.clone(),
                        qty: *qty,
                        avg_price: 0.0,
                        current_price,
                        market_value,
                        pnl: 0.0,
                    });
                }
            }

            Ok(AccountSummary {
                cash,
                positions: position_list,
                total_value,
                nav: total_value,
                total_pnl,
                daily_pnl: 0.0,
            })
        }
    }
}

pub struct ExecutionManager {
    broker: Arc<dyn Broker>,
}

impl ExecutionManager {
    pub fn new(broker: Arc<dyn Broker>) -> Self {
        ExecutionManager { broker }
    }

    pub async fn submit_order(&self, order: Order) -> Result<Order, String> {
        self.broker.place_order(order).await
    }

    pub async fn cancel_order(&self, order_id: &str) -> Result<(), String> {
        self.broker.cancel_order(order_id).await
    }

    pub async fn get_order_status(&self, order_id: &str) -> Result<Order, String> {
        self.broker.query_order(order_id).await
    }

    pub async fn get_account(&self) -> Result<AccountSummary, String> {
        self.broker.get_account().await
    }
}
