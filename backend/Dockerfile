
# Stage 1: Build Rust application
FROM rust:1-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY backend backend
COPY frontend frontend

RUN cargo build --release -p rustwatch-api

# Stage 2: Minimal Distroless runtime
FROM gcr.io/distroless/cc-debian13:nonroot

WORKDIR /app

COPY --from=builder /app/target/release/rustwatch-api /app/rustwatch-api
COPY --from=builder /app/backend/migrations /app/migrations

ENV BACKEND_HOST=0.0.0.0
ENV BACKEND_PORT=8080
ENV CHECK_INTERVAL_SECONDS=30

EXPOSE 8080

ENTRYPOINT ["/app/rustwatch-api"]

