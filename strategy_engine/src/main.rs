use log::{info, warn, error};
use rust_decimal::Decimal;
use rust_decimal::prelude::*;
use rust_decimal::dec;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use std::env;
use std::collections::VecDeque;
use futures_util::StreamExt;

// --- Data Structures ---

#[derive(Debug, Clone, Copy)]
struct Candle {
    open: Decimal,
    high: Decimal,
    low: Decimal,
    close: Decimal,
    volume: Decimal,
    timestamp: u64,
}

impl Candle {
    fn new(price: Decimal, timestamp: u64) -> Self {
        Candle {
            open: price,
            high: price,
            low: price,
            close: price,
            volume: dec!(0.0),
            timestamp,
        }
    }

    fn update(&mut self, price: Decimal, vol: Decimal) {
        self.close = price;
        self.high = self.high.max(price);
        self.low = self.low.min(price);
        self.volume += vol;
    }
}

struct CandleManager {
    current_candle: Option<Candle>,
    history: VecDeque<Candle>,
    window_size: usize,
    candle_interval_ms: u64,
}

impl CandleManager {
    fn new(window_size: usize) -> Self {
        CandleManager {
            current_candle: None,
            history: VecDeque::with_capacity(window_size),
            window_size,
            candle_interval_ms: 1000, // 1 second candles
        }
    }

    fn update(&mut self, price: Decimal, volume: Decimal, now_ms: u64) -> Option<Candle> {
        let candle_start = (now_ms / self.candle_interval_ms) * self.candle_interval_ms;

        match &mut self.current_candle {
            Some(c) if c.timestamp == candle_start => {
                c.update(price, volume);
                None
            }
            Some(c) => {
                let completed = *c;
                self.history.push_back(completed);
                if self.history.len() > self.window_size {
                    self.history.pop_front();
                }
                self.current_candle = Some(Candle::new(price, candle_start));
                Some(completed)
            }
            None => {
                self.current_candle = Some(Candle::new(price, candle_start));
                None
            }
        }
    }

    fn get_closes(&self) -> Vec<Decimal> {
        self.history.iter().map(|c| c.close).collect()
    }
}

// --- Indicators ---

struct BollingerBands {
    window: usize,
    std_dev: Decimal,
}

impl BollingerBands {
    fn new(window: usize, std_dev: Decimal) -> Self {
        BollingerBands { window, std_dev }
    }

    fn calculate(&self, prices: &[Decimal]) -> Option<(Decimal, Decimal, Decimal)> {
        if prices.len() < self.window {
            return None;
        }
        let slice = &prices[prices.len() - self.window..];
        let sum: Decimal = slice.iter().copied().sum();
        let mean = sum / Decimal::from(self.window);

        let variance: Decimal = slice.iter().map(|p| (*p - mean) * (*p - mean)).sum::<Decimal>()
            / Decimal::from(self.window);
        let std_dev_val = variance.sqrt().unwrap_or(dec!(0.0));

        let upper = mean + self.std_dev * std_dev_val;
        let lower = mean - self.std_dev * std_dev_val;
        Some((mean, upper, lower))
    }
}

struct RsiCalculator {
    window: usize,
}

impl RsiCalculator {
    fn new(window: usize) -> Self {
        RsiCalculator { window }
    }

    fn calculate(&self, prices: &[Decimal]) -> Option<Decimal> {
        if prices.len() < self.window + 1 {
            return None;
        }
        let slice = &prices[prices.len() - self.window - 1..];
        let mut gains = dec!(0.0);
        let mut losses = dec!(0.0);

        for i in 1..slice.len() {
            let change = slice[i] - slice[i - 1];
            if change > dec!(0.0) {
                gains += change;
            } else {
                losses += change.abs();
            }
        }

        let avg_gain = gains / Decimal::from(self.window);
        let avg_loss = losses / Decimal::from(self.window);

        if avg_loss == dec!(0.0) {
            return Some(dec!(100.0));
        }

        let rs = avg_gain / avg_loss;
        let rsi = dec!(100.0) - (dec!(100.0) / (dec!(1.0) + rs));
        Some(rsi)
    }
}


// --- Message Types ---

#[derive(Deserialize)]
struct TradeMessage {
    #[serde(rename = "type")]
    msg_type: String,
    symbol: String,
    price: String,
    qty: String,
    timestamp: u64,
}

#[derive(Serialize)]
struct TickUpdate {
    msg_type: String,
    asset: String,
    price: String,
    indicators: Indicators,
    timestamp: u64,
}

#[derive(Serialize)]
struct Indicators {
    sma: String,
    upper: String,
    lower: String,
    rsi: String,
}

#[derive(Serialize)]
struct StrategyUpdate {
    msg_type: String,
    asset: String,
    action: String,
    outcome: String,
    price: String,
    trade_size: String,
    pnl: String,
    fee: String,
    total_pnl: String,
    total_fees: String,
    equity: String,
    message: String,
    timestamp: u64,
}


#[derive(PartialEq, Clone)]
enum Position {
    Flat,
    Long { entry: Decimal, entry_time: u64 },
    Short { entry: Decimal, entry_time: u64 },
}

// --- Main ---

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    info!("Starting Strategy Engine v2.0 [IMPROVED]");
    
    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://redis/".to_string());
    let client = redis::Client::open(redis_url.clone())?;
    
    // Publisher connection
    let mut pub_con = client.get_multiplexed_async_connection().await?;
    info!("Connected to Redis (Publisher).");
    
    // Subscriber connection - use PubSub
    let mut pubsub_con = client.get_async_connection().await?;
    let mut pubsub = pubsub_con.into_pubsub();
    pubsub.subscribe("trade_events").await?;
    info!("Subscribed to trade_events channel.");

    // ==========================================
    // STRATEGY v2.0 CONFIG
    // ==========================================
    let initial_capital = dec!(10000.0);
    let mut capital = initial_capital;
    let trade_size = dec!(5000.0);
    let fee_rate = dec!(0.0004);      // 0.04% per trade
    
    // IMPROVED: Wider stops and take-profit targets
    let take_profit_pct = dec!(0.003);  // +0.3% take profit (3x fees)
    let stop_loss_pct = dec!(0.005);    // -0.5% stop loss (was 0.2%)
    let min_hold_ms: u64 = 30000;       // 30 second minimum hold
    
    // Entry thresholds
    let rsi_oversold = dec!(30.0);      // Long entry RSI
    let rsi_overbought = dec!(70.0);    // Short entry RSI
    
    // Exit thresholds (tighter - require confirmation)
    let rsi_long_exit = dec!(55.0);     // Exit long when RSI > 55 AND price >= SMA
    let rsi_short_exit = dec!(45.0);    // Exit short when RSI < 45 AND price <= SMA
    
    let mut manager = CandleManager::new(60);
    let bb = BollingerBands::new(20, dec!(2.5));
    let rsi_calc = RsiCalculator::new(14);
    
    // State
    let mut position = Position::Flat;
    let mut cooldown_until = 0u64;
    let mut prev_rsi: Option<Decimal> = None;  // For momentum confirmation
    
    // Cumulative tracking
    let mut total_realized_pnl = dec!(0.0);
    let mut total_fees_paid = dec!(0.0);
    
    let asset = "BTC";
    
    info!("Strategy v2.0 Config:");
    info!("  Take Profit: +{}%", take_profit_pct * dec!(100.0));
    info!("  Stop Loss: -{}%", stop_loss_pct * dec!(100.0));
    info!("  Min Hold: {}s", min_hold_ms / 1000);
    info!("Waiting for live trades...");

    // Process incoming messages using stream
    let mut stream = pubsub.on_message();
    
    while let Some(msg) = stream.next().await {
        let payload: String = match msg.get_payload() {
            Ok(p) => p,
            Err(e) => {
                error!("Failed to get payload: {}", e);
                continue;
            }
        };
        
        // Try to parse as TRADE message
        let trade: TradeMessage = match serde_json::from_str(&payload) {
            Ok(t) => t,
            Err(_) => continue,
        };
        
        if trade.msg_type != "TRADE" {
            continue;
        }
        
        let symbol = if trade.symbol.ends_with("USDT") {
            trade.symbol.trim_end_matches("USDT")
        } else {
            &trade.symbol
        };
        
        if symbol != asset {
            continue;
        }
        
        let price = match Decimal::from_str(&trade.price) {
            Ok(p) => p,
            Err(e) => {
                error!("Failed to parse price {}: {}", trade.price, e);
                continue;
            }
        };
        
        let volume = Decimal::from_str(&trade.qty).unwrap_or(dec!(0.0));
        let now = trade.timestamp;
        
        if let Some(candle) = manager.update(price, volume, now) {
            let closes = manager.get_closes();
            let bb_res = bb.calculate(&closes);
            let rsi_res = rsi_calc.calculate(&closes);

            // BROADCAST TICK
            if let (Some((sma, upper, lower)), Some(rsi)) = (bb_res, rsi_res) {
                 let tick = TickUpdate {
                     msg_type: "TICK".to_string(),
                     asset: asset.to_string(),
                     price: candle.close.round_dp(2).to_string(),
                     indicators: Indicators {
                         sma: sma.round_dp(2).to_string(),
                         upper: upper.round_dp(2).to_string(),
                         lower: lower.round_dp(2).to_string(),
                         rsi: rsi.round_dp(2).to_string(),
                     },
                     timestamp: now,
                 };
                 let json = serde_json::to_string(&tick)?;
                 let _: () = pub_con.publish("trade_events", json).await?;
                 
                 info!("[LIVE {}] ${:.2} | RSI: {:.1} | BB: {:.2}-{:.2}", 
                       asset, candle.close, rsi, lower, upper);
            }

            if let (Some((sma, upper, lower)), Some(rsi)) = (bb_res, rsi_res) {
                
                if now > cooldown_until {
                    
                    let mut action = "";
                    let mut this_pnl = dec!(0.0);
                    let mut this_fee = dec!(0.0);
                    let mut trade_done = false;

                    match position.clone() {
                        Position::Flat => {
                            // ==========================================
                            // ENTRY LOGIC v2.1 - Simplified but Smart
                            // ==========================================
                            // Removed strict momentum confirmation (was too restrictive)
                            // Using slightly widened RSI thresholds for more opportunities
                            
                            // LONG ENTRY: Price below lower BB + RSI oversold
                            // Widened RSI to 35 (from 30) for more opportunities
                            if candle.close < lower && rsi < dec!(35.0) {
                                position = Position::Long { entry: candle.close, entry_time: now };
                                this_fee = trade_size * fee_rate;
                                capital -= this_fee;
                                total_fees_paid += this_fee;
                                action = "BUY_ENTRY (Long)";
                                trade_done = true;
                                info!("📈 LONG ENTRY @ ${:.2} | RSI: {:.1}", candle.close, rsi);
                            }
                            // SHORT ENTRY: Price above upper BB + RSI overbought
                            // Widened RSI to 65 (from 70) for more opportunities
                            else if candle.close > upper && rsi > dec!(65.0) {
                                position = Position::Short { entry: candle.close, entry_time: now };
                                this_fee = trade_size * fee_rate;
                                capital -= this_fee;
                                total_fees_paid += this_fee;
                                action = "SELL_ENTRY (Short)";
                                trade_done = true;
                                info!("📉 SHORT ENTRY @ ${:.2} | RSI: {:.1}", candle.close, rsi);
                            }
                        },
                        
                        Position::Long { entry, entry_time } => {
                            // ==========================================
                            // LONG EXIT LOGIC v2.0
                            // ==========================================
                            
                            let hold_time = now.saturating_sub(entry_time);
                            let profit_pct = (candle.close - entry) / entry;
                            
                            let mut exit_reason = "";
                            let mut should_exit = false;
                            
                            // 1. TAKE PROFIT: +0.3%
                            if profit_pct >= take_profit_pct {
                                should_exit = true;
                                exit_reason = "TAKE_PROFIT (Long)";
                            }
                            // 2. STOP LOSS: -0.5%
                            else if profit_pct <= -stop_loss_pct {
                                should_exit = true;
                                exit_reason = "STOP_LOSS (Long)";
                                cooldown_until = now + 10000; // 10s cooldown after stop
                            }
                            // 3. TARGET EXIT: Price >= SMA AND RSI > 55 AND held > 30s
                            else if hold_time >= min_hold_ms && candle.close >= sma && rsi > rsi_long_exit {
                                should_exit = true;
                                exit_reason = "EXIT_LONG (Target)";
                            }
                            
                            if should_exit {
                                let diff = candle.close - entry;
                                let leverage_qty = trade_size / entry;
                                this_pnl = diff * leverage_qty;
                                this_fee = trade_size * fee_rate;
                                
                                capital += this_pnl - this_fee;
                                total_realized_pnl += this_pnl;
                                total_fees_paid += this_fee;
                                
                                position = Position::Flat;
                                action = exit_reason;
                                trade_done = true;
                                
                                let net = this_pnl - this_fee * dec!(2.0);
                                info!("{} {} @ ${:.2} | Net P&L: ${:.2} | Held: {}s", 
                                      if net >= dec!(0.0) { "✅" } else { "❌" },
                                      exit_reason, candle.close, net, hold_time / 1000);
                            }
                        },
                        
                        Position::Short { entry, entry_time } => {
                            // ==========================================
                            // SHORT EXIT LOGIC v2.0
                            // ==========================================
                            
                            let hold_time = now.saturating_sub(entry_time);
                            let profit_pct = (entry - candle.close) / entry;
                            
                            let mut exit_reason = "";
                            let mut should_exit = false;
                            
                            // 1. TAKE PROFIT: +0.3%
                            if profit_pct >= take_profit_pct {
                                should_exit = true;
                                exit_reason = "TAKE_PROFIT (Short)";
                            }
                            // 2. STOP LOSS: -0.5%
                            else if profit_pct <= -stop_loss_pct {
                                should_exit = true;
                                exit_reason = "STOP_LOSS (Short)";
                                cooldown_until = now + 10000;
                            }
                            // 3. TARGET EXIT: Price <= SMA AND RSI < 45 AND held > 30s
                            else if hold_time >= min_hold_ms && candle.close <= sma && rsi < rsi_short_exit {
                                should_exit = true;
                                exit_reason = "EXIT_SHORT (Target)";
                            }
                            
                            if should_exit {
                                let diff = entry - candle.close;
                                let leverage_qty = trade_size / entry;
                                this_pnl = diff * leverage_qty;
                                this_fee = trade_size * fee_rate;
                                
                                capital += this_pnl - this_fee;
                                total_realized_pnl += this_pnl;
                                total_fees_paid += this_fee;
                                
                                position = Position::Flat;
                                action = exit_reason;
                                trade_done = true;
                                
                                let net = this_pnl - this_fee * dec!(2.0);
                                info!("{} {} @ ${:.2} | Net P&L: ${:.2} | Held: {}s", 
                                      if net >= dec!(0.0) { "✅" } else { "❌" },
                                      exit_reason, candle.close, net, hold_time / 1000);
                            }
                        }
                    }

                    if trade_done {
                         let net_realized = total_realized_pnl - total_fees_paid;
                         
                         let message = if action.contains("ENTRY") {
                             format!("{} | Size: ${} @ ${}", action, trade_size.round_dp(0), candle.close.round_dp(2))
                         } else {
                             let net_this_trade = this_pnl - this_fee * dec!(2.0);
                             if net_this_trade >= dec!(0.0) {
                                 format!("{} | P&L: +${:.2} @ ${}", action, net_this_trade.round_dp(2), candle.close.round_dp(2))
                             } else {
                                 format!("{} | P&L: ${:.2} @ ${}", action, net_this_trade.round_dp(2), candle.close.round_dp(2))
                             }
                         };
                         
                         let strat = StrategyUpdate {
                            msg_type: "STRATEGY".to_string(),
                            asset: asset.to_string(),
                            action: action.to_string(),
                            outcome: if this_pnl > dec!(0.0) { "WIN".to_string() } else { "LOSS".to_string() },
                            price: candle.close.round_dp(2).to_string(),
                            trade_size: trade_size.round_dp(0).to_string(),
                            pnl: this_pnl.round_dp(2).to_string(),
                            fee: this_fee.round_dp(2).to_string(),
                            total_pnl: net_realized.round_dp(2).to_string(),
                            total_fees: total_fees_paid.round_dp(2).to_string(),
                            equity: capital.round_dp(2).to_string(),
                            message: message,
                            timestamp: now,
                        };
                        let json_strat = serde_json::to_string(&strat)?;
                        let _: () = pub_con.publish("trade_events", json_strat).await?;
                    }
                }
                
                // Track previous RSI for momentum confirmation
                prev_rsi = Some(rsi);
            }
        }
    }
    
    Ok(())
}
