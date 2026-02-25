mod database;
mod models;
mod data_provider;
mod factor_engine;
mod backtest_engine;
mod execution;
mod risk_manager;
mod strategy;

use crate::data_provider::DataProvider;
use crate::data_provider::mock::MockDataProvider;
use crate::backtest_engine::BacktestEngine;
use crate::execution::simulator::SimulatorBroker;
use crate::execution::ExecutionManager;
use crate::risk_manager::RiskManager;
use crate::strategy::Strategy;
use crate::strategy::sandbox::StrategySandbox;

use chrono::Utc;
use models::*;
use std::sync::{Arc, Mutex};
use tauri::State;

pub struct AppState {
    data_provider: Box<dyn DataProvider>,
    broker: Arc<SimulatorBroker>,
    execution_manager: ExecutionManager,
    risk_manager: RiskManager,
    strategy_sandbox: StrategySandbox,
    strategies: Mutex<Vec<Strategy>>,
}

impl AppState {
    pub fn new() -> Self {
        let data_provider = Box::new(MockDataProvider::new());
        let broker = Arc::new(SimulatorBroker::new(1000000.0));
        let execution_manager = ExecutionManager::new(broker.clone());
        let risk_manager = RiskManager::new();
        let strategy_sandbox = StrategySandbox::new();

        AppState {
            data_provider,
            broker,
            execution_manager,
            risk_manager,
            strategy_sandbox,
            strategies: Mutex::new(Vec::new()),
        }
    }
}

#[tauri::command]
async fn fetch_historical(
    state: State<'_, AppState>,
    query: HistoricalQuery,
) -> Result<Vec<OHLCV>, String> {
    state
        .data_provider
        .fetch_historical(&query)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_symbols(state: State<'_, AppState>) -> Result<Vec<Symbol>, String> {
    state
        .data_provider
        .fetch_symbols()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_latest_price(
    state: State<'_, AppState>,
    symbol: String,
) -> Result<Option<f64>, String> {
    state
        .data_provider
        .get_latest_price(&symbol)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_backtest(
    state: State<'_, AppState>,
    config: BacktestConfig,
) -> Result<BacktestResult, String> {
    let engine = BacktestEngine::new(
        Box::new(MockDataProvider::new()),
        config.initial_capital,
    );
    engine.run(&config).await
}

#[tauri::command]
async fn save_strategy(
    state: State<'_, AppState>,
    name: String,
    code: String,
    config: Option<String>,
) -> Result<Strategy, String> {
    let strategy = Strategy::new(name, code, None);
    let mut strategies = state.strategies.lock().map_err(|e| e.to_string())?;
    strategies.push(strategy.clone());
    Ok(strategy)
}

#[tauri::command]
async fn list_strategies(state: State<'_, AppState>) -> Result<Vec<Strategy>, String> {
    let strategies = state.strategies.lock().map_err(|e| e.to_string())?;
    Ok(strategies.clone())
}

#[tauri::command]
async fn get_strategy(
    state: State<'_, AppState>,
    strategy_id: String,
) -> Result<Option<Strategy>, String> {
    let strategies = state.strategies.lock().map_err(|e| e.to_string())?;
    Ok(strategies.iter().find(|s| s.strategy_id == strategy_id).cloned())
}

#[tauri::command]
async fn delete_strategy(
    state: State<'_, AppState>,
    strategy_id: String,
) -> Result<(), String> {
    let mut strategies = state.strategies.lock().map_err(|e| e.to_string())?;
    strategies.retain(|s| s.strategy_id != strategy_id);
    Ok(())
}

#[tauri::command]
async fn place_order(
    state: State<'_, AppState>,
    strategy_id: String,
    symbol: String,
    side: String,
    qty: f64,
    price: Option<f64>,
) -> Result<Order, String> {
    let order_side = match side.as_str() {
        "buy" => OrderSide::Buy,
        "sell" => OrderSide::Sell,
        _ => return Err("Invalid side".to_string()),
    };

    let order = Order {
        order_id: uuid::Uuid::new_v4().to_string(),
        strategy_id,
        symbol,
        side: order_side,
        qty,
        price,
        status: OrderStatus::Pending,
        created_at: Utc::now().timestamp(),
        filled_qty: 0.0,
    };

    state.execution_manager.submit_order(order).await
}

#[tauri::command]
async fn cancel_order(
    state: State<'_, AppState>,
    order_id: String,
) -> Result<(), String> {
    state.execution_manager.cancel_order(&order_id).await
}

#[tauri::command]
async fn get_order(
    state: State<'_, AppState>,
    order_id: String,
) -> Result<Order, String> {
    state.execution_manager.get_order_status(&order_id).await
}

#[tauri::command]
async fn get_account(state: State<'_, AppState>) -> Result<AccountSummary, String> {
    state.execution_manager.get_account().await
}

#[tauri::command]
async fn set_broker_price(
    state: State<'_, AppState>,
    symbol: String,
    price: f64,
) -> Result<(), String> {
    state.broker.set_price(&symbol, price);
    Ok(())
}

#[tauri::command]
async fn get_positions(state: State<'_, AppState>) -> Result<Vec<Position>, String> {
    let account = state.execution_manager.get_account().await?;
    Ok(account.positions)
}

#[tauri::command]
fn calculate_factors(
    state: State<'_, AppState>,
    symbol: String,
    period: usize,
) -> Result<Vec<f64>, String> {
    use crate::factor_engine::FactorEngine;

    let engine = FactorEngine::new();
    let query = HistoricalQuery {
        symbol: symbol.clone(),
        from: Utc::now().timestamp() - 365 * 86400,
        to: Utc::now().timestamp(),
        timeframe: Some("1d".to_string()),
    };

    let ohlcv_data = tokio::runtime::Handle::current()
        .block_on(state.data_provider.fetch_historical(&query))
        .map_err(|e| e.to_string())?;

    let ohlcv_models: Vec<models::OHLCV> = ohlcv_data;
    let momentum = engine.calculate_momentum(&ohlcv_models, period);

    Ok(momentum)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_state = AppState::new();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            fetch_historical,
            list_symbols,
            get_latest_price,
            run_backtest,
            save_strategy,
            list_strategies,
            get_strategy,
            delete_strategy,
            place_order,
            cancel_order,
            get_order,
            get_account,
            set_broker_price,
            get_positions,
            calculate_factors,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
