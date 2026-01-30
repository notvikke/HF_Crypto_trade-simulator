# High-Frequency Crypto Trading Bot Cluster - Setup & Instructions

This document provides step-by-step instructions for setting up, building, and running the Market Data Aggregator service.

## 1. Prerequisites

Before you begin, ensure you have the following installed on your machine:

*   **Rust & Cargo**: Required to compile and run the application.
    *   [Install Rust](https://www.rust-lang.org/tools/install)
*   **Docker**: Required to build the container image.
    *   [Install Docker Desktop](https://www.docker.com/products/docker-desktop/)
*   **Minikube** (Optional for now, required later): For local Kubernetes.
*   **Helm** (Optional for now, required later): For package management.

## 2. Environment Configuration

Ensure you have a `.env` file in the root directory (`d:\HF_Crypto_trade_bot\.env`) with your Binance Testnet credentials.

**File:** `.env`
```ini
BINANCE_TESTNET_API_KEY=your_api_key_here
BINANCE_TESTNET_SECRET_KEY=your_secret_key_here
```
*(Note: These keys are currently not used by the Market Data Aggregator but will be needed for the Execution Engine)*.

## 3. Running Locally (Rust)

To run the Market Data Aggregator directly on your machine:

1.  Open a terminal in the project root (`d:\HF_Crypto_trade_bot`).
2.  Run the following command:

```powershell
cargo run -p market_data_aggregator
```

You should see logs indicating a connection to the Binance Testnet WebSocket and incoming trade data:
```
INFO  market_data_aggregator > Connecting to wss://stream.testnet.binance.vision:9443/ws/btcusdt@aggTrade
INFO  market_data_aggregator > Connected to Binance Testnet stream for btcusdt@aggTrade
INFO  market_data_aggregator > Trade: Symbol=BTCUSDT, Price=..., Qty=...
```

## 4. Building with Docker

To containerize the application:

1.  Navigate to the project root.
2.  Build the Docker image:

```powershell
docker build -t market_data_aggregator -f market_data_aggregator/Dockerfile .
```

3.  Run the Docker container:

```powershell
docker run --rm -it market_data_aggregator
```

## 5. Project Structure

*   `Cargo.toml` (Root): Defines the workspace.
*   `market_data_aggregator/`: Service that connects to WebSocket.
    *   `src/main.rs`: Main logic.
    *   `Dockerfile`: Multi-stage build instructions.

## 6. Next Steps (Planned)

*   **Database**: Setting up TimescaleDB.
*   **Kubernetes**: Deploying services to Minikube.

## 7. Secrets Management (Vault Setup)

To set up HashiCorp Vault on your local Minikube cluster:

1.  Ensure Minikube is running: `minikube start`
2.  Run the setup script:

```powershell
./vault/setup_vault.ps1
```

This script will:
*   Install Vault using Helm in Dev Mode.
*   Wait for it to become ready.
*   Read your `.env` file and store the API keys in Vault at `secret/binance`.

## 8. Database Setup (TimescaleDB)

To deploy the TimescaleDB instance:

```powershell
./timescaledb/setup_db.ps1
```

```powershell
./timescaledb/setup_db.ps1
```

This will install the database and output the superuser password.

## 9. Running the Demo

### Frontend Dashboard
The dashboard is currently using **mock data** to demonstrate the UI.

1.  Navigate to `trade-dashboard`:
    ```powershell
    cd trade-dashboard
    ```
2.  Start the development server:
    ```powershell
    npm run dev
    ```
3.  Open [http://localhost:5173](http://localhost:5173) in your browser.

### Backend Services
To run the backend services (which normally run in Kubernetes), you can build them with Docker:

```powershell
docker build -t api_gateway -f api_gateway/Dockerfile .
docker run -p 3000:3000 api_gateway
```

Once running, you can connect a WebSocket client to `ws://localhost:3000/ws`.



