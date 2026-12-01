FROM rust:1-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock* ./
COPY src ./src

RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --no-create-home app

WORKDIR /app

COPY --from=builder --chown=10001:10001 \
    /app/target/release/isentinel /app/isentinel

COPY --chown=10001:10001 config.toml /app/config.toml

USER 10001:10001

ENTRYPOINT ["/app/isentinel"]
