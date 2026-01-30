export interface Indicators {
    sma: number;
    upper: number;
    lower: number;
    rsi: number;
}

export interface CandleData {
    time: string; // HH:MM:ss.SSS for Recharts XAxis
    timestamp: number; // Raw unix millis
    price: number;
    indicators: Indicators;
}

export interface StrategySignal {
    type: 'STRATEGY';
    asset: string;
    action: string; // "BUY_ENTRY", "EXIT_LONG", etc.
    outcome: string;
    price: number;
    pnl: number;
    fee: number;
    equity: number;
    message: string;
    timestamp: number;
}

export interface TickMessage {
    type: 'TICK';
    asset: string;
    price: string;
    indicators: {
        sma: string;
        upper: string;
        lower: string;
        rsi: string;
    };
    timestamp: number;
}
