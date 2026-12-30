# syntax=docker/dockerfile:1

FROM rust:1.101-slim-bookworm AS builder

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        libsqlite3-dev \
        pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY . .
RUN cargo build --release

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
        libsqlite3-0 \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/rezepte /usr/local/bin/rezepte
COPY --from=builder /app/src/static /app/src/static
COPY --chmod=755 scripts/healthcheck.sh /usr/local/bin/rezepte-healthcheck

ENV DATABASE_URL="sqlite:/data/recipes.db" \
    HOST="127.0.0.1" \
    PORT="8080" \
    RUST_LOG="info" \
    APP_BASE_PATH=""

EXPOSE 8080
VOLUME ["/data"]

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD ["/usr/local/bin/rezepte-healthcheck"]

CMD ["rezepte"]
