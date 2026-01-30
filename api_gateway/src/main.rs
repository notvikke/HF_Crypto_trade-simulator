use axum::{
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    extract::State,
    response::IntoResponse,
    routing::get,
    Router,
};
use futures::{sink::SinkExt, stream::StreamExt};
use std::{net::SocketAddr, sync::Arc};
use log::{info, error};
use tower_http::cors::CorsLayer;
use tokio::sync::broadcast;

// Shared state to hold the broadcast channel
struct AppState {
    tx: broadcast::Sender<String>,
}

#[tokio::main]
async fn main() {
    env_logger::init();
    info!("Starting API Gateway...");

    // Create a broadcast channel for real-time updates
    let (tx, _rx) = broadcast::channel(100);
    let app_state = Arc::new(AppState { tx: tx.clone() });

    // Spawn Redis Subscriber Task
    let tx_clone = tx.clone();
    tokio::spawn(async move {
        let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_string());
        info!("Connecting Gateway to Redis: {}", redis_url);
        
        let client = redis::Client::open(redis_url).unwrap();
        let mut con = client.get_async_connection().await.unwrap();
        let mut pubsub = con.into_pubsub();
        
        pubsub.subscribe("trade_events").await.unwrap();
        info!("Subscribed to 'trade_events' channel");

        let mut stream = pubsub.on_message();
        while let Some(msg) = stream.next().await {
             if let Ok(payload) = msg.get_payload::<String>() {
                 // Broadcast to all connected WebSockets
                 info!("Broadcasting: {}", payload);
                 let _ = tx_clone.send(payload);
             }

        }
    });

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(app_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));

    info!("Listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn ws_handler(
    ws: WebSocketUpgrade,
    State(state): State<Arc<AppState>>,
) -> impl IntoResponse {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

async fn handle_socket(mut socket: WebSocket, state: Arc<AppState>) {
    info!("New WebSocket connection");
    
    let mut rx = state.tx.subscribe();

    loop {
        match rx.recv().await {
            Ok(msg) => {
                if socket.send(Message::Text(msg)).await.is_err() {
                    // info!("Client disconnected");
                    return;
                }
            }
            Err(e) => {
                error!("Broadcast receive error: {}", e);
                break;
            }
        }
    }
}

