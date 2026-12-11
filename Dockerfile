# syntax=docker/dockerfile:1

FROM rust:1-slim-bookworm AS builder

WORKDIR /app

# Cache dependency compilation separately from application sources
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src web \
    && echo "pub fn _placeholder() {}" > src/lib.rs \
    && echo "fn main() {}" > src/main.rs \
    && touch web/index.html web/styles.css web/app.js web/modules.js web/modules_business.js web/modules_verticals.js web/simulator.js web/doc_studio.js web/payments.js web/settings_rich.js web/logo.png \
    && cargo build --release --locked \
    && rm -rf src web

# Build actual application with embedded web UI
COPY src ./src
COPY web ./web
RUN touch src/lib.rs src/main.rs \
    && cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && groupadd --gid 10001 bizzy \
    && useradd --uid 10001 --gid 10001 --create-home --shell /usr/sbin/nologin bizzy \
    && mkdir -p /data \
    && chown -R bizzy:bizzy /data

COPY --from=builder /app/target/release/bizzy /usr/local/bin/bizzy

USER bizzy
WORKDIR /data

ENV BIZZY_HOST=0.0.0.0 \
    BIZZY_PORT=8080 \
    BIZZY_DB_PATH=/data/bizzy.db \
    RUST_LOG=bizzy=info,tower_http=info

VOLUME ["/data"]
EXPOSE 8080

HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
    CMD curl -fsS "http://127.0.0.1:${BIZZY_PORT}/api/health" || exit 1

ENTRYPOINT ["/usr/local/bin/bizzy"]
