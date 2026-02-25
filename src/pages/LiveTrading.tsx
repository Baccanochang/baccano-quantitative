import { useEffect, useState } from 'react';
import { api } from '../api';
import type { AccountSummary, Position, Symbol } from '../api';

export default function LiveTrading() {
  const [account, setAccount] = useState<AccountSummary | null>(null);
  const [positions, setPositions] = useState<Position[]>([]);
  const [symbols, setSymbols] = useState<Symbol[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [orderForm, setOrderForm] = useState({
    symbol: '',
    side: 'buy',
    qty: 1,
    price: 0,
  });
  const [submitting, setSubmitting] = useState(false);
  const [orderStatus, setOrderStatus] = useState<string | null>(null);

  useEffect(() => {
    loadData();
    const interval = setInterval(loadData, 5000);
    return () => clearInterval(interval);
  }, []);

  const loadData = async () => {
    try {
      const [accountData, positionsData, symbolsData] = await Promise.all([
        api.getAccount(),
        api.getPositions(),
        api.listSymbols(),
      ]);

      setAccount(accountData);
      setPositions(positionsData);
      setSymbols(symbolsData);

      if (symbolsData.length > 0 && !orderForm.symbol) {
        const firstSymbol = symbolsData[0].symbol;
        const price = await api.getLatestPrice(firstSymbol);
        if (price) {
          await api.setBrokerPrice(firstSymbol, price);
          setOrderForm(prev => ({ ...prev, symbol: firstSymbol, price }));
        }
      }
    } catch (err) {
      console.error('加载数据失败:', err);
    } finally {
      setLoading(false);
    }
  };

  const handleSymbolChange = async (symbol: string) => {
    try {
      const price = await api.getLatestPrice(symbol);
      if (price) {
        await api.setBrokerPrice(symbol, price);
        setOrderForm(prev => ({ ...prev, symbol, price: price || 0 }));
      }
    } catch (err) {
      console.error('获取价格失败:', err);
    }
  };

  const handleSubmitOrder = async () => {
    if (!orderForm.symbol || orderForm.qty <= 0) {
      setError('请填写正确的订单信息');
      return;
    }

    try {
      setSubmitting(true);
      setError(null);
      setOrderStatus(null);

      const result = await api.placeOrder(
        'default',
        orderForm.symbol,
        orderForm.side,
        orderForm.qty,
        orderForm.price > 0 ? orderForm.price : undefined
      );

      setOrderStatus(`订单已提交: ${result.order_id}`);
      setOrderForm(prev => ({ ...prev, qty: 1 }));
      loadData();
    } catch (err) {
      setError(err instanceof Error ? err.message : '下单失败');
    } finally {
      setSubmitting(false);
    }
  };

  const formatNumber = (num: number, decimals = 2) => {
    return num.toLocaleString('zh-CN', { minimumFractionDigits: decimals, maximumFractionDigits: decimals });
  };

  if (loading) {
    return <div className="loading">加载中...</div>;
  }

  return (
    <div className="live-trading">
      <div className="page-header">
        <h2 className="page-title">实盘交易</h2>
        <p className="page-subtitle">实时交易执行与账户管理</p>
      </div>

      {error && <div className="error-message">{error}</div>}
      {orderStatus && (
        <div style={{ backgroundColor: '#d1fae5', color: '#065f46', padding: '12px', borderRadius: '6px', marginBottom: '16px' }}>
          {orderStatus}
        </div>
      )}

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
          <div className="stat-label">持仓数量</div>
          <div className="stat-value">{positions.length}</div>
        </div>
        <div className="stat-card">
          <div className="stat-label">总盈亏</div>
          <div className={`stat-value ${(account?.total_pnl || 0) >= 0 ? 'positive' : 'negative'}`}>
            {formatNumber(account?.total_pnl || 0)}
          </div>
        </div>
      </div>

      <div className="grid-2">
        <div className="card">
          <div className="card-header">
            <h3 className="card-title">下单</h3>
          </div>

          <div className="form-group">
            <label className="form-label">交易品种</label>
            <select
              className="form-select"
              value={orderForm.symbol}
              onChange={e => handleSymbolChange(e.target.value)}
            >
              <option value="">选择品种</option>
              {symbols.map(symbol => (
                <option key={symbol.symbol} value={symbol.symbol}>
                  {symbol.symbol} - {symbol.name || symbol.exchange}
                </option>
              ))}
            </select>
          </div>

          <div className="form-group">
            <label className="form-label">交易方向</label>
            <div style={{ display: 'flex', gap: '12px' }}>
              <button
                className={`btn ${orderForm.side === 'buy' ? 'btn-success' : 'btn-secondary'}`}
                onClick={() => setOrderForm(prev => ({ ...prev, side: 'buy' }))}
                style={{ flex: 1 }}
              >
                买入
              </button>
              <button
                className={`btn ${orderForm.side === 'sell' ? 'btn-danger' : 'btn-secondary'}`}
                onClick={() => setOrderForm(prev => ({ ...prev, side: 'sell' }))}
                style={{ flex: 1 }}
              >
                卖出
              </button>
            </div>
          </div>

          <div className="form-group">
            <label className="form-label">数量</label>
            <input
              type="number"
              className="form-input"
              value={orderForm.qty}
              onChange={e => setOrderForm(prev => ({ ...prev, qty: Number(e.target.value) }))}
              min="0.01"
              step="0.01"
            />
          </div>

          <div className="form-group">
            <label className="form-label">价格 (0 为市价)</label>
            <input
              type="number"
              className="form-input"
              value={orderForm.price}
              onChange={e => setOrderForm(prev => ({ ...prev, price: Number(e.target.value) }))}
              min="0"
              step="0.01"
            />
          </div>

          <button
            className={`btn ${orderForm.side === 'buy' ? 'btn-success' : 'btn-danger'}`}
            onClick={handleSubmitOrder}
            disabled={submitting || !orderForm.symbol}
            style={{ width: '100%' }}
          >
            {submitting ? '提交中...' : `${orderForm.side === 'buy' ? '买入' : '卖出'} ${orderForm.symbol}`}
          </button>
        </div>

        <div className="card">
          <div className="card-header">
            <h3 className="card-title">持仓</h3>
          </div>

          {positions.length === 0 ? (
            <div className="loading">暂无持仓</div>
          ) : (
            <table className="table">
              <thead>
                <tr>
                  <th>代码</th>
                  <th>数量</th>
                  <th>成本价</th>
                  <th>现价</th>
                  <th>市值</th>
                  <th>盈亏</th>
                </tr>
              </thead>
              <tbody>
                {positions.map(position => (
                  <tr key={position.symbol}>
                    <td>{position.symbol}</td>
                    <td>{formatNumber(position.qty, 4)}</td>
                    <td>{formatNumber(position.avg_price)}</td>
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
      </div>

      <div className="card">
        <div className="card-header">
          <h3 className="card-title">风险提示</h3>
        </div>
        <div style={{ color: 'var(--text-secondary)', lineHeight: '1.8' }}>
          <p>• 当前为模拟交易模式，仅供学习测试使用</p>
          <p>• 实际交易前请确认了解相关风险</p>
          <p>• 建议设置止损单控制风险</p>
        </div>
      </div>
    </div>
  );
}
