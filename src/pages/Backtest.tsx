import { useEffect, useState } from 'react';
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer } from 'recharts';
import { api } from '../api';
import type { BacktestConfig, BacktestResult, Symbol } from '../api';

export default function Backtest() {
  const [symbols, setSymbols] = useState<Symbol[]>([]);
  const [selectedSymbols, setSelectedSymbols] = useState<string[]>([]);
  const [config, setConfig] = useState({
    strategyId: 'demo',
    initialCapital: 1000000,
    startDate: Math.floor((Date.now() - 365 * 24 * 60 * 60 * 1000) / 1000),
    endDate: Math.floor(Date.now() / 1000),
  });
  const [result, setResult] = useState<BacktestResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadSymbols();
  }, []);

  const loadSymbols = async () => {
    try {
      const data = await api.listSymbols();
      setSymbols(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : '加载股票列表失败');
    }
  };

  const handleSymbolToggle = (symbol: string) => {
    setSelectedSymbols(prev => 
      prev.includes(symbol) 
        ? prev.filter(s => s !== symbol)
        : [...prev, symbol]
    );
  };

  const handleRunBacktest = async () => {
    if (selectedSymbols.length === 0) {
      setError('请至少选择一个交易品种');
      return;
    }

    try {
      setLoading(true);
      setError(null);
      setResult(null);

      const backtestConfig: BacktestConfig = {
        strategy_id: config.strategyId,
        start_date: config.startDate,
        end_date: config.endDate,
        initial_capital: config.initialCapital,
        symbols: selectedSymbols,
      };

      const backtestResult = await api.runBacktest(backtestConfig);
      setResult(backtestResult);
    } catch (err) {
      setError(err instanceof Error ? err.message : '回测运行失败');
    } finally {
      setLoading(false);
    }
  };

  const formatNumber = (num: number, decimals = 2) => {
    return num.toLocaleString('zh-CN', { minimumFractionDigits: decimals, maximumFractionDigits: decimals });
  };

  const formatPercent = (num: number) => {
    return (num * 100).toFixed(2) + '%';
  };

  const formatDate = (timestamp: number) => {
    return new Date(timestamp * 1000).toLocaleDateString('zh-CN');
  };

  const chartData = result?.equity_curve.map(eq => ({
    date: formatDate(eq.ts),
    value: eq.total_value,
    nav: eq.nav,
  })) || [];

  return (
    <div className="backtest">
      <div className="page-header">
        <h2 className="page-title">回测</h2>
        <p className="page-subtitle">策略回测与绩效分析</p>
      </div>

      {error && <div className="error-message">{error}</div>}

      <div className="grid-2">
        <div className="card">
          <div className="card-header">
            <h3 className="card-title">回测配置</h3>
          </div>
          
          <div className="form-group">
            <label className="form-label">初始资金</label>
            <input
              type="number"
              className="form-input"
              value={config.initialCapital}
              onChange={e => setConfig({ ...config, initialCapital: Number(e.target.value) })}
            />
          </div>

          <div className="form-group">
            <label className="form-label">开始日期</label>
            <input
              type="date"
              className="form-input"
              value={new Date(config.startDate * 1000).toISOString().split('T')[0]}
              onChange={e => setConfig({ ...config, startDate: Math.floor(new Date(e.target.value).getTime() / 1000) })}
            />
          </div>

          <div className="form-group">
            <label className="form-label">结束日期</label>
            <input
              type="date"
              className="form-input"
              value={new Date(config.endDate * 1000).toISOString().split('T')[0]}
              onChange={e => setConfig({ ...config, endDate: Math.floor(new Date(e.target.value).getTime() / 1000) })}
            />
          </div>

          <div className="form-group">
            <label className="form-label">选择品种</label>
            <div style={{ maxHeight: '200px', overflowY: 'auto', border: '1px solid var(--border-color)', borderRadius: '6px', padding: '8px' }}>
              {symbols.map(symbol => (
                <label key={symbol.symbol} style={{ display: 'flex', alignItems: 'center', marginBottom: '8px', cursor: 'pointer' }}>
                  <input
                    type="checkbox"
                    checked={selectedSymbols.includes(symbol.symbol)}
                    onChange={() => handleSymbolToggle(symbol.symbol)}
                    style={{ marginRight: '8px' }}
                  />
                  {symbol.symbol} - {symbol.name || symbol.exchange}
                </label>
              ))}
            </div>
          </div>

          <button 
            className="btn btn-primary" 
            onClick={handleRunBacktest}
            disabled={loading}
            style={{ width: '100%' }}
          >
            {loading ? '运行中...' : '运行回测'}
          </button>
        </div>

        <div className="card">
          <div className="card-header">
            <h3 className="card-title">回测结果</h3>
          </div>
          
          {!result ? (
            <div className="loading">请配置参数并运行回测</div>
          ) : (
            <>
              <div className="stats-grid" style={{ marginBottom: '16px' }}>
                <div className="stat-card">
                  <div className="stat-label">总收益率</div>
                  <div className={`stat-value ${result.metrics.total_return >= 0 ? 'positive' : 'negative'}`}>
                    {formatPercent(result.metrics.total_return)}
                  </div>
                </div>
                <div className="stat-card">
                  <div className="stat-label">年化收益率</div>
                  <div className={`stat-value ${result.metrics.annualized_return >= 0 ? 'positive' : 'negative'}`}>
                    {formatPercent(result.metrics.annualized_return)}
                  </div>
                </div>
                <div className="stat-card">
                  <div className="stat-label">夏普比率</div>
                  <div className="stat-value">{formatNumber(result.metrics.sharpe_ratio)}</div>
                </div>
                <div className="stat-card">
                  <div className="stat-label">最大回撤</div>
                  <div className="stat-value negative">{formatPercent(result.metrics.max_drawdown)}</div>
                </div>
                <div className="stat-card">
                  <div className="stat-label">胜率</div>
                  <div className="stat-value">{formatPercent(result.metrics.win_rate)}</div>
                </div>
                <div className="stat-card">
                  <div className="stat-label">交易次数</div>
                  <div className="stat-value">{result.metrics.total_trades}</div>
                </div>
              </div>

              <div className="chart-container" style={{ height: '300px' }}>
                <ResponsiveContainer width="100%" height="100%">
                  <LineChart data={chartData}>
                    <CartesianGrid strokeDasharray="3 3" />
                    <XAxis dataKey="date" tick={{ fontSize: 10 }} />
                    <YAxis />
                    <Tooltip formatter={(value) => formatNumber(Number(value))} />
                    <Line type="monotone" dataKey="value" stroke="#3b82f6" name="账户总值" />
                    <Line type="monotone" dataKey="nav" stroke="#10b981" name="净值" />
                  </LineChart>
                </ResponsiveContainer>
              </div>
            </>
          )}
        </div>
      </div>

      {result && result.trades.length > 0 && (
        <div className="card">
          <div className="card-header">
            <h3 className="card-title">交易记录</h3>
          </div>
          <table className="table">
            <thead>
              <tr>
                <th>时间</th>
                <th>代码</th>
                <th>方向</th>
                <th>数量</th>
                <th>价格</th>
                <th>手续费</th>
              </tr>
            </thead>
            <tbody>
              {result.trades.slice(0, 20).map(trade => (
                <tr key={trade.trade_id}>
                  <td>{formatDate(trade.time)}</td>
                  <td>{trade.symbol}</td>
                  <td>{trade.qty > 0 ? '买入' : '卖出'}</td>
                  <td>{formatNumber(Math.abs(trade.qty), 4)}</td>
                  <td>{formatNumber(trade.price)}</td>
                  <td>{formatNumber(trade.fee)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
