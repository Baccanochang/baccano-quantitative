use crate::models::{HistoricalQuery, OHLCV, Symbol};
use async_trait::async_trait;

#[async_trait]
pub trait DataProvider: Send + Sync {
    async fn fetch_historical(&self, query: &HistoricalQuery) -> Result<Vec<OHLCV>, String>;
    async fn fetch_symbols(&self) -> Result<Vec<Symbol>, String>;
    async fn get_latest_price(&self, symbol: &str) -> Result<Option<f64>, String>;
}

pub mod mock {
    use super::*;
    use crate::models::OHLCV;
    use chrono::Utc;

    pub struct MockDataProvider {
        symbols: Vec<Symbol>,
    }

    impl MockDataProvider {
        pub fn new() -> Self {
            let symbols = vec![
                Symbol {
                    symbol: "AAPL".to_string(),
                    exchange: "NASDAQ".to_string(),
                    name: Some("Apple Inc.".to_string()),
                },
                Symbol {
                    symbol: "GOOGL".to_string(),
                    exchange: "NASDAQ".to_string(),
                    name: Some("Alphabet Inc.".to_string()),
                },
                Symbol {
                    symbol: "MSFT".to_string(),
                    exchange: "NASDAQ".to_string(),
                    name: Some("Microsoft Corporation".to_string()),
                },
                Symbol {
                    symbol: "TSLA".to_string(),
                    exchange: "NASDAQ".to_string(),
                    name: Some("Tesla, Inc.".to_string()),
                },
                Symbol {
                    symbol: "000001.SS".to_string(),
                    exchange: "SSE".to_string(),
                    name: Some("上证指数".to_string()),
                },
            ];
            MockDataProvider { symbols }
        }

        fn generate_ohlcv(&self, symbol: &str, days: i64) -> Vec<OHLCV> {
            use std::collections::hash_map::DefaultHasher;
            use std::hash::{Hash, Hasher};
            
            let base_price = match symbol {
                "AAPL" => 180.0,
                "GOOGL" => 140.0,
                "MSFT" => 380.0,
                "TSLA" => 250.0,
                "000001.SS" => 3200.0,
                _ => 100.0,
            };

            let mut hasher = DefaultHasher::new();
            symbol.hash(&mut hasher);
            let seed = hasher.finish();

            let mut result = Vec::new();
            let mut price = base_price;
            let now = Utc::now().timestamp();

            for i in (0..days).rev() {
                let ts = now - (i * 86400);
                let change = ((seed % 1000) as f64 / 10000.0) - 0.05;
                price = price * (1.0 + change);
                price = price.max(base_price * 0.5).min(base_price * 2.0);

                let high = price * (1.0 + (seed % 100) as f64 / 1000.0);
                let low = price * (1.0 - (seed % 100) as f64 / 1000.0);
                let open = if i % 2 == 0 { price } else { low + (high - low) * 0.3 };
                let volume = (1000000.0 + (seed % 10000000) as f64) * (1.0 + (i % 10) as f64 * 0.1);

                result.push(OHLCV {
                    symbol: symbol.to_string(),
                    ts,
                    open,
                    high,
                    low,
                    close: price,
                    volume,
                    available_at: Some(ts),
                });
            }

            result
        }
    }

    #[async_trait]
    impl DataProvider for MockDataProvider {
        async fn fetch_historical(&self, query: &HistoricalQuery) -> Result<Vec<OHLCV>, String> {
            let days = ((query.to - query.from) / 86400) as i64;
            Ok(self.generate_ohlcv(&query.symbol, days.max(1)))
        }

        async fn fetch_symbols(&self) -> Result<Vec<Symbol>, String> {
            Ok(self.symbols.clone())
        }

        async fn get_latest_price(&self, symbol: &str) -> Result<Option<f64>, String> {
            let ohlcv = self.generate_ohlcv(symbol, 1);
            Ok(ohlcv.last().map(|x| x.close))
        }
    }
}
