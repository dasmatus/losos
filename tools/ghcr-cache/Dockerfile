# GHCR-backed Nix cache proxy (tools/losos-ghcr-cache.py) for Render.
# The build context is the repository root (see render.yaml).
FROM python:3.14-slim

RUN apt-get update \
 && apt-get install -y --no-install-recommends aria2 \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --home-dir /tmp/losos-ghcr-cache cache \
 && mkdir -p /tmp/losos-ghcr-cache \
 && chown cache /tmp/losos-ghcr-cache

WORKDIR /app
COPY tools/losos-ghcr-cache.py tools/ghcr_pull.py ./

USER cache
ENV LOSOS_GHCR_CACHE_HOST=0.0.0.0 \
    LOSOS_GHCR_CACHE_DIR=/tmp/losos-ghcr-cache \
    LOSOS_GHCR_CACHE_KEEP_SECONDS=3600
# Render injects $PORT; the script reads LOSOS_GHCR_CACHE_PORT.
CMD ["sh", "-c", "exec env LOSOS_GHCR_CACHE_PORT=${PORT:-10000} python3 losos-ghcr-cache.py"]
