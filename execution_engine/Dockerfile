# Build Stage
FROM rust:latest as builder

WORKDIR /usr/src/app

COPY . .

# Build the specific package
RUN cargo build --release -p execution_engine

# Runtime Stage
FROM debian:bookworm-slim

# Install OpenSSL/CA certificates
RUN apt-get update && apt-get install -y libssl-dev ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /usr/src/app/target/release/execution_engine .

CMD ["./execution_engine"]
