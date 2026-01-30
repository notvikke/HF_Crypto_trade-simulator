import { useRef, useEffect } from 'react';
import { ComposedChart, Area, Line, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer, ReferenceLine, AreaChart } from 'recharts';
import { Activity, Power, Cpu, ArrowUpRight, ArrowDownRight } from 'lucide-react';
import { cn } from '../utils';
import type { CandleData, StrategySignal } from '../types';

// --- Props Interface ---
interface DashboardProps {
    prices: Record<string, CandleData[]>;
    logs: StrategySignal[];
    account: {
        equity: number;
        roi: number;
        balance: number;
        totalProfit: number;
        feesPaid: number;
        initialBalance?: number;
    };
    assetPerf: Record<string, { pnl: number, trades: number }>;
    metrics: { latency: number };
    resetSimulation: () => void;
    selectedAsset: string;
    setSelectedAsset: (a: string) => void;
}

// --- Sub-Components ---
function Card({ children, className, title }: { children: React.ReactNode; className?: string; title?: string }) {
    return (
        <div className={cn("bg-slate-900 border border-slate-800 rounded-xl p-4 flex flex-col shadow-lg backdrop-blur-sm bg-opacity-90", className)}>
            {title && (
                <div className="flex justify-between items-center mb-3">
                    <h3 className="text-slate-400 text-[10px] font-bold uppercase tracking-widest">{title}</h3>
                </div>
            )}
            {children}
        </div>
    );
}

function StatRow({ label, value, valueClass }: { label: string; value: string; valueClass?: string }) {
    return (
        <div className="flex justify-between items-center py-1 border-b border-slate-800/50 last:border-0">
            <span className="text-slate-500 text-xs font-medium">{label}</span>
            <span className={cn("text-sm font-bold font-mono", valueClass || "text-slate-200")}>{value}</span>
        </div>
    );
}

// Helper to safely format numbers
function safeFixed(value: number | undefined | null, decimals: number = 2): string {
    if (value === undefined || value === null || isNaN(value)) return '0.00';
    return Number(value).toFixed(decimals);
}

function safeLocale(value: number | undefined | null): string {
    if (value === undefined || value === null || isNaN(value)) return '0';
    return Number(value).toLocaleString();
}

export default function Dashboard({ prices, logs, account, metrics, resetSimulation, selectedAsset, setSelectedAsset }: DashboardProps) {
    const logContainerRef = useRef<HTMLDivElement>(null);

    // Auto-scroll logs
    useEffect(() => {
        if (logContainerRef.current) {
            logContainerRef.current.scrollTop = 0;
        }
    }, [logs]);

    // Derived State for HUD
    const currentCandle = prices[selectedAsset]?.[prices[selectedAsset].length - 1];
    const currentRsi = currentCandle?.indicators?.rsi || 50;

    // RSI Coords
    const rsiColor = currentRsi < 30 ? "text-emerald-400" : currentRsi > 70 ? "text-rose-400" : "text-indigo-400";
    const rsiStatus = currentRsi < 30 ? "OVERSOLD" : currentRsi > 70 ? "OVERBOUGHT" : "NEUTRAL";

    return (
        <div className="h-screen w-full bg-[#020617] text-slate-200 font-sans p-3 md:p-5 overflow-hidden flex flex-col">

            {/* --- HUD HEADER --- */}
            <header className="flex justify-between items-center mb-4 shrink-0">
                <div className="flex items-center gap-3">
                    <div className="p-2 bg-indigo-600 rounded-lg shadow-indigo-500/20 shadow-lg relative overflow-hidden group">
                        <Activity className="text-white relative z-10" size={20} />
                        <div className="absolute inset-0 bg-white/20 translate-y-full group-hover:translate-y-0 transition-transform" />
                    </div>
                    <div>
                        <h1 className="text-xl font-bold text-white tracking-tight">Vantage Terminal</h1>
                        <div className="flex items-center gap-2 text-[10px] text-slate-500 font-medium font-mono uppercase">
                            <span className="w-1.5 h-1.5 rounded-full bg-emerald-500 animate-pulse"></span>
                            Live • 1s Candles
                        </div>
                    </div>
                </div>

                {/* Live Metrics HUD */}
                <div className="hidden md:flex items-center gap-6 px-6 py-2 bg-slate-900/80 rounded-full border border-slate-800 backdrop-blur-md">
                    {/* RSI Meter */}
                    <div className="flex items-center gap-3 border-r border-slate-800 pr-6">
                        <div className="text-right">
                            <div className={cn("text-lg font-black font-mono leading-none", rsiColor)}>
                                {currentRsi.toFixed(1)}
                            </div>
                            <div className="text-[9px] font-bold text-slate-500 tracking-wider">RSI (14)</div>
                        </div>
                        <div className={cn("px-2 py-0.5 rounded text-[10px] font-bold bg-slate-950 border border-slate-800", rsiColor)}>
                            {rsiStatus}
                        </div>
                    </div>

                    {/* Latency */}
                    <div className="flex items-center gap-2">
                        <Cpu size={14} className="text-slate-600" />
                        <div className="flex flex-col">
                            <span className="text-xs font-mono text-slate-300 font-bold">{metrics.latency.toFixed(0)}ms</span>
                            <span className="text-[9px] text-slate-600 uppercase">Latency</span>
                        </div>
                    </div>
                </div>

                {/* Actions */}
                <div className="flex items-center gap-3">
                    <button
                        onClick={resetSimulation}
                        className="flex items-center gap-2 bg-rose-500/10 hover:bg-rose-500/20 text-rose-500 px-3 py-1.5 rounded-lg border border-rose-500/50 transition-all cursor-pointer group"
                    >
                        <Power size={16} className="group-hover:scale-110 transition-transform" />
                        <span className="font-bold text-xs">RESET</span>
                    </button>
                </div>
            </header>

            {/* --- GRID LAYOUT --- */}
            <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 flex-1 min-h-0">

                {/* LEFT PANEL: stats & logs */}
                <div className="col-span-1 lg:col-span-3 flex flex-col gap-4 min-h-0">
                    <Card title="Account Equity" className="bg-gradient-to-br from-slate-900 to-slate-950">
                        <div className="mb-4">
                            <div className="text-4xl font-extrabold text-white tracking-tight mt-1">
                                ${safeLocale(account.equity)}
                            </div>
                            <div className={cn("text-sm font-bold mt-1 flex items-center gap-1", (account.roi || 0) >= 0 ? "text-emerald-400" : "text-rose-400")}>
                                {(account.roi || 0) >= 0 ? <ArrowUpRight size={14} /> : <ArrowDownRight size={14} />}
                                {safeFixed(account.roi)}% ROI
                            </div>
                        </div>
                        <div className="space-y-2">
                            <StatRow label="Balance" value={`$${safeLocale(account.balance)}`} />
                            <StatRow label="PnL (Realized)" value={`$${safeFixed(account.totalProfit)}`}
                                valueClass={(account.totalProfit || 0) >= 0 ? "text-emerald-400" : "text-rose-400"} />
                            <StatRow label="Fees" value={`$${safeFixed(account.feesPaid)}`} valueClass="text-slate-400" />
                        </div>
                    </Card>

                    <Card title="Signal Log" className="flex-1 overflow-hidden flex flex-col min-h-0">
                        <div className="flex-1 overflow-y-auto font-mono text-xs space-y-1 pr-1 custom-scrollbar" ref={logContainerRef}>
                            {logs.map((log, i: number) => (
                                <div key={i} className="flex gap-2 p-2 rounded hover:bg-slate-800/50 transition-colors border-b border-slate-800/30 last:border-0">
                                    <span className="text-slate-500 shrink-0">[{new Date(log.timestamp).toLocaleTimeString()}]</span>
                                    <span className={cn("font-bold", log.action.includes('BUY') ? "text-emerald-400" : log.action.includes('SELL') || log.action.includes('STOP') ? "text-rose-400" : "text-slate-300")}>
                                        {log.action}
                                    </span>
                                    <span className="text-slate-400 truncate">{log.message}</span>
                                </div>
                            ))}
                        </div>
                    </Card>
                </div>

                {/* RIGHT PANEL: Charts */}
                <div className="col-span-1 lg:col-span-9 flex flex-col gap-4 min-h-0">
                    {/* Asset Selector */}
                    <div className="flex gap-2">
                        {(['BTC', 'ETH', 'SOL']).map(asset => (
                            <button
                                key={asset}
                                onClick={() => setSelectedAsset(asset)}
                                className={cn(
                                    "px-4 py-1.5 rounded-md border font-bold text-xs transition-all flex items-center gap-2",
                                    selectedAsset === asset
                                        ? "bg-indigo-600 border-indigo-500 text-white shadow-lg shadow-indigo-900/50"
                                        : "bg-slate-900 border-slate-800 text-slate-400 hover:bg-slate-800"
                                )}
                            >
                                {asset}USDT
                            </button>
                        ))}
                    </div>

                    {/* --- SPLIT CHART --- */}
                    <div className="flex-1 flex flex-col gap-1 min-h-0 bg-[#0b0e14] rounded-xl border border-slate-800 p-1 relative">

                        {/* Coming Soon Overlay for ETH and SOL */}
                        {(selectedAsset === 'ETH' || selectedAsset === 'SOL') && (
                            <div className="absolute inset-0 z-20 flex flex-col items-center justify-center bg-[#0b0e14]/95 backdrop-blur-sm rounded-xl">
                                <div className="flex flex-col items-center gap-4">
                                    <div className="p-4 rounded-full bg-indigo-600/20 border border-indigo-500/30">
                                        <svg className="w-12 h-12 text-indigo-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M19.428 15.428a2 2 0 00-1.022-.547l-2.387-.477a6 6 0 00-3.86.517l-.318.158a6 6 0 01-3.86.517L6.05 15.21a2 2 0 00-1.806.547M8 4h8l-1 1v5.172a2 2 0 00.586 1.414l5 5c1.26 1.26.367 3.414-1.415 3.414H4.828c-1.782 0-2.674-2.154-1.414-3.414l5-5A2 2 0 009 10.172V5L8 4z" />
                                        </svg>
                                    </div>
                                    <div className="text-center">
                                        <h3 className="text-2xl font-bold text-white mb-2">{selectedAsset}USDT</h3>
                                        <p className="text-indigo-400 font-semibold text-lg">Coming Soon</p>
                                        <p className="text-slate-500 text-sm mt-2 max-w-xs">
                                            Multi-asset trading is in development.<br />
                                            Currently trading BTC only.
                                        </p>
                                    </div>
                                </div>
                            </div>
                        )}

                        {/* TOP: Price & BB */}
                        <div className="flex-[3] relative border-b border-slate-800/50 min-h-0 p-2">
                            <div className="absolute top-4 left-4 z-10 flex gap-2">
                                <span className="text-xs font-bold text-slate-200 bg-slate-900/80 px-2 py-1 rounded border border-slate-800">
                                    {selectedAsset} Price
                                </span>
                            </div>
                            <ResponsiveContainer width="100%" height="100%">
                                <ComposedChart data={prices[selectedAsset]}>
                                    <defs>
                                        <linearGradient id="colorPrice" x1="0" y1="0" x2="0" y2="1">
                                            <stop offset="5%" stopColor="#8b5cf6" stopOpacity={0.2} />
                                            <stop offset="95%" stopColor="#8b5cf6" stopOpacity={0} />
                                        </linearGradient>
                                    </defs>
                                    <CartesianGrid strokeDasharray="3 3" stroke="#1e293b" vertical={false} />
                                    <XAxis dataKey="time" hide />
                                    <YAxis domain={['auto', 'auto']} stroke="#475569" fontSize={11}
                                        tickFormatter={(val) => val.toFixed(1)} width={60}
                                        orientation="right" tickLine={false} axisLine={false} />
                                    <Tooltip
                                        contentStyle={{ backgroundColor: '#0f172a', border: '1px solid #1e293b', borderRadius: '6px' }}
                                        itemStyle={{ fontSize: '12px' }}
                                        labelStyle={{ color: '#94a3b8', fontSize: '11px', marginBottom: '4px' }}
                                    />

                                    {/* Bands */}
                                    <Area type="monotone" dataKey="indicators.upper" stroke="none" fill="#3b82f6" fillOpacity={0.05} />
                                    <Area type="monotone" dataKey="indicators.lower" stroke="none" fill="#3b82f6" fillOpacity={0.05} />

                                    <Line type="monotone" dataKey="indicators.upper" stroke="#3b82f6" strokeWidth={1} strokeDasharray="4 4" dot={false} isAnimationActive={false} />
                                    <Line type="monotone" dataKey="indicators.lower" stroke="#3b82f6" strokeWidth={1} strokeDasharray="4 4" dot={false} isAnimationActive={false} />

                                    {/* SMA */}
                                    <Line type="monotone" dataKey="indicators.sma" stroke="#fbbf24" strokeWidth={1.5} dot={false} isAnimationActive={false} />

                                    {/* Price */}
                                    <Area type="monotone" dataKey="price" stroke="#8b5cf6" strokeWidth={2} fill="url(#colorPrice)" isAnimationActive={false} />
                                </ComposedChart>
                            </ResponsiveContainer>
                        </div>

                        {/* BOTTOM: RSI */}
                        <div className="flex-[1] min-h-0 relative p-2">
                            <div className="absolute top-2 left-4 z-10">
                                <span className="text-[10px] font-bold text-slate-500">RSI(14)</span>
                            </div>
                            <ResponsiveContainer width="100%" height="100%">
                                <AreaChart data={prices[selectedAsset]}>
                                    <CartesianGrid strokeDasharray="3 3" stroke="#1e293b" vertical={false} />
                                    <XAxis dataKey="time" stroke="#475569" fontSize={10} tickLine={false} axisLine={false} minTickGap={30} />
                                    <YAxis domain={[0, 100]} ticks={[30, 50, 70]} stroke="#475569" fontSize={10}
                                        width={60} orientation="right" tickLine={false} axisLine={false} />
                                    <Tooltip content={<></>} cursor={{ stroke: '#475569', strokeWidth: 1 }} />

                                    <ReferenceLine y={70} stroke="#f43f5e" strokeDasharray="3 3" opacity={0.5} />
                                    <ReferenceLine y={30} stroke="#10b981" strokeDasharray="3 3" opacity={0.5} />

                                    <Area type="monotone" dataKey="indicators.rsi" stroke="#6366f1" strokeWidth={2} fill="#6366f1" fillOpacity={0.1} isAnimationActive={false} />
                                </AreaChart>
                            </ResponsiveContainer>
                        </div>

                    </div>
                </div>

            </div>
        </div>
    );
}
