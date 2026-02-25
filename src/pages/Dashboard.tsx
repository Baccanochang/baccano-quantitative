import { useEffect, useState } from 'react';
import { LineChart, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer } from 'recharts';
import { api } from '../api';
import type { AccountSummary, Position, Symbol } from '../api';

export default function Dashboard() {
  const [account, setAccount] = useState<AccountSummary | null>(null);
  const [positions, setPositions] = useState<Position[]>([]);
  const [symbols, setSymbols] = useState<Symbol[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadData();
  }, []);

  const loadData = async () => {
    try {
      setLoading(true);
      setError(null);
      
      const [accountData, positionsData, symbolsData] = await Promise.all([
        api.getAccount(),
        api.getPositions(),
        api.listSymbols(),
      ]);

      setAccount(accountData);
      setPositions(positionsData);
      setSymbols(symbolsData);

      for (const symbol of symbolsData.slice(0, 5)) {
        const price = await api.getLatestPrice(symbol.symbol);
        if (price) {
          await api.setBrokerPrice(symbol.symbol, price);
        }
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : '加载数据失败');
    } finally {
      setLoading(false);
    }
  };

  if (loading) {
    return <div className="loading">加载中...</div>;
  }

  if (error) {
    return <div className="error-message">{error}</div>;
  }

  const formatNumber = (num: number, decimals = 2) => {
    return num.toLocaleString('zh-CN', { minimumFractionDigits: decimals, maximumFractionDigits: decimals });
  };

  const formatPercent = (num: number) => {
    return (num * 100).toFixed(2) + '%';
  };

  return (
    <div className="dashboard">
      <div className="page-header">
        <h2 className="page-title">仪表盘</h2>
        <p className="page-subtitle">实时账户概览和监控</p>
      </div>

      <div className="stats-grid">
        <div className="stat-card">
          <div className="stat-label">账户总值</div>
          <div className="stat-value">{formatNumber(account?.total_value || 0)}</div>
        </div>
        <div className="stat-card">
          <div className="stat-label">可用现金</div>
          <div className="stat-value">{formatNumber(account?.cash || 0)}</div>
        </div>
        <div className="stat-card">
          <div className="stat-label">持仓市值</div>
          <div className="stat-value">
            {formatNumber(positions.reduce((sum, p) => sum + p.market_value, 0))}
          </div>
        </div>
        <div className="stat-card">
          <div className="stat-label">总盈亏</div>
          <div className={`stat-value ${(account?.total_pnl || 0) >= 0 ? 'positive' : 'negative'}`}>
            {formatNumber(account?.total_pnl || 0)} ({formatPercent((account?.total_pnl || 0) / (account?.total_value || 1))})
          </div>
        </div>
      </div>

      <div className="grid-2">
        <div className="card">
          <div className="card-header">
            <h3 className="card-title">持仓列表</h3>
          </div>
          {positions.length === 0 ? (
            <div className="loading">暂无持仓</div>
          ) : (
            <table className="table">
              <thead>
                <tr>
                  <th>代码</th>
                  <th>数量</th>
                  <th>当前价</th>
                  <th>市值</th>
                  <th>盈亏</th>
                </tr>
              </thead>
              <tbody>
                {positions.map((position) => (
                  <tr key={position.symbol}>
                    <td>{position.symbol}</td>
                    <td>{formatNumber(position.qty, 4)}</td>
                    <td>{formatNumber(position.current_price)}</td>
                    <td>{formatNumber(position.market_value)}</td>
                    <td className={position.pnl >= 0 ? 'positive' : 'negative'}>
                      {formatNumber(position.pnl)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>

        <div className="card">
          <div className="card-header">
            <h3 className="card-title">市场报价</h3>
          </div>
          <table className="table">
            <thead>
              <tr>
                <th>代码</th>
                <th>交易所</th>
                <th>名称</th>
                <th>价格</th>
              </tr>
            </thead>
            <tbody>
              {symbols.map((symbol) => (
                <tr key={symbol.symbol}>
                  <td>{symbol.symbol}</td>
                  <td>{symbol.exchange}</td>
                  <td>{symbol.name || '-'}</td>
                  <td>-</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </div>

      <div className="card">
        <div className="card-header">
          <h3 className="card-title">净值曲线</h3>
        </div>
        <div className="chart-container">
          <ResponsiveContainer width="100%" height={300}>
            <LineChart data={[]}>
              <CartesianGrid strokeDasharray="3 3" />
              <XAxis dataKey="name" />
              <YAxis />
              <Tooltip />
              <Line type="monotone" dataKey="value" stroke="#3b82f6" />
            </LineChart>
          </ResponsiveContainer>
        </div>
      </div>
    </div>
  );
}
