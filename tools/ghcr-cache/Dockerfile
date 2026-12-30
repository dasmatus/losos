# GHCR-backed Nix cache proxy (tools/ghcr-cache) for Render.
# Binds 0.0.0.0:$PORT (Render sets PORT) and writes nothing to disk.

FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p losos-ghcr-cache --locked

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --no-create-home cache
COPY --from=build /src/target/release/losos-ghcr-cache /usr/local/bin/losos-ghcr-cache
USER cache
ENV LOSOS_GHCR_CACHE_HOST=0.0.0.0 \
    LOSOS_GHCR_CACHE_REDIRECT=1
EXPOSE 10000
CMD ["sh", "-c", "exec env LOSOS_GHCR_CACHE_PORT=${PORT:-10000} /usr/local/bin/losos-ghcr-cache"]
