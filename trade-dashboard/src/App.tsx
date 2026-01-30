import { useState, useEffect } from 'react';
import Dashboard from './components/Dashboard';
import type { CandleData, StrategySignal, TickMessage } from './types';

const DEFAULT_ACCOUNT = {
  initialBalance: 10000,
  balance: 10000,
  equity: 10000,
  totalProfit: 0,
  feesPaid: 0,
  roi: 0
};

const DEFAULT_PERF: Record<string, { pnl: number; trades: number }> = {
  BTC: { pnl: 0, trades: 0 },
  ETH: { pnl: 0, trades: 0 },
  SOL: { pnl: 0, trades: 0 }
};

function App() {
  const [prices, setPrices] = useState<Record<string, CandleData[]>>({ BTC: [], ETH: [], SOL: [] });
  const [logs, setLogs] = useState<StrategySignal[]>([]);
  const [account, setAccount] = useState(DEFAULT_ACCOUNT);
  const [assetPerf, setAssetPerf] = useState<Record<string, { pnl: number; trades: number }>>(DEFAULT_PERF);
  const [metrics, setMetrics] = useState({ latency: 0, sharpe: 0 });

  const [selectedAsset, setSelectedAsset] = useState('BTC');

  useEffect(() => {
    const ws = new WebSocket('ws://localhost:8080/ws');

    ws.onopen = () => {
      console.log('Connected to Vantage Backend');
    };

    ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data);

        // Backend sends "msg_type" field, not "type"
        const msgType = data.msg_type || data.type;

        if (msgType === 'TICK') {
          const tick = data as TickMessage;
          const asset = tick.asset;
          const timestamp = tick.timestamp;
          const price = parseFloat(tick.price);

          // Parse Indicators
          const indicators = {
            sma: parseFloat(tick.indicators.sma),
            upper: parseFloat(tick.indicators.upper),
            lower: parseFloat(tick.indicators.lower),
            rsi: parseFloat(tick.indicators.rsi)
          };

          const dateObj = new Date(timestamp);
          const timeStr = `${dateObj.getHours()}:${dateObj.getMinutes()}:${dateObj.getSeconds()}.${dateObj.getMilliseconds().toString().padStart(3, '0')}`;

          const newCandle: CandleData = {
            time: timeStr,
            timestamp,
            price,
            indicators
          };

          setPrices(prev => {
            const history = prev[asset] || [];
            const newHistory = [...history, newCandle].slice(-100);
            return { ...prev, [asset]: newHistory };
          });

          // Latency
          const latency = Date.now() - timestamp;
          setMetrics(prev => ({ ...prev, latency }));
        }

        if (msgType === 'STRATEGY') {
          // Parse string values to numbers (backend sends strings)
          const pnl = parseFloat(data.pnl) || 0;
          const fee = parseFloat(data.fee) || 0;
          const equity = parseFloat(data.equity) || 0;
          const price = parseFloat(data.price) || 0;

          // NEW: Parse cumulative totals from backend
          const totalPnl = parseFloat(data.total_pnl) || 0;
          const totalFees = parseFloat(data.total_fees) || 0;

          const strat: StrategySignal = {
            type: 'STRATEGY',
            asset: data.asset,
            action: data.action,
            outcome: data.outcome,
            price: price,
            pnl: pnl,
            fee: fee,
            equity: equity,
            message: data.message,
            timestamp: data.timestamp
          };

          // Update Account - use cumulative totals from backend
          setAccount(prev => ({
            ...prev,
            balance: equity,
            equity: equity,
            totalProfit: totalPnl,      // Use backend's cumulative net P&L
            feesPaid: totalFees,        // Use backend's cumulative fees
            roi: ((equity - prev.initialBalance) / prev.initialBalance) * 100
          }));

          // Update Logs
          setLogs(prev => [strat, ...prev].slice(0, 50));

          // Update Asset Perf
          if (pnl !== 0) {
            setAssetPerf(prev => {
              const current = prev[strat.asset] || { pnl: 0, trades: 0 };
              return {
                ...prev,
                [strat.asset]: {
                  pnl: current.pnl + pnl,
                  trades: current.trades + 1
                }
              };
            });
          }
        }
      } catch (e) {
        console.error(e);
      }
    };

    return () => ws.close();
  }, []);

  const resetSimulation = () => {
    setPrices({ BTC: [], ETH: [], SOL: [] });
    setLogs([]);
    setAccount(DEFAULT_ACCOUNT);
  };

  return (
    <Dashboard
      prices={prices}
      logs={logs}
      account={account}
      assetPerf={assetPerf}
      metrics={metrics}
      resetSimulation={resetSimulation}
      selectedAsset={selectedAsset}
      setSelectedAsset={setSelectedAsset}
    />
  );
}

export default App;
