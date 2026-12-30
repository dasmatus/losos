# edge/vercel — the edge registrar as a Vercel Function

A demonstration host for the master-proxy control plane. It runs
`losos-registrar`'s own HTTP API — the same router, authentication, body cap
and load shedding the self-hosted edge runs — as one Vercel Function, keeps
the registry in a Postgres (Neon, from Vercel's marketplace), and adds a
status page an audience can watch. It is **not** a replacement for the edge VPS
(`nixosModules.edge`), and the self-hosted path is unchanged by it.

## What runs here, and what cannot

| Edge component | On the VPS (`modules/edge.nix`) | Here |
|---|---|---|
| `losos-registrar serve`: `/register`, `/heartbeat`, `/deregister`, `/health` | yes | **yes, unmodified** |
| Tenant whitelist + token check | `losos.edge.tenants` → `tenants.json` + `/var/secrets` files | the same files, written from `LOSOS_TENANTS` |
| Registry persistence | `registry.json` on disk | one `jsonb` row in a Neon Postgres, over TLS; memory only if none is configured |
| Reconciler (prune by TTL, Traefik routes, tunnel config file) | timer, every 15 s | runs once per request; the tunnel file is written to the function's scratch disk and `/status/traefik` shows the routes Traefik's HTTP provider would read |
| Tunnel server (`:2333`, QUIC with a TCP fallback) | yes | **no** — a Vercel Function cannot be a listener that holds long-lived connections |
| Traefik, per-tenant TLS, `*.publicDomain` routing | yes | **no** — nothing to forward to without the tunnel |
| Docker Swarm mesh control plane, `/cluster/join` | optional | **no** (`/cluster/join` → 503, as on a proxy-only edge) |
| Market (USDC and coins), `/market/*` | optional | **no** (`/market/*` → 503, as on an edge with the market off) |
| `/tunnel-pin` | yes | 404 (no tunnel to pin a certificate for) |
| `/identity`, `/identity/public-key`, `/identity/cert` | yes | 404 (no disk to keep an identity key on; this host is never official) |
| `/status`, `/status/traefik`, the page at `/` | — | **demo only**; the real edge has no public listing |

So the demo shows the **control plane**: an appliance (a VM, or any machine
running `losos-registrar announce`) authenticates with its token, is allotted
a tunnel port, heartbeats, reports whether it is idle, and disappears from the
registry when its heartbeats stop — and the page shows the exact Traefik
routes the edge would be serving for it. The data path (a browser
reaching the box's LosOS Cloud through `https://<hostname>`) needs the tunnel
and stays a self-hosted demonstration (`nix/tests/edge-vm.nix` is the automated
one).

## Privacy, stated plainly

This puts the registrar on a third party's platform and makes its registry
readable at `/status` by anyone who has the URL: appliance ids, the hostnames
the operator whitelisted, tunnel ports, last-seen ages and idle flags. The
tokens never leave the environment variables and the function's scratch disk,
are never written to the database, and are never shown by any route — but a
production edge deliberately exposes none of this, which is why this host is a
separate crate meant to be deleted after the demonstration.

## Deploy

1. In Vercel, **Add New → Project**, import this repository, and set
   **Root Directory** to `edge/vercel`. This is a new project: the two that
   already exist on the team, `losos-cache-proxy` (the Nix binary cache proxy
   at `proxy.losos.dasmat.us` that CI and the appliance pull from) and
   `losos-desktop-proxy`, are other services and are not touched by this. Keep *Include files outside the root
   directory in the build step* enabled: the crate depends on
   `../registrar` by path. Framework preset: *Other*. No build
   command — Vercel's Rust runtime finds `Cargo.toml` and builds the one
   `[[bin]]` under `api/`.
2. **Environment variables** (Settings → Environment Variables; mark the
   first one *Sensitive*):

   | Variable | Required | Meaning |
   |---|---|---|
   | `LOSOS_TENANTS` | yes | The whitelist, as JSON: `{"mattbox":{"hostname":"mattbox.losos.cfd","token":"<64 hex chars>"}}`. Same shape as `losos.edge.tenants`, with the token inline instead of a file. |
   | `LOSOS_HEARTBEAT_TTL` | no | Prune a box this long after its last heartbeat. Default `120s`. |
   | `LOSOS_PORT_RANGE` | no | Tunnel ports to allot from, `lo-hi`. Default `50000-50100`. |
   | `RUST_LOG` | no | e.g. `info` (default) or `losos=debug`. |

3. **Database** (recommended): Storage tab → *Create Database* → **Neon**
   (Serverless Postgres, free tier) → connect it to the project. The
   integration writes `DATABASE_URL` (and `POSTGRES_URL`; either is read, and
   `LOSOS_DATABASE_URL` overrides both) into the project, and the function
   finds it on the next deploy. Nothing else to set up: the function creates
   its one table, `losos_edge_registry`, on first use, and keeps the whole
   registry as one `jsonb` row under the key `LOSOS_STATE_KEY` (default
   `losos:edge:registry`). Pick the same region for the function and the
   database. The connection string must be `postgres://…`; `sslmode` is forced
   to `require` unless the string says otherwise, so the registry never crosses
   the internet unencrypted. Without a database the registry is kept in one
   function instance's memory: enough for a five-minute demo, but a cold start
   loses every box and two instances can hold different
   registries.
4. **Domain**: Settings → Domains → add the name this demo should answer on
   (the origin the box lets read its setup document,
   `losos.setup.finderOrigins`). A stock box does not connect to this host:
   `losos.proxy.registrarUrl` is unset, and discovery is mDNS. Set the option
   on a box that should use this demo. If that name is under `dasmat.us`, it
   uses third-party nameservers, so it needs a CNAME to `cname.vercel-dns.com`
   there; Vercel shows the exact record. (Not `proxy.losos.dasmat.us`: that one
   is the Nix cache proxy.) Until the domain resolves the deployment is
   reachable at its `https://<project>.vercel.app` URL, and the box needs
   `registrarUrl` and `finderOrigins` set to that instead.
5. Deploy. `https://losos-edge.dasmat.us/health` answers `ok`, `/` shows the
   page, `/status` the JSON.

Vercel deploys every push of every branch by default, and the free plan allows
100 deployments a day, which one afternoon of pull requests used up ("Resource
is limited - try again in 24 hours"). `ignoreCommand` in `vercel.json` runs in
this directory before each build and skips it when neither this crate nor
`../registrar` changed since the previous commit: exit 0 skips, exit 1 builds.
A pull request that touches only the appliance therefore makes no deployment
and no Vercel check.

The appliance token is the same value on both sides: whatever is in
`LOSOS_TENANTS` for an id must be the content of that box's
`losos.proxy.tokenFile`.

## Find my box (`/find`)

`public/find.html` is a second static page: a way for an owner to reach a new
box without typing its address. Chrome's **Local Network Access** permission
(Chrome 142+; Chromium 141 with `--enable-features=LocalNetworkAccessChecks`)
lets a page on a public HTTPS origin fetch from the local network after the
person allows it once, so the page asks `http://<name>.local/setup/state.json`
— the document the first-run wizard already publishes — with
`targetAddressSpace: 'local'`, and on an answer shows a link to the box. The
box has to allow this origin to read that document cross-origin:
`losos.setup.finderOrigins`, whose default is this host's address, and whose
nginx map `nix/tests/setup.nix` asserts. The lookup never goes through the
function; nothing about the owner's network reaches Vercel. Browsers without
the permission get the typed-address instructions.

To exercise it without a box: serve `public/` over HTTPS on an address Chrome
counts as public, start any server that answers `/setup/state.json` with
`Access-Control-Allow-Origin: <that origin>` on a private address, start
Chromium with `--host-resolver-rules="MAP mattbox.local <that address>"`, and
grant `local-network-access` for the origin over CDP (`Browser.setPermission`)
since a headless browser never shows the prompt. That is what produced the
screenshots on the PR.

## Point an appliance at it

On a box (or the demo VM), `losos.proxy.enable = true` with the matching
`applianceId`, `hostname` and `tokenFile`; `losos.proxy.registrarUrl`
already defaults to `https://losos-edge.dasmat.us`. The announce service registers and heartbeats; the tunnel
client finds no certificate to pin at `/tunnel-pin` and retries harmlessly. Or run the client alone from
any machine:

```sh
printf '%s' '<the 64-hex token>' > /tmp/demo.token
losos-registrar announce --registrar-url https://losos-edge.dasmat.us \
  --appliance-id mattbox --hostname mattbox.losos.cfd \
  --token-file /tmp/demo.token --heartbeat-interval 10s
```

Then open `https://losos-edge.dasmat.us/`: the box appears within a second, its
*last seen* resets on every heartbeat, and it is removed `LOSOS_HEARTBEAT_TTL`
after the client is stopped (the page reloads `/status` every five seconds;
pruning happens on whichever request comes next).

## Develop

```sh
cargo test            # drives the real router through the wrapper, on an in-memory store
cargo losos-rules --clippy --manifest-path edge/vercel/Cargo.toml --all-targets
cargo fmt --check
```

`devenv test` and CI run the same three for this crate alongside the other two.
The Postgres store has its own suite, `tests/postgres.rs`, gated on
`LOSOS_TEST_DATABASE_URL` so the tests still pass on a computer without a
database; CI's test job starts a Postgres service and sets it. Locally:

```sh
docker run -d --name losos-pg -e POSTGRES_USER=losos -e POSTGRES_PASSWORD=losos \
  -e POSTGRES_DB=losos -p 127.0.0.1:5433:5432 postgres:17-alpine
LOSOS_TEST_DATABASE_URL='postgres://losos:losos@127.0.0.1:5433/losos?sslmode=disable' \
  cargo test --test postgres
``` To run the function locally the way Vercel does, build it and start the
binary with the environment above; `vercel_runtime` listens on
`127.0.0.1:${VERCEL_DEV_PORT:-3000}` when there is no bridge:

```sh
LOSOS_TENANTS='{"mattbox":{"hostname":"mattbox.losos.cfd","token":"<64 hex>"}}' \
VERCEL_DEV_PORT=3000 cargo run --bin registrar
curl -s localhost:3000/health
```

The page in `public/` is served by Vercel, not by the function; locally, open
it behind any static server that proxies the other paths to the binary.

## How it is kept apart

`edge/registrar` gained two things for this host, both additive and used by
nothing on the VPS: `server::build` (the router and reconciler without the
listener and the timer, which `serve` now calls) and
`Registry::{export,import}` (a snapshot with ages instead of monotonic
instants, so the registry can be moved between processes). Everything
Vercel-specific — the bridge, the environment handling, the Postgres store, the
status routes and the page — is in this crate, which `nix build` does not build.
Removing the Vercel deployment later is deleting this directory.
