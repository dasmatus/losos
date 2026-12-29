# GHCR-backed Nix cache proxy (tools/ghcr-cache) for Render.
# Binds 0.0.0.0:$PORT (Render sets PORT); no persistent disk, so the
# cache is ephemeral and the service is stateless.

FROM rust:1-bookworm AS build
RUN apt-get update \
 && apt-get install -y --no-install-recommends pkg-config libsystemd-dev \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY . .
RUN cargo build --release -p losos-ghcr-cache --locked

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates libsystemd0 \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --home-dir /tmp/losos-ghcr-cache cache \
 && mkdir -p /tmp/losos-ghcr-cache \
 && chown cache /tmp/losos-ghcr-cache
COPY --from=build /src/target/release/losos-ghcr-cache /usr/local/bin/losos-ghcr-cache
USER cache
ENV LOSOS_GHCR_CACHE_HOST=0.0.0.0 \
    LOSOS_GHCR_CACHE_DIR=/tmp/losos-ghcr-cache
EXPOSE 10000
CMD ["sh", "-c", "exec env LOSOS_GHCR_CACHE_PORT=${PORT:-10000} /usr/local/bin/losos-ghcr-cache"]
