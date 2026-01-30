# 🚀 HF Crypto Trade Simulator

A high-frequency cryptocurrency trading simulator built with **Rust microservices architecture** and a real-time **React dashboard**. This project simulates algorithmic trading strategies on Binance Testnet with live market data.

![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![React](https://img.shields.io/badge/React-20232A?style=for-the-badge&logo=react&logoColor=61DAFB)
![Redis](https://img.shields.io/badge/Redis-DC382D?style=for-the-badge&logo=redis&logoColor=white)
![Docker](https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-007ACC?style=for-the-badge&logo=typescript&logoColor=white)

## ✨ Features

- **Real-time Market Data** – Streams live BTC/USDT trades from Binance Testnet WebSocket
- **Algorithmic Trading Strategy** – Bollinger Bands + RSI-based entry/exit signals
- **Live Dashboard** – Beautiful React UI with real-time charts and trade logs
- **Microservices Architecture** – Modular Rust services communicating via Redis Pub/Sub
- **Risk Management** – Stop-loss, take-profit, and position sizing controls
- **Performance Tracking** – Live P&L, equity curve, and per-asset performance metrics

## 🏗️ Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                           BINANCE TESTNET                                │
│                        wss://stream.testnet.binance.vision              │
└─────────────────────────────┬───────────────────────────────────────────┘
                              │ WebSocket
                              ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                     MARKET DATA AGGREGATOR (Rust)                        │
│              Connects to Binance, publishes trades to Redis             │
└─────────────────────────────┬───────────────────────────────────────────┘
                              │ Redis Pub/Sub
                              ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                        STRATEGY ENGINE (Rust)                            │
│         • Bollinger Bands (20-period, 2.5 std dev)                       │
│         • RSI (14-period)                                               │
│         • Entry: BB breakout + RSI confirmation                         │
│         • Exit: Take-profit (+0.3%) / Stop-loss (-0.5%) / Target        │
└─────────────────────────────┬───────────────────────────────────────────┘
                              │ Redis Pub/Sub
                              ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                        API GATEWAY (Rust)                                │
│              WebSocket server for frontend dashboard                     │
└─────────────────────────────┬───────────────────────────────────────────┘
                              │ WebSocket
                              ▼
┌─────────────────────────────────────────────────────────────────────────┐
│                      TRADE DASHBOARD (React + Vite)                      │
│         Real-time charts, trade logs, account metrics                    │
└─────────────────────────────────────────────────────────────────────────┘
```

## 📦 Project Structure

```
HF_Crypto_trade_bot/
├── market_data_aggregator/     # Rust service - Binance WebSocket client
├── strategy_engine/            # Rust service - Trading logic & indicators
├── execution_engine/           # Rust service - Order execution (simulation)
├── api_gateway/                # Rust service - WebSocket API for frontend
├── trade-dashboard/            # React + Vite frontend dashboard
├── timescaledb/                # Database setup scripts
├── vault/                      # HashiCorp Vault secrets management
├── k8s/                        # Kubernetes deployment configs
├── Cargo.toml                  # Rust workspace configuration
└── README.md
```

## 🛠️ Tech Stack

### Backend (Rust)
- **tokio** – Async runtime
- **tokio-tungstenite** – WebSocket client
- **redis** – Pub/Sub messaging
- **rust_decimal** – Precision decimal arithmetic
- **serde** – JSON serialization
- **anyhow** – Error handling

### Frontend (React)
- **React 19** + **TypeScript**
- **Vite** – Build tool
- **Recharts** – Real-time charts
- **Tailwind CSS** – Styling
- **Lucide React** – Icons

### Infrastructure
- **Redis** – Message broker (Pub/Sub)
- **TimescaleDB** – Time-series database
- **Docker** – Containerization
- **Kubernetes** – Orchestration
- **HashiCorp Vault** – Secrets management

## 🚀 Quick Start

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (1.70+)
- [Node.js](https://nodejs.org/) (18+)
- [Docker](https://www.docker.com/products/docker-desktop/)
- [Redis](https://redis.io/) (running locally or in Docker)

### 1. Clone the Repository

```bash
git clone https://github.com/notvikke/HF_Crypto_trade-simulator.git
cd HF_Crypto_trade-simulator
```

### 2. Environment Setup

Create a `.env` file in the project root:

```ini
BINANCE_TESTNET_API_KEY=your_api_key_here
BINANCE_TESTNET_SECRET_KEY=your_secret_key_here
```

### 3. Start Redis

```bash
docker run -d --name redis -p 6379:6379 redis:alpine
```

### 4. Run Backend Services

Open 3 terminals and run each service:

```bash
# Terminal 1 - Market Data
cargo run -p market_data_aggregator

# Terminal 2 - Strategy Engine
cargo run -p strategy_engine

# Terminal 3 - API Gateway
cargo run -p api_gateway
```

### 5. Run Dashboard

```bash
cd trade-dashboard
npm install
npm run dev
```

Open [http://localhost:5173](http://localhost:5173) in your browser.

## 📊 Trading Strategy

The strategy engine implements a **mean-reversion** approach using:

| Indicator | Configuration | Purpose |
|-----------|--------------|---------|
| **Bollinger Bands** | 20-period, 2.5σ | Volatility envelope |
| **RSI** | 14-period | Momentum confirmation |

### Entry Conditions

| Side | Condition |
|------|-----------|
| **Long** | Price < Lower BB AND RSI < 35 |
| **Short** | Price > Upper BB AND RSI > 65 |

### Exit Conditions

| Type | Condition |
|------|-----------|
| **Take Profit** | +0.3% from entry |
| **Stop Loss** | -0.5% from entry |
| **Target Exit** | Price crosses SMA + RSI confirmation + 30s hold |

### Risk Parameters

- **Trade Size**: $5,000 per position
- **Fee Rate**: 0.04% per trade
- **Min Hold Time**: 30 seconds
- **Cooldown**: 10 seconds after stop-loss

## 🐳 Docker Deployment

Build and run individual services:

```bash
# Build Market Data Aggregator
docker build -t market_data_aggregator -f market_data_aggregator/Dockerfile .
docker run --rm -it --network host market_data_aggregator

# Build API Gateway
docker build -t api_gateway -f api_gateway/Dockerfile .
docker run -p 8080:8080 api_gateway
```

## 🔐 Secrets Management (Vault)

Setup HashiCorp Vault on Minikube:

```bash
# Ensure Minikube is running
minikube start

# Run setup script
./vault/setup_vault.ps1
```

## 📈 Database (TimescaleDB)

Deploy TimescaleDB for storing historical data:

```bash
./timescaledb/setup_db.ps1
```

## 📝 License

This project is for educational and simulation purposes only. Not financial advice.

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📧 Contact

Created by [Vignesh](https://github.com/notvikke)
