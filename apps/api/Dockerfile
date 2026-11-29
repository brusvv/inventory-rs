FROM rust:1.88-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.toml
COPY Cargo.lock Cargo.lock
COPY apps apps
COPY crates crates
COPY migrations migrations
RUN cargo build --locked --release -p inventory-api

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/inventory-api /usr/local/bin/inventory-api
ENV APP_HOST=0.0.0.0
ENV APP_PORT=8080
EXPOSE 8080
CMD ["inventory-api"]
