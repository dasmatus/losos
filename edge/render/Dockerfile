# Render image for the edge gateway control plane: `losos-registrar serve`
# (edge/registrar), nothing else. The full edge (`modules/edge.nix`) also
# runs the tunnel server and Traefik next to it; neither has a shape on a
# Render web service, so this image is the registrar alone -- a box can
# register and heartbeat here, but traffic to its apps has no tunnel to
# ride. See edge/render/README.md.
#
# Build context is the repository root: the registrar path-depends on
# backend/access (`losos-access`), so both trees are copied. Render build:
#   docker build -f edge/render/Dockerfile .
FROM rust:1-bookworm AS build
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      cmake clang gcc perl pkg-config libssl-dev \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /src
COPY edge/registrar ./edge/registrar
COPY backend/access ./backend/access
RUN cargo build --release --locked \
      --manifest-path edge/registrar/Cargo.toml --bin losos-registrar \
 && cp edge/registrar/target/release/losos-registrar /losos-registrar

FROM debian:bookworm-slim
# Full python3, not python3-minimal: minimal omits stdlib modules the
# entrypoint imports (json) and dies at startup -- found by the first
# Render deploy, which built fine and exited 1 on `import json`. The
# binary itself is Rust on rustls webpki roots, no CA store needed beyond
# what slim ships.
RUN apt-get update \
 && apt-get install -y --no-install-recommends python3 ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --create-home --home-dir /var/lib/losos-edge losos
COPY --from=build /losos-registrar /usr/local/bin/losos-registrar
COPY edge/render/entrypoint.py /usr/local/bin/losos-edge-entrypoint.py
ENV LOSOS_STATE_DIR=/var/lib/losos-edge PYTHONUNBUFFERED=1
USER losos
# Render injects $PORT (default 10000) and routes 0.0.0.0:$PORT; EXPOSE is
# documentation for local `docker run`.
EXPOSE 10000
ENTRYPOINT ["python3", "/usr/local/bin/losos-edge-entrypoint.py"]
