# 量化交易桌面软件需求开发文档（Tauri + Rust + Python 沙箱）

## 1. 项目概述

 **项目名称** ：量化交易桌面软件

 **目标** ：
开发一个完整的量化交易桌面应用，具备以下功能：

* 数据管理（历史行情、因子、财务、新闻）
* 回测引擎（事件驱动）
* 策略管理（支持 Python 沙箱化策略）
* 实盘交易执行（支持 Broker Adapter，可扩展）
* 风控与会计（P&L、风险报警）
* 可视化前端（净值曲线、策略监控、回测报告）
* 安全沙箱化策略执行
* 跨平台打包（Windows / Mac / Linux）

---

## 2. 系统架构与模块交互图

```mermaid
flowchart TD
    %% 前端
    A[Frontend (Tauri + React)] -->|IPC / Commands| B[Rust Core]

    %% Rust 核心
    B --> C[Data Layer (SQLite / Parquet)]
    B --> D[Factor Engine / Feature Store]
    B --> E[Backtest Engine]
    B --> F[Execution Manager / Broker Adapter]
    B --> G[Risk Manager & Accounting]
    B --> H[Logging / Monitoring]

    %% 策略沙箱
    B -->|Sandbox API| I[Python / WASM Strategy]
  
    %% 数据流
    C --> D
    D --> I
    I --> E
    I --> F
    F --> G
    G --> B

    %% 回测流程
    subgraph 回测
        D --> E
        I --> E
        E --> G
    end

    %% 实盘流程
    subgraph 实盘
        D --> F
        I --> F
        F --> G
    end

    %% 前端监听事件
    H -->|Event: order_update / trade_executed / risk_alert| A
    G -->|Account Snapshot / P&L| A
    E -->|Backtest Report| A
```

 **图说明** ：

* **前端 Tauri** ：通过 IPC 调用 Rust 核心，显示回测/实盘数据
* **Rust 核心** ：数据层、因子、回测引擎、执行管理、风控会计、日志监控
* **Python / WASM 策略** ：只访问 Factor/Price API，沙箱执行，生成买/卖信号
* **数据流** ：数据 → 因子 → 策略 → 回测/实盘 → 风控 → 核心
* **前端事件监听** ：订单更新、成交回报、风险报警、回测报告

---

## 3. 模块设计

### 3.1 数据层（Data Layer）

* **职责** ：获取行情/财务/新闻，数据清洗、版本化
* **存储** ：SQLite + Parquet
* **接口** ：

```rust
#[async_trait]
trait DataProvider {
    async fn fetch_historical(symbol: &str, from: DateTime<Utc>, to: DateTime<Utc>) -> Result<OHLCVSeries>;
    async fn stream_live(symbols: Vec<String>) -> Result<StreamHandle>;
}
```

### 3.2 因子/特征层

* **职责** ：计算因子特征、版本化、缓存
* **存储表** ：

```sql
factor_values(symbol, factor_name, factor_version, ts, value)
```

### 3.3 策略层（Python Sandbox）

* **接口示例** ：

```python
def on_bar(context, bar):
    momentum = context.get_factor("momentum_20", bar.symbol)
    if momentum > 0.05:
        return [Signal(symbol=bar.symbol, action="buy", size=0.05)]
    return []
```

* **安全措施** ：CPU / 内存 / 执行时间限制，禁止文件/网络访问

### 3.4 回测引擎

* **事件驱动** ：

```
bar/tick -> 策略 -> 风控 -> 撮合 -> 账户更新
```

* **功能** ：成本模型、多周期回测、回测报告
* **优化** ：Rust 高性能单线程，参数扫描并行化

### 3.5 实盘执行（Execution Manager）

```rust
#[async_trait]
trait Broker {
    async fn place_order(order: Order) -> Result<OrderResponse>;
    async fn cancel_order(order_id: &str) -> Result<()>;
    async fn query_order(order_id: &str) -> Result<OrderStatus>;
}
```

* **功能** ：订单拆分、部分成交、幂等、断点恢复、风控检查

### 3.6 风控 & 会计

* 风控规则：单笔/总仓位限制，当日最大亏损熔断
* 会计：P&L、未实现盈亏、手续费、对账

### 3.7 前端 UI（Tauri + React）

* 仪表盘、策略管理、回测工作台、数据管理、实盘监控
* 图表库：ECharts / Plotly

---

## 4. 数据库设计（SQLite + Parquet）

```sql
CREATE TABLE symbols (symbol TEXT PRIMARY KEY, exchange TEXT, name TEXT);
CREATE TABLE ohlcv (symbol TEXT, ts INTEGER, open REAL, high REAL, low REAL, close REAL, volume REAL, available_at INTEGER);
CREATE TABLE factor_values (symbol TEXT, factor_name TEXT, factor_version TEXT, ts INTEGER, value REAL);
CREATE TABLE orders (order_id TEXT PRIMARY KEY, strategy_id TEXT, symbol TEXT, side TEXT, qty REAL, price REAL, status TEXT, created_at INTEGER, filled_qty REAL DEFAULT 0);
CREATE TABLE trades (trade_id TEXT PRIMARY KEY, order_id TEXT, symbol TEXT, qty REAL, price REAL, time INTEGER, fee REAL);
CREATE TABLE account_snapshots (ts INTEGER PRIMARY KEY, cash REAL, total_value REAL, nav REAL);
```

---

## 5. IPC / API 设计（Tauri Commands & Events）

* **Commands** ：
* `fetch_historical({symbol, from, to, timeframe})`
* `list_strategies()`
* `deploy_strategy({strategy_id, code, config})`
* `run_backtest({strategy_id, start, end, capital})`
* `start_live_session({session_id, broker_config, symbols})`
* `stop_live_session(session_id)`
* `get_account_snapshot()`
* `download_data({provider, symbols, start, end})`
* **Events** ：
* `order_update`, `trade_executed`, `risk_alert`

---

## 6. Python Sandbox 与 Rust 集成

* 提供 API：
  * `context.get_factor(symbol, ts)`
  * `context.get_price(symbol, ts)`
  * `emit_signal(symbol, action, size)`
* 执行限制：CPU / 内存 / 时间，禁止文件/网络访问

---

## 7. 开发阶段计划

 **Phase 0 — 框架** ：Tauri + React + Rust 核心 + SQLite
 **Phase 1 — 数据与因子** ：DataProvider trait + Factor Engine
 **Phase 2 — 策略与回测** ：Python 沙箱接口 + 事件驱动回测
 **Phase 3 — 实盘执行** ：Broker Adapter + Order Manager + 风控
 **Phase 4 — UI & 监控** ：仪表盘、策略管理、回测报告
 **Phase 5 — 打包发布** ：Tauri 打包、自动更新、密钥管理

---

## 8. 安全性设计

* 密钥管理：OS Keychain
* 策略沙箱化：禁止访问文件/网络
* 审计日志：下单、策略部署留痕
* 网络通信：TLS
* 用户告知：启用 Python 沙箱策略需确认风险

---

## 9. 可选高级功能

* 云端策略/数据备份
* 多用户策略共享
* 插件市场（策略、数据源、Broker Adapter）
