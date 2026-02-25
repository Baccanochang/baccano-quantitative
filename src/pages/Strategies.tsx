import { useEffect, useState } from 'react';
import { api } from '../api';
import type { Strategy } from '../api';

export default function Strategies() {
  const [strategies, setStrategies] = useState<Strategy[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showForm, setShowForm] = useState(false);
  const [editingStrategy, setEditingStrategy] = useState<Strategy | null>(null);
  const [formData, setFormData] = useState({
    name: '',
    code: '',
  });

  useEffect(() => {
    loadStrategies();
  }, []);

  const loadStrategies = async () => {
    try {
      setLoading(true);
      const data = await api.listStrategies();
      setStrategies(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : '加载策略失败');
    } finally {
      setLoading(false);
    }
  };

  const handleSave = async () => {
    if (!formData.name || !formData.code) {
      setError('请填写策略名称和代码');
      return;
    }

    try {
      setError(null);
      await api.saveStrategy(formData.name, formData.code);
      setFormData({ name: '', code: '' });
      setShowForm(false);
      loadStrategies();
    } catch (err) {
      setError(err instanceof Error ? err.message : '保存策略失败');
    }
  };

  const handleDelete = async (strategyId: string) => {
    if (!confirm('确定要删除这个策略吗？')) return;

    try {
      await api.deleteStrategy(strategyId);
      loadStrategies();
    } catch (err) {
      setError(err instanceof Error ? err.message : '删除策略失败');
    }
  };

  const handleCancel = () => {
    setFormData({ name: '', code: '' });
    setShowForm(false);
    setEditingStrategy(null);
  };

  const formatDate = (timestamp: number) => {
    return new Date(timestamp * 1000).toLocaleString('zh-CN');
  };

  const demoCode = `def on_bar(context, bar):
    # 示例策略：移动平均线交叉策略
    # 获取历史数据
    prices = context.get_history(bar.symbol, 20)
    if len(prices) < 20:
        return []
    
    ma5 = sum(prices[-5:]) / 5
    ma20 = sum(prices[-20:]) / 20
    
    position = context.get_position(bar.symbol)
    
    if ma5 > ma20 and position == 0:
        return [Signal(symbol=bar.symbol, action="buy", size=0.1)]
    elif ma5 < ma20 and position > 0:
        return [Signal(symbol=bar.symbol, action="sell", size=1.0)]
    
    return []
`;

  if (loading) {
    return <div className="loading">加载中...</div>;
  }

  return (
    <div className="strategies">
      <div className="page-header">
        <h2 className="page-title">策略管理</h2>
        <p className="page-subtitle">创建、编辑和管理交易策略</p>
      </div>

      {error && <div className="error-message">{error}</div>}

      <div className="card">
        <div className="card-header">
          <h3 className="card-title">策略列表</h3>
          <button className="btn btn-primary" onClick={() => setShowForm(true)}>
            新建策略
          </button>
        </div>

        {strategies.length === 0 ? (
          <div className="loading">暂无策略，点击"新建策略"创建</div>
        ) : (
          <table className="table">
            <thead>
              <tr>
                <th>名称</th>
                <th>创建时间</th>
                <th>更新时间</th>
                <th>操作</th>
              </tr>
            </thead>
            <tbody>
              {strategies.map(strategy => (
                <tr key={strategy.strategy_id}>
                  <td>{strategy.name}</td>
                  <td>{formatDate(strategy.created_at)}</td>
                  <td>{formatDate(strategy.updated_at)}</td>
                  <td>
                    <button
                      className="btn btn-danger"
                      onClick={() => handleDelete(strategy.strategy_id)}
                      style={{ padding: '6px 12px', fontSize: '12px' }}
                    >
                      删除
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </div>

      {showForm && (
        <div className="card">
          <div className="card-header">
            <h3 className="card-title">{editingStrategy ? '编辑策略' : '新建策略'}</h3>
          </div>

          <div className="form-group">
            <label className="form-label">策略名称</label>
            <input
              type="text"
              className="form-input"
              value={formData.name}
              onChange={e => setFormData({ ...formData, name: e.target.value })}
              placeholder="输入策略名称"
            />
          </div>

          <div className="form-group">
            <label className="form-label">策略代码</label>
            <textarea
              className="form-input"
              value={formData.code}
              onChange={e => setFormData({ ...formData, code: e.target.value })}
              placeholder="输入 Python 策略代码"
              rows={15}
              style={{ fontFamily: 'monospace', resize: 'vertical' }}
            />
            <button
              className="btn btn-secondary"
              onClick={() => setFormData({ ...formData, code: demoCode })}
              style={{ marginTop: '8px' }}
            >
              插入示例代码
            </button>
          </div>

          <div style={{ display: 'flex', gap: '12px' }}>
            <button className="btn btn-primary" onClick={handleSave}>
              保存
            </button>
            <button className="btn btn-secondary" onClick={handleCancel}>
              取消
            </button>
          </div>
        </div>
      )}

      <div className="card">
        <div className="card-header">
          <h3 className="card-title">策略开发指南</h3>
        </div>
        <div style={{ lineHeight: '1.8', color: 'var(--text-secondary)' }}>
          <p style={{ marginBottom: '12px' }}>
            <strong>策略函数签名：</strong>
            <br />
            <code>def on_bar(context, bar) -&gt; List[Signal]</code>
          </p>
          <p style={{ marginBottom: '12px' }}>
            <strong>可用的 Context 方法：</strong>
          </p>
          <ul style={{ paddingLeft: '20px', marginBottom: '12px' }}>
            <li><code>context.get_history(symbol, days)</code> - 获取历史价格</li>
            <li><code>context.get_factor(symbol, factor_name)</code> - 获取因子值</li>
            <li><code>context.get_position(symbol)</code> - 获取持仓数量</li>
            <li><code>context.get_cash()</code> - 获取可用资金</li>
          </ul>
          <p style={{ marginBottom: '12px' }}>
            <strong>Signal 对象：</strong><br />
            <code>Signal(symbol, action, size)</code> - action 可选 "buy" 或 "sell"，size 为仓位比例 (0-1)
          </p>
          <p>
            <strong>安全限制：</strong> 策略在沙箱中运行，禁止文件访问、网络请求和导入外部模块
          </p>
        </div>
      </div>
    </div>
  );
}
