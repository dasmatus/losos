# Neon Functions and a bucket for the cache proxy

Two functions on the Neon project `losos-release-list`. Both are public and
read-only for everybody but Neon, and keep an answer in memory for ten minutes.

- `history`: a trigger calls it each day at 18:45 UTC. It reads the proxy's
  `/stats.json` and keeps the totals in `losos_ghcr_cache_days`. `GET /` shows
  what was found and missing between one day and the next, and the ratio.
- `releases`: reads the table `publish-system.yml` fills. `GET /` lists the
  releases with their sizes. `GET /v0.9.1` adds what changed since the release
  before it, and `?since=v0.8.0` compares it with another one.

Neon gives each function `DATABASE_URL`, so there is no secret to keep here.

The project also has a private bucket, `uploads`, for small files. The cache
proxy does not read it: its NARs are in the bucket of `losos-cache-nars`. On the
free plan each project may send 5 GB a month, and Postgres, the functions and
the bucket share that. Past it Neon suspends the database, and the release list
with it, so do not serve downloads from here.

`neon deploy` writes the bucket's address and keys to `.env.local`, which Git
ignores. A shell that already has `AWS_ACCESS_KEY_ID` set overrides that file.

```sh
bun test ./tests     # needs no install; nix/check-code.ts runs these too
bun --bun build.ts   # dist/<name>/index.mjs, zipped for Neon's API
neon deploy          # the functions, the trigger and the bucket, from neon.ts
```
