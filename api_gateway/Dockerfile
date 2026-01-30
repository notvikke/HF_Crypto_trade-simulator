# Build Stage
FROM rust:latest AS builder


WORKDIR /usr/src/app

COPY . .

# Build the specific package
RUN cargo build --release -p api_gateway

# Runtime Stage
FROM debian:bookworm-slim

# Install OpenSSL/CA certificates
RUN apt-get update && apt-get install -y libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /usr/src/app/target/release/api_gateway .

CMD ["./api_gateway"]
