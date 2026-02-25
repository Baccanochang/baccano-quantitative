use rusqlite::{Connection, Result as SqlResult};
use std::path::Path;
use std::sync::Mutex;

pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    pub fn new<P: AsRef<Path>>(path: P) -> SqlResult<Self> {
        let conn = Connection::open(path)?;
        let db = Database {
            conn: Mutex::new(conn),
        };
        db.initialize()?;
        Ok(db)
    }

    pub fn in_memory() -> SqlResult<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Database {
            conn: Mutex::new(conn),
        };
        db.initialize()?;
        Ok(db)
    }

    fn initialize(&self) -> SqlResult<()> {
        let conn = self.conn.lock().unwrap();
        
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS symbols (
                symbol TEXT PRIMARY KEY,
                exchange TEXT NOT NULL,
                name TEXT
            );

            CREATE TABLE IF NOT EXISTS ohlcv (
                symbol TEXT NOT NULL,
                ts INTEGER NOT NULL,
                open REAL NOT NULL,
                high REAL NOT NULL,
                low REAL NOT NULL,
                close REAL NOT NULL,
                volume REAL NOT NULL,
                available_at INTEGER,
                PRIMARY KEY (symbol, ts)
            );

            CREATE TABLE IF NOT EXISTS factor_values (
                symbol TEXT NOT NULL,
                factor_name TEXT NOT NULL,
                factor_version TEXT NOT NULL,
                ts INTEGER NOT NULL,
                value REAL,
                PRIMARY KEY (symbol, factor_name, factor_version, ts)
            );

            CREATE TABLE IF NOT EXISTS orders (
                order_id TEXT PRIMARY KEY,
                strategy_id TEXT NOT NULL,
                symbol TEXT NOT NULL,
                side TEXT NOT NULL,
                qty REAL NOT NULL,
                price REAL,
                status TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                filled_qty REAL DEFAULT 0
            );

            CREATE TABLE IF NOT EXISTS trades (
                trade_id TEXT PRIMARY KEY,
                order_id TEXT NOT NULL,
                symbol TEXT NOT NULL,
                qty REAL NOT NULL,
                price REAL NOT NULL,
                time INTEGER NOT NULL,
                fee REAL DEFAULT 0,
                FOREIGN KEY (order_id) REFERENCES orders(order_id)
            );

            CREATE TABLE IF NOT EXISTS account_snapshots (
                ts INTEGER PRIMARY KEY,
                cash REAL NOT NULL,
                total_value REAL NOT NULL,
                nav REAL NOT NULL
            );

            CREATE TABLE IF NOT EXISTS strategies (
                strategy_id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                code TEXT NOT NULL,
                config TEXT,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS backtest_reports (
                report_id TEXT PRIMARY KEY,
                strategy_id TEXT NOT NULL,
                start_date INTEGER NOT NULL,
                end_date INTEGER NOT NULL,
                initial_capital REAL NOT NULL,
                final_value REAL NOT NULL,
                total_return REAL NOT NULL,
                sharpe_ratio REAL,
                max_drawdown REAL,
                report_data TEXT,
                created_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_ohlcv_symbol_ts ON ohlcv(symbol, ts);
            CREATE INDEX IF NOT EXISTS idx_factor_values_symbol_ts ON factor_values(symbol, ts);
            CREATE INDEX IF NOT EXISTS idx_orders_strategy ON orders(strategy_id);
            CREATE INDEX IF NOT EXISTS idx_trades_order ON trades(order_id);
            "#,
        )?;

        Ok(())
    }

    pub fn connection(&self) -> std::sync::MutexGuard<Connection> {
        self.conn.lock().unwrap()
    }
}
