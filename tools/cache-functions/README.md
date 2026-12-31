# Neon Functions for the cache proxy

Two functions on the Neon project `losos-release-list`. Both are public and
read-only for everybody but Neon, and keep an answer in memory for ten minutes.

- `history`: a trigger calls it each day at 18:45 UTC. It reads the proxy's
  `/stats.json` and keeps the totals in `losos_ghcr_cache_days`. `GET /` shows
  what was found and missing between one day and the next, and the ratio.
- `releases`: reads the table `publish-system.yml` fills. `GET /` lists the
  releases with their sizes. `GET /v0.9.1` adds what changed since the release
  before it, and `?since=v0.8.0` compares it with another one.

Neon gives each function `DATABASE_URL`, so there is no secret to keep here.

```sh
bun test ./tests     # needs no install; nix/check-code.ts runs these too
bun --bun build.ts   # dist/<name>/index.mjs, zipped for Neon's API
neon deploy          # both functions and the trigger, from neon.ts
```
