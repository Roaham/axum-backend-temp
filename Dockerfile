FROM rust:1.85-slim AS builder
WORKDIR /app

COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src && touch src/lib.rs && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src

COPY src ./src
RUN touch src/lib.rs src/main.rs && cargo build --release

FROM debian:bookworm-slim AS runtime
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home appuser
WORKDIR /app
COPY --from=builder /app/target/release/axum-backend-temp /usr/local/bin/axum-backend-temp
USER appuser

ENV HOST=0.0.0.0 PORT=3000 APP_ENV=production LOG_FORMAT=json
EXPOSE 3000
CMD ["axum-backend-temp"]
