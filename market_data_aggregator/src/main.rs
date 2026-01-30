use futures_util::{StreamExt, SinkExt};
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use url::Url;
use serde::Deserialize;
use log::{info, error};
use std::env;
use redis::AsyncCommands;

#[derive(Debug, Deserialize, serde::Serialize)]
struct TradeEvent {
    #[serde(rename = "e")]
    event_type: String,
    #[serde(rename = "E")]
    event_time: u64,
    #[serde(rename = "s")]
    symbol: String,
    #[serde(rename = "p")]
    price: String,
    #[serde(rename = "q")]
    quantity: String,
    #[serde(rename = "m")]
    is_buyer_maker: bool,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();

    // 1. Connect to Redis (Assume localhost for now, or use docker network alias in prod)
    // When running in Docker, we might need 'redis' hostname if they are in same network
    // For now, let's try strict localhost or env var
    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_string());
    info!("Connecting to Redis at {}", redis_url);
    
    let client = redis::Client::open(redis_url)?;
    let mut con = client.get_multiplexed_async_connection().await?;
    info!("Connected to Redis");

    // 2. Connect to Binance
    let connect_addr = "wss://stream.testnet.binance.vision:9443/ws/btcusdt@aggTrade";
    let url = Url::parse(connect_addr)?;

    info!("Connecting to Binance: {}", url);

    let (ws_stream, _) = connect_async(url).await.expect("Failed to connect");
    info!("Connected to Binance Testnet stream for btcusdt@aggTrade");

    let (_, mut read) = ws_stream.split();

    while let Some(message) = read.next().await {
        match message {
            Ok(msg) => {
                if let Message::Text(text) = msg {
                    match serde_json::from_str::<TradeEvent>(&text) {
                        Ok(trade) => {
                            // Validate it works
                            // info!("Trade: {} @ {}", trade.symbol, trade.price);
                            
                            // 3. Publish to Redis 'trade_events' channel
                            // We construct a simple JSON payload for the frontend
                            let payload = serde_json::json!({
                                "type": "TRADE",
                                "symbol": trade.symbol,
                                "price": trade.price,
                                "qty": trade.quantity,
                                "buyerMaker": trade.is_buyer_maker,
                                "timestamp": trade.event_time
                            });
                            
                            if let Ok(json_str) = serde_json::to_string(&payload) {
                                let _: () = con.publish("trade_events", json_str).await.unwrap_or_else(|e| {
                                    error!("Redis Publish Error: {}", e);
                                });
                            }
                        }
                        Err(e) => {
                             error!("Failed to deserialize: {}", e);
                        }
                    }
                }
            }
            Err(e) => {
                error!("Error reading message: {}", e);
            }
        }
    }

    Ok(())
}

