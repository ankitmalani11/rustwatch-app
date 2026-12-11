
# Stage 1: Build Leptos frontend
FROM rust:1-bookworm AS builder

RUN cargo install --locked trunk
RUN rustup target add wasm32-unknown-unknown

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY backend backend
COPY frontend frontend

WORKDIR /app/frontend

RUN trunk build --release --dist dist

# Stage 2: Minimal Nginx runtime
FROM cgr.dev/chainguard/nginx:latest

COPY --from=builder /app/frontend/dist /usr/share/nginx/html
COPY frontend/nginx.conf /etc/nginx/conf.d/default.conf

EXPOSE 8080

