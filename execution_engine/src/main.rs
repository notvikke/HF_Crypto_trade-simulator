use log::{info, error, warn};
use std::env;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};
use rust_decimal::Decimal;
use rust_decimal::prelude::*;
use rust_decimal_macros::dec;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

// --- Risk Engine ---
pub struct RiskEngine {
    max_daily_drawdown_percent: Decimal,
    max_risk_per_trade_percent: Decimal,
    current_daily_pnl: Decimal,
    initial_daily_equity: Decimal,
    kill_switch_active: Arc<AtomicBool>,
}

impl RiskEngine {
    pub fn new(initial_equity: Decimal) -> Self {
        RiskEngine {
            // Safety: Max 5% drawdown, Max 1% risk per trade
            max_daily_drawdown_percent: dec!(0.05),
            max_risk_per_trade_percent: dec!(0.01),
            current_daily_pnl: dec!(0.0),
            initial_daily_equity: initial_equity,
            kill_switch_active: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn check_safety(&self) -> bool {
        if self.kill_switch_active.load(Ordering::SeqCst) {
            error!("KILL SWITCH ACTIVE: Trading Halted.");
            return false;
        }

        // Calculate Drawdown
        // PnL / Initial Equity
        // If PnL is -500 on 10000, that is -0.05.
        // If -0.05 <= -0.05 (drawdown limit), TRIP.
        let drawdown = self.current_daily_pnl / self.initial_daily_equity;
        
        if drawdown <= -self.max_daily_drawdown_percent {
            error!("CRITICAL: Daily Drawdown Limit Hit ({:.2}%). ENGAGING KILL SWITCH.", drawdown * dec!(100));
            self.kill_switch_active.store(true, Ordering::SeqCst);
            return false;
        }

        true
    }

    pub fn calculate_position_size(&self, current_equity: Decimal) -> Decimal {
        // Dynamic Position Sizing: Risk 1% of CURRENT Equity
        // NOT All-In
        let risk_amount = current_equity * self.max_risk_per_trade_percent;
        info!("Risk Calculation: Equity=${:.2}, Risk%={:.2}%, PositionSize=${:.2}", 
            current_equity, self.max_risk_per_trade_percent * dec!(100), risk_amount);
        
        risk_amount
    }

    // Mock PnL update for simulation
    pub fn update_pnl(&mut self, pnl: Decimal) {
        self.current_daily_pnl += pnl;
        info!("Updated PnL: ${:.2}", self.current_daily_pnl);
    }
}

// --- Main Execution Loop ---
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    info!("Starting Execution Engine [PRODUCTION MODE]");
    info!("Modules: RiskEngine(ACTIVE), DecimalMath(ACTIVE), HostNetworking(PENDING)");

    let api_key = env::var("BINANCE_TESTNET_API_KEY").unwrap_or_default();
    let secret_key = env::var("BINANCE_TESTNET_SECRET_KEY").unwrap_or_default();

    if api_key.is_empty() {
        warn!("API Keys missing. Running in Simulation/Audit Mode.");
    }

    // SIMULATION: Production Audit
    let initial_equity = dec!(10000.00);
    let mut risk_engine = RiskEngine::new(initial_equity);
    let mut current_equity = initial_equity;

    info!("--- STARTING AUDIT SIMULATION ---");

    // 1. Safe Trade
    if risk_engine.check_safety() {
        let size = risk_engine.calculate_position_size(current_equity);
        info!("Executing Trade 1: Size ${:.2}", size);
        // Simulate Loss
        let pnl = size * dec!(-0.5); // 50% loss on the 1% position (small dent)
        risk_engine.update_pnl(pnl);
        current_equity += pnl;
    }

    // 2. Reckless Streak (Simulating massive drawdown to test Kill Switch)
    info!("--- SIMULATING MARKET CRASH ---");
    for i in 1..=10 {
        if !risk_engine.check_safety() {
            error!("Trade {} BLOCKED by Risk Engine.", i);
            break;
        }
        
        let size = risk_engine.calculate_position_size(current_equity);
        // Simulate Catastrophic Loss (e.g., Flash Crash)
        // Forcing a 200% loss on position (leveraged) to tank PnL fast for demo
        let pnl = dec!(-1000.0); 
        risk_engine.update_pnl(pnl);
        current_equity += pnl;
    }
    
    info!("--- AUDIT COMPLETE ---");
    info!("Final Equity: ${:.2}", current_equity);

    Ok(())
}

// Function to place order on Binance Testnet (Refactored for Decimal but unused in Audit Sim)
async fn _place_order(api_key: &str, secret_key: &str, symbol: &str, side: &str, qty: Decimal) -> anyhow::Result<()> {
    let client = reqwest::Client::new();
    let endpoint = "https://testnet.binance.vision/api/v3/order";
    
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
    let params = format!("symbol={}&side={}&type=MARKET&quantity={}&timestamp={}", symbol, side, qty, timestamp);
    
    let mut mac = Hmac::<Sha256>::new_from_slice(secret_key.as_bytes())?;
    mac.update(params.as_bytes());
    let signature = hex::encode(mac.finalize().into_bytes());
    
    let url = format!("{}?{}&signature={}", endpoint, params, signature);
    
    // In production, uncomment to send
    // let res = client.post(&url).header("X-MBX-APIKEY", api_key).send().await?;
    // info!("Order Response: {:?}", res.text().await?);
    
    Ok(())
}

