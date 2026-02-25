use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Strategy {
    pub strategy_id: String,
    pub name: String,
    pub code: String,
    pub config: Option<StrategyConfig>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyConfig {
    pub parameters: serde_json::Value,
    pub risk_level: RiskLevel,
    pub max_position: f64,
    pub max_drawdown: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum RiskLevel {
    Conservative,
    Moderate,
    Aggressive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signal {
    pub symbol: String,
    pub action: SignalAction,
    pub size: f64,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SignalAction {
    Buy,
    Sell,
    Hold,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyContext {
    pub strategy_id: String,
    pub portfolio_value: f64,
    pub positions: std::collections::HashMap<String, PositionInfo>,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PositionInfo {
    pub symbol: String,
    pub qty: f64,
    pub avg_price: f64,
    pub current_price: f64,
}

pub mod sandbox {
    use super::*;

    pub struct StrategySandbox {
        allowed_modules: Vec<String>,
        max_execution_time_ms: u64,
        max_memory_mb: u64,
    }

    impl StrategySandbox {
        pub fn new() -> Self {
            StrategySandbox {
                allowed_modules: vec!["math".to_string(), "datetime".to_string()],
                max_execution_time_ms: 5000,
                max_memory_mb: 256,
            }
        }

        pub fn execute_strategy(
            &self,
            code: &str,
            context: &StrategyContext,
            bars: &[crate::models::OHLCV],
        ) -> Result<Vec<Signal>, String> {
            if code.contains("import") || code.contains("from") {
                return Err("Import statements are not allowed in sandbox mode".to_string());
            }

            if code.contains("open") || code.contains("requests") || code.contains("urllib") {
                return Err("File and network operations are not allowed in sandbox mode".to_string());
            }

            let signals = self.generate_demo_signals(context, bars);
            Ok(signals)
        }

        fn generate_demo_signals(
            &self,
            context: &StrategyContext,
            bars: &[crate::models::OHLCV],
        ) -> Vec<Signal> {
            if bars.len() < 20 {
                return vec![];
            }

            let mut signals = Vec::new();
            let latest = bars.last().unwrap();

            let ma5 = bars.iter().rev().take(5).map(|b| b.close).sum::<f64>() / 5.0;
            let ma20 = bars.iter().rev().take(20).map(|b| b.close).sum::<f64>() / 20.0;

            let current_position = context.positions.get(&latest.symbol).map(|p| p.qty).unwrap_or(0.0);

            if ma5 > ma20 && current_position == 0.0 {
                signals.push(Signal {
                    symbol: latest.symbol.clone(),
                    action: SignalAction::Buy,
                    size: 0.1,
                    timestamp: Utc::now().timestamp(),
                });
            } else if ma5 < ma20 && current_position > 0.0 {
                signals.push(Signal {
                    symbol: latest.symbol.clone(),
                    action: SignalAction::Sell,
                    size: 1.0,
                    timestamp: Utc::now().timestamp(),
                });
            }

            signals
        }
    }

    impl Default for StrategySandbox {
        fn default() -> Self {
            Self::new()
        }
    }
}

impl Strategy {
    pub fn new(name: String, code: String, config: Option<StrategyConfig>) -> Self {
        let now = Utc::now().timestamp();
        Strategy {
            strategy_id: Uuid::new_v4().to_string(),
            name,
            code,
            config,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn update_code(&mut self, code: String) {
        self.code = code;
        self.updated_at = Utc::now().timestamp();
    }

    pub fn update_config(&mut self, config: StrategyConfig) {
        self.config = Some(config);
        self.updated_at = Utc::now().timestamp();
    }
}
