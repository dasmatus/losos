# The Nix cache proxy for Render: losos-ghcr-cache from losos-project/common,
# with LosOS's repository and stats page. Binds 0.0.0.0:$PORT (Render sets
# PORT) and writes nothing to disk. A new commit here deploys the proxy again
# and starts its totals at zero, so it moves apart from flake.lock's.

FROM rust:1-bookworm AS build
RUN cargo install --locked --root /out \
    --git https://github.com/losos-project/common --rev 4e869c304551c742fc5f7673eb09088f91427a60 losos-ghcr-cache

# The web UI's typeface, made the way nix/slop-sans/default.nix makes it.
FROM python:3.13-slim-bookworm AS font
WORKDIR /font
ADD --checksum=sha256:5f495d20ce53e69676b89c1aaca9e41cd68ac12ef28c388aebfe43002c5aeec4 \
    https://raw.githubusercontent.com/context-dot-dev/slopsans/5773ac559bea48bc2d12abc88c2ef1474c092f9d/dist/SlopSans.ttf ./
ADD --checksum=sha256:9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e \
    https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip ./
ADD --checksum=sha256:5dd548d31a85f756e01d63e00d7faf1e324103ed3e9102fcbbabf2cc2db6dd39 \
    https://raw.githubusercontent.com/context-dot-dev/slopsans/5773ac559bea48bc2d12abc88c2ef1474c092f9d/dist/OFL.txt fonts/slop-sans-3.1-OFL.txt
COPY nix/slop-sans/build.py ./
RUN pip install --no-cache-dir fonttools==4.69.1 brotli==1.2.1 \
 && python -m zipfile -e Inter-4.1.zip inter \
 && for weight in 400 500 600; do \
      python build.py SlopSans.ttf inter/InterVariable.ttf "$weight" "fonts/slop-sans-3.1-$weight.woff2" || exit 1; \
    done

# The stats page, built once here: the proxy only hands out its files.
FROM oven/bun:1.4.5 AS page
WORKDIR /src
COPY package.json bun.lock bunfig.toml ./
COPY admin-ui ./admin-ui
COPY handbook/package.json ./handbook/
COPY handbook/vendor ./handbook/vendor
COPY edge/contracts/wallet/package.json ./edge/contracts/wallet/
RUN bun install --frozen-lockfile --ignore-scripts --filter losos-admin-ui
COPY --from=font /font/fonts /fonts
WORKDIR admin-ui/app
RUN LOSOS_FONTS=/fonts bun run build:cache-stats --outdir /built/page

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --no-create-home cache
COPY --from=build /out/bin/losos-ghcr-cache /usr/local/bin/losos-ghcr-cache
COPY --from=page /built/page /usr/local/share/losos-ghcr-cache
USER cache
ENV LOSOS_GHCR_CACHE=ghcr.io/dasmatus/losos/nix-cache \
    LOSOS_GHCR_CACHE_HOST=0.0.0.0 \
    LOSOS_GHCR_CACHE_REDIRECT=1 \
    LOSOS_GHCR_CACHE_PAGE=/usr/local/share/losos-ghcr-cache
EXPOSE 10000
CMD ["sh", "-c", "exec env LOSOS_GHCR_CACHE_PORT=${PORT:-10000} /usr/local/bin/losos-ghcr-cache"]
