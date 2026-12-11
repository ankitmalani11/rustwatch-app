
FROM rust:1-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY backend backend
COPY frontend frontend

RUN cargo build --release -p rustwatch-api

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/rustwatch-api /app/rustwatch-api
COPY backend/migrations /app/migrations

ENV BACKEND_HOST=0.0.0.0
ENV BACKEND_PORT=8080
ENV CHECK_INTERVAL_SECONDS=30

EXPOSE 8080

CMD ["/app/rustwatch-api"]

