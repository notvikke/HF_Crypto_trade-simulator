# Build Stage
FROM rust:latest AS builder


WORKDIR /usr/src/app

COPY . .

# Build the specific package
RUN cargo build --release -p strategy_engine

# Runtime Stage
FROM debian:bookworm-slim

WORKDIR /app

COPY --from=builder /usr/src/app/target/release/strategy_engine .

CMD ["./strategy_engine"]
