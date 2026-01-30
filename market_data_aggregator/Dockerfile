# Build Stage
FROM rust:latest AS builder


WORKDIR /usr/src/app

# Copy the entire workspace
COPY . .

# Build the specific package
RUN cargo build --release -p market_data_aggregator

# Runtime Stage
FROM debian:bookworm-slim

# Install OpenSSL (required for native-tls) and ca-certificates
RUN apt-get update && apt-get install -y libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /usr/src/app/target/release/market_data_aggregator .

CMD ["./market_data_aggregator"]
