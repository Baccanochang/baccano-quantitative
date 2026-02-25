use crate::models::FactorValue;
use crate::models::OHLCV;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

pub struct FactorEngine {
    cache: Arc<RwLock<HashMap<String, Vec<FactorValue>>>>,
}

impl FactorEngine {
    pub fn new() -> Self {
        FactorEngine {
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn calculate_momentum(&self, ohlcv_data: &[OHLCV], period: usize) -> Vec<f64> {
        if ohlcv_data.len() < period {
            return vec![];
        }

        let mut result = Vec::new();
        for i in period..ohlcv_data.len() {
            let current = ohlcv_data[i].close;
            let past = ohlcv_data[i - period].close;
            let momentum = (current - past) / past;
            result.push(momentum);
        }
        result
    }

    pub fn calculate_ma(&self, ohlcv_data: &[OHLCV], period: usize) -> Vec<f64> {
        if ohlcv_data.len() < period {
            return vec![];
        }

        let mut result = Vec::new();
        for i in (period - 1)..ohlcv_data.len() {
            let sum: f64 = ohlcv_data[(i + 1 - period)..=i]
                .iter()
                .map(|x| x.close)
                .sum();
            result.push(sum / period as f64);
        }
        result
    }

    pub fn calculate_ema(&self, ohlcv_data: &[OHLCV], period: usize) -> Vec<f64> {
        if ohlcv_data.len() < period {
            return vec![];
        }

        let multiplier = 2.0 / (period as f64 + 1.0);
        let mut result = Vec::new();

        let initial_ma: f64 = ohlcv_data[..period]
            .iter()
            .map(|x| x.close)
            .sum::<f64>()
            / period as f64;
        result.push(initial_ma);

        for i in period..ohlcv_data.len() {
            let ema_prev = *result.last().unwrap();
            let ema = (ohlcv_data[i].close - ema_prev) * multiplier + ema_prev;
            result.push(ema);
        }
        result
    }

    pub fn calculate_rsi(&self, ohlcv_data: &[OHLCV], period: usize) -> Vec<f64> {
        if ohlcv_data.len() < period + 1 {
            return vec![];
        }

        let mut gains = Vec::new();
        let mut losses = Vec::new();

        for i in 1..ohlcv_data.len() {
            let change = ohlcv_data[i].close - ohlcv_data[i - 1].close;
            if change > 0.0 {
                gains.push(change);
                losses.push(0.0);
            } else {
                gains.push(0.0);
                losses.push(-change);
            }
        }

        let mut result = Vec::new();
        let mut avg_gain = gains[..period].iter().sum::<f64>() / period as f64;
        let mut avg_loss = losses[..period].iter().sum::<f64>() / period as f64;

        if avg_loss == 0.0 {
            result.push(100.0);
        } else {
            let rs = avg_gain / avg_loss;
            result.push(100.0 - (100.0 / (1.0 + rs)));
        }

        for i in period..gains.len() {
            avg_gain = (avg_gain * (period - 1) as f64 + gains[i]) / period as f64;
            avg_loss = (avg_loss * (period - 1) as f64 + losses[i]) / period as f64;

            if avg_loss == 0.0 {
                result.push(100.0);
            } else {
                let rs = avg_gain / avg_loss;
                result.push(100.0 - (100.0 / (1.0 + rs)));
            }
        }

        result
    }

    pub fn calculate_volatility(&self, ohlcv_data: &[OHLCV], period: usize) -> Vec<f64> {
        if ohlcv_data.len() < period {
            return vec![];
        }

        let mut result = Vec::new();
        
        for i in period..ohlcv_data.len() {
            let returns: Vec<f64> = ohlcv_data[(i + 1 - period)..=i]
                .windows(2)
                .map(|w| (w[1].close - w[0].close) / w[0].close)
                .collect();
            
            let mean: f64 = returns.iter().sum::<f64>() / returns.len() as f64;
            let variance: f64 = returns.iter()
                .map(|r| (r - mean).powi(2))
                .sum::<f64>() / returns.len() as f64;
            
            result.push(variance.sqrt());
        }
        
        result
    }

    pub fn cache_factor(&self, symbol: &str, factor_name: &str, values: Vec<FactorValue>) {
        let key = format!("{}:{}", symbol, factor_name);
        let mut cache = self.cache.write().unwrap();
        cache.insert(key, values);
    }

    pub fn get_cached_factor(&self, symbol: &str, factor_name: &str) -> Option<Vec<FactorValue>> {
        let key = format!("{}:{}", symbol, factor_name);
        let cache = self.cache.read().unwrap();
        cache.get(&key).cloned()
    }
}

impl Default for FactorEngine {
    fn default() -> Self {
        Self::new()
    }
}
