# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Context

`losos` is a stateless NixOS appliance for repurposed mini-PCs: tmpfs root,
encrypted `/persist` bind-mounted back by impermanence, LosOS Cloud for the
owner, spare disk and CPU lent to a mesh, no SSH and no shell. The owner
reaches it only through web UIs and one admin endpoint, so a bad nightly
upgrade has no one to notice it. Docs live in the handbook, `handbook/`,
published to losos.dasmat.us on push to `main` and served by every box at
`/handbook/`. Its In depth chapter (`handbook/docs/in-depth/architecture.md`)
and the developer notes kept out of it (`docs/development.md`,
`docs/ci-and-releases.md`) carry the long form of what this file compresses.

## Commands

```sh
devenv shell                 # or: direnv allow. Scripts: fmt, lint, lint-wasm,
                             # test-rust, test-tui, check-flake, check-eval, check-pins,
                             # build-pkgs, build-iso, vm-tests
devenv test                  # the gate. Everything but the VMs and the ISO
cargo test   --manifest-path backend/Cargo.toml
cargo losos-rules --clippy --manifest-path backend/Cargo.toml --all-targets
nix build .#losos-ctl .#losos-admin-ui
nix build .#nixosConfigurations.install.config.system.build.toplevel
nix build .#nixosConfigurations.iso.config.system.build.isoImage
nix build .#checks.x86_64-linux.losos-admin-daemon  # lososd: D-Bus, HTTP, token
nix build .#checks.x86_64-linux.losos-install       # installer, keyfile, BIOS
nix build .#checks.x86_64-linux.losos-tpm-unlock    # installer, swtpm unlock
nix build .#checks.x86_64-linux.losos-iso-install   # the real installer offline, then boot the disk
nix build .#checks.x86_64-linux.losos-network-unlock # --tang: TPM2 + Tang, recovery code
nix build .#checks.x86_64-linux.losos-identity      # LosOS Login (losos-login), sections
bun run dev | build | test:browser                  # in admin-ui/app
cargo test --manifest-path admin-ui/tui/Cargo.toml  # losos, the terminal client
```

Every Rust crate is a member of one Cargo workspace (`Cargo.toml` at the
root, one `Cargo.lock`, one vendored copy in `nix/rust-workspace.nix`;
`docs/decisions/0003-one-cargo-workspace.md`), and `[workspace.lints]`
forbids `unsafe_code`: `backend/` (lososd +
losos-ctl), `backend/state-core` and `backend/installer-core` (both `no_std`:
the rules behind the state, settings, options, disks, backups, recovery code,
mesh and configuration repository, and the installer's screens, unlock rules
and target file; `backend/src` re-exports them and does the I/O),
`backend/{apps,store,docker,windows,secure-chat}-core` (the rules of the apps,
the Store, the Swarm, the Windows shares and the encrypted chat bridge, `no_std`; lososd does
their I/O),
`backend/jobs` (run-once jobs on the Swarm, pure, shared by lososd and the
registrar), `backend/states` (the state and status words as one enum,
`no_std`, shared by lososd, `state-core`, Mesh CI, three of lososd's plugins and the registrar), `backend/access` (the terminal envelope, a path dependency of
lososd, the registrar and the client) over `backend/access-core` (its
`no_std` rules), `backend/machine` over `backend/machine-core`,
`backend/graph` (`losos-graph`, GraphQL over a service's routes), `backend/fields`
(`losos-fields`, the derive that writes the getters, setters and builder of a
struct, whose fields are private; its README lists them), `backend/edge-path` (lososd's edge
path rule, also read by LosOS Desktop's network machine), `backend/documents-core`
(the rules of calendars, contacts, apps, pins, picture settings
and profiles, `no_std`), `backend/password-rules-core` (the language of an
administrator's password rules on Rhai, `no_std`, also built for wasm32) with
`backend/editor-core` (what a code editor asks of a language), `backend/script-check-core` (the mistakes in a mini-app, with oxc), `backend/code-help-core`
(help while widgets, mini-apps and pages are written, in the links and tags of notes and wiki pages, and in the code blocks of documents, never in ordinary text; also built for wasm32), `backend/yaml-help-core` (the same for Mesh CI workflows, Compose files and cloud-init), `backend/settings-help-core` (the same for settings in Nix, JSON and `sh`, also built for wasm32), `backend/formula-help-core` (the same for the formulas of Sheets and papers), `backend/code-hints-core` (the files and crates a language server is given, `no_std`) and `backend/lsp-core` (the language server over them, run by `losos lsp`), `backend/{admission,agents,edge,
host,market,mcp,mesh,owner,wire}-core` (lososd's rules with no I/O, and `losos-mcp`'s in
`mcp-core`, `no_std`; `backend/src/` does the files, sockets and clocks around them), `backend/repair-core` (what a repair with OpenCode may send and change, `no_std`), `backend/{cloud,office,
workbook,search}-core` (the `no_std` rules of LosOS Cloud, Office, Sheets and
search, re-exported by `backend/src`; files, HTTP and SQLite stay there),
`backend/handbook-core` (which parts of the box's handbook belong to a
question, for Ask AI and LosOS Tag; `handbook/scripts/passages.ts` writes
the parts, `LOSOS_HANDBOOK_PASSAGES` names their folder) and
`backend/convert` (number conversions they share), `backend/hivemind`
and `backend/hivemind-server`, `backend/{chat,mail,ai}-core` (the no_std rules of
Chat, Mail, and the AI switches, Build with AI and LosOS Tag; `backend/src/` keeps
their sockets, files and clocks), `backend/visibility` (private, internal or public),
`backend/gateway-core` (the edge gateway's own administrators and
the people it keeps for its boxes, `no_std`, read by the registrar),
`backend/people-core` and `backend/sign-in-core`
(the people, group, section and LosOS Login rules, `no_std`), `backend/volumes`,
`backend/db` (the tables of the box's services on Turso's embedded engine,
`docs/decisions/0006-turso-and-rqlite.md`), `backend/plugins/*`
(lososd's WebAssembly plugins, their SDK and WIT, linted for the host and
wasm32), `backend/tear`, `edge/graph` (the edge's GraphQL schema), `edge/registrar/`, `edge/vercel/` (outside the
flake), `tools/speedrun/*`, the terminal client `admin-ui/tui`, Diagrams'
`admin-ui/lab/core` (built for wasm32), the Solana escrow program
`edge/contracts/solana` (`cargo build-sbf`, outside the flake), and the
LosOS app's Tauri 2 shell `admin-ui/app/src-tauri` (formatted, linted,
tested and built by `.github/workflows/native-app.yml`, whose runners carry
the WebKitGTK the devenv does not); `crates.json` lists which gates cover
each. The MDX renderer (`losos-mdx`) and the Sheets formula grammar
(`losos-sheets-core`) come from losos-project/common as git dependencies,
built to wasm by `nix/common-wasm.nix`. All of them must pass clippy with `-D warnings` and rustfmt; the git hooks
in `nix/hooks`, `lint` and CI each check it. `lint-wasm` and CI's
`clippy-wasm` also lint the Diagrams core for wasm32. `nix develop` is a toolchain-only shell for people without devenv.
The git hooks (`nix/hooks`, `docs/development.md`) replay CI's lanes for
the files a change touches: pre-commit runs rustfmt, clippy, the pins and
hashes and CI's whole eval job
(`check-flake`); pre-push adds `cargo test`, wasm32 clippy, the Playwright
check and the VM tests the change touches (TCG without KVM), logging each
check under `.git/losos-hooks/logs/`. devenv, `nix develop` and a Claude
Code session (`.claude/settings.json`) set `core.hooksPath`; elsewhere run
`bun nix/hooks/install.ts`. Never commit or push with `--no-verify` or
`LOSOS_HOOKS_SKIP` to get past a red check you caused; skip only a check
that is red on `main` too, and say which in the PR.
Inside the shell `bcd` and `rcd` cd into the two in-flake crates.
`admin-ui/design-system/react` has its own `bun run test`
and is never served or built by nix.
The JS packages (`admin-ui/app`, `handbook/`, the design system,
`edge/contracts/wallet`) are one Bun workspace: the root `package.json`,
one root `bun.lock`, `bunfig.toml`'s hoisted linker, and `bun install` at the
root. Their code uses no Node API: no `node:`
module, `process`, `Buffer` or `require`, but Bun's (`Bun.file`, `Bun.serve`,
`Bun.spawn`, `Bun.$`) and the web's. Every script runs on Bun's runtime
(`bun --bun`, `bunx --bun`). Only Bun and Cargo lint the repository: no
tsc, nixfmt, deadnix or statix; `tests/i18n.unit.ts` checks the message
catalogue the types used to.
Bun's own bundler builds the admin UI, and Vite is gone. `build.ts` runs
`Bun.build` over the pages, and `dev.ts` is `Bun.serve` with hot reloading
(the plugins are in `bundler.ts`, and `bunfig.toml` gives them to the dev
server). Only the handbook keeps another bundler, Docusaurus's. Nix installs the
workspace's `node_modules` once from the root `bun.lock` (`nix/bun-deps.nix`,
one hash, `installFor "<package>"`, the `nodeModules` passthru); `nix/tests/admin-ui.nix` fails on a
`node:` import. Playwright's API wants bytes only in its own Buffer shape
(`setInputFiles`, `route.fulfill`, a WebSocket route): hand it a file path
(`stash` in `tests/harness.ts`) or `wsBytes`.

## Layout

- The root is kept short so GitHub shows the README without a long scroll:
  `admin-ui/`, `backend/`, `edge/` (`registrar/`, `vercel/`, `contracts/`),
  `modules/`, `nix/` (packages, images, helpers, the VM tests
  in `nix/tests/`, `nix/keys/`, the LAN demo in `nix/demo/`), `handbook/`
  and `docs/` (developer notes, `docs/provisioning/` runbooks, the quickemu
  file in `docs/vm/`). Put new things inside one of them. `modules/` stays
  at the root: every box keeps its own `modules/install-target.nix` and
  `modules/overrides.nix` there (`config_repo::BoxFile`).
- `modules/autoprovision.nix` (`backend/src/autoprovision.rs`): the mesh's
  configuration — `losos.autoprovision.enable` keeps every local-mesh
  box's `modules/overrides.nix` in step through lososd's reconciler over a
  hivemind folder of paired boxes (`backend/src/mesh_folder.rs`, each box
  writes its own signed copy, `mesh_sign` gates a take).
- New PCs (`modules/edge-netboot.nix`, `modules/netboot-offer.nix`,
  `backend/gateway-core/src/installs/`, `edge/registrar/src/server/manage/installs/`,
  `backend/src/provision/`): while the switch on the edge's page is on, the
  registrar broadcasts a DISCOVER (UDP 4793) and each sharing box offers its
  `nixosConfigurations.netboot` image with its signed settings. dnsmasq on the
  edge answers PXE beside the network's own DHCP server and sends iPXE
  (`nix/netboot-loader.nix`); the PC loads a box's image, whose autorun is
  `losos-ctl provision`. Empty disks install with no press; a PC with anything
  on a disk waits for Accept, and nothing is written before that.
  `nix/demo/box-edge-box/netboot.nix` boots it.
- `flake.nix` builds two systems from one module set: `iso` (options, disko,
  installer) and `install` (everything). `specialArgs.self` lets
  `defaults.nix` wire `losos-ctl` and `losos-admin-ui` in.
- `nix/edge-installer/` (`.#losos-edge-iso`, released by
  `edge-installer.yml`): the box's medium carrying a finished edge gateway
  instead of cloning a box. `losos.installer.carriedSystem` names four
  toplevels (`{uefi,bios}-{tpm,keyfile}`) and a disk layout per number of
  drives; `losos-ctl install` picks by what the PC is
  (`installer-core`'s `Carried`) and points `/dev/losos-install/driveN` at
  the disks, since the layouts are built ahead. The gateway's root is the
  encrypted volume itself. `nix/tests/edge-installer.nix` boots the medium
  offline, then the disk.
- `modules/options.nix` declares every knob under `options.losos`;
  `defaults.nix` sets them. Modules read `config.losos.X`, never bare
  `config.X`.
- `impermanence.nix` + `disko.nix` + `boot.nix`: tmpfs root, LUKS ext4
  `/persist` formatted unattended from `/etc/keys/persist-keyfile`. The
  first two set losos-project/common's `losos.common.{disko,impermanence}`
  (flake input `common`, shared with LosOS Desktop) from `losos.*`. Unlock is
  TPM2 with no PCR binding by default; without a TPM the keyfile rides in the
  initrd on the ESP. With `losos.tpm.tang` (`--tang URL#THP`) the key is a
  Clevis JWE sealed to the TPM2 AND a Tang server instead
  (`network-unlock.nix`, initrd DHCP), and the recovery code is added as the
  console passphrase. The installer writes `modules/install-target.nix` (the
  box's drives, firmware mode, unlock mode) onto the box; it is not in the
  tree, and `flake.nix` imports the live copy from `/etc/nixos` on rebuilds.
  `nix/tests/iso-install.nix` (CI's `install` job, and pre-push on the same
  lane) runs that installer offline and boots the disk it wrote.
- `configuration.nix`: `notshared` (uid 1000, the owner's apps and LosOS Cloud name), `shared`
  (uid 1001, mesh storage) and `kindashared` (uid 1004, shared with local
  gateways only), each with its own group, `700` home and fscrypt domain
  (`fscrypt.nix` `mkDomain`), no passwords, `openssh` off. `losos.sharingLocally`
  opens `kindashared` and needs no edge, only a name of the box's own.
  `lososInternal.sideUser` (`shared` while in the mesh, else
  `kindashared`) is the account mail, Mesh CI and the knowledge bases run as;
  `sideLive` gates them. Chat and calls are not among them: they run on
  every box as `notshared` (`lososInternal.chatUser`).
- `docker/swarm-side.nix` (`lososInternal.swarmSide`) decides, for every
  module that starts them, whether hivemind and docker-mesh run:
  `losos.sharingLocally` turns both on. With an edge gateway on the LAN the
  gateway is the manager: `edge-open-swarm.nix` hands its worker token to
  boxes of its network (`POST /cluster/lan`), and `docker/gateway-join.sh`
  joins and follows a new address or Swarm. With none, lososd pairs the boxes
  up as managers (`docker/hive.rs`), once the join unit has written "none"
  to `/run/losos/swarm-gateway`. Turned off, `docker/swarm-leave.sh` drains
  and leaves, and the last manager's Swarm is set aside as `swarm.old`
  (`docker/swarm-aside.nix`) and comes back. `nix/tests/kindashared.nix` boots
  it with a gateway, `nix/tests/sharing-toggle.nix` without.
- Swarm networking (`docker/swarm-{net,link,unit}.nix`,
  `backend/plugins/swarmnet`): overlays, the routing mesh and service VIPs on
  rootless Docker. The daemons run `--firewall-backend=nftables`: Docker's
  default load balancer, IPVS, wants the box's own CAP_NET_ADMIN, and Docker
  publishes no port until it works. ESP does not cross pasta, so the data path is
  WireGuard (4790/udp), a device made on the host and moved into the mesh
  daemon's namespace; its address is `fd` + the SHA-256 of the public key, so
  a key fetched from 4790/tcp is checked against what Swarm gossips. The
  plugin finds the peers and `losos-swarm-net@mesh` sets them.
  `/var/lib/docker` is bind-mounted per daemon because libnetwork hard-codes
  it. `nix/tests/swarm-net.nix` boots three boxes. The mesh Swarm locks at
  rest: lososd (`docker/lock.rs`) turns autolock on, seals Docker's key as
  `swarm-unlock-key` and unlocks a restarted daemon; an edge does it in
  `modules/docker/edge-lock.nix`. `nix/tests/swarm-lock.nix` boots it.
- Published ports (`docker/ports.nix`, `backend/docker-ports`,
  `losos.docker.openPorts`): a managed Docker plugin in each account's Docker
  (`losos/ports`, its own AppArmor profile, runc even where krun is the
  default) reports the ports containers and Swarm services publish, and the
  root service `losos-docker-ports` fills the chain of that name in
  `nixos-fw`, LAN sources only. It opens a port only while that account's
  `docker-<account>` alone listens on it, so never believe the plugin
  without that check. The mesh's Docker is left out on a box that asks an
  edge for its Swarm, and stays out in that Swarm once the tunnel is off
  (`/var/lib/losos-edge-node`); an edge itself has the option off. `nix/tests/docker-ports.nix` boots it.
- `daemon.nix` + `backend/`: `lososd` is a root daemon owning
  `/var/lib/losos/state.json`, exporting one D-Bus method per subcommand
  (`org.losos1`, `/org/losos1`, `org.losos.Control1`) and a Bearer-authed
  JSON API on `127.0.0.1:8082`. Rebuilds are `systemd-run` units
  `losos-rebuild-<job>` watched by a thread. `losos-ctl` relays to it over
  D-Bus; `losos-ctl install` is local. Commands are written against the
  `Losos` trait (`io_backend` real, `fake` in memory); the installer's plan
  is data, so step order is unit-tested. Wire contract: `backend/schema.json`.
- `backend/plugins/` + `backend/src/plugin/`: lososd's work moves into
  WebAssembly components (Wasmtime). The host (`losos-plugin-host`), the
  contract (`wit/`) and the SDK (`losos-plugin`) are losos-project/common's
  git dependencies; `src/plugin/` keeps only where lososd loads from and
  `http.rs` its section checks (`plugin::Host`). Plugins are built for
  wasm32-unknown-unknown and wrapped by
  `wasm-tools component new` (`.#losos-plugins`). No WASI: every file,
  program, unit and HTTP call is a host import checked against the plugin's
  manifest. lososd loads them only from `losos.backend.plugins` in the
  read-only store and refuses to start on anything else. New lososd routes
  go in a plugin, each with its `sections.json` line; sign-in, sections and
  D-Bus stay in the host. The look, the pins and the statistics
  (`/api/statistics`, Traefik's metrics, a minute ring in its cache) are
  plugins so far;
  `nix/tests/plugins.nix` boots them with a browser that takes the PR's screenshots
  (`nix/tests/screens/`, reusable by any VM test).
- `backend/graph` (`losos-graph`) + `backend/graphql/` + `backend/src/graph.rs`:
  lososd's JSON API as GraphQL at `GET` and `POST /api/graphql`
  (`docs/graphql.md`, `docs/decisions/0005-graphql-over-the-routes.md`). The
  schema is hand-written SDL; each root field names its route with
  `@route(is: "GET /api/state")` and calls it over loopback with the caller's
  own headers, so sections, guests, mutes, AI-tool grants and the audit log
  are decided on the route alone: never check in a field. A new route needs a
  field, or a reason in `kept.json`, beside its `sections.json` and
  `agents.json` lines; `backend/src/graph/tests.rs` fails otherwise. Limits
  (32 calls, 4 at once, 4,000 fields, depth 16, 1,000,000 values in the
  answer) are in `schema.rs` and `allowance.rs`.
- `admin-ui/app`: React 19 + Tailwind SPA on real paths, bundled by Bun. Its `dist/`
  is the front nginx vhost's root (`try_files … /index.html`), `/api/*` is
  proxied to lososd. Palette in `src/styles/tokens.css`.
- `admin-ui/app/src/games/` + `components/play-while-waiting.tsx`: the
  long waits (a rebuild, the wizard's two, LosOS Login starting, an app
  installing) offer a random game of five on canvas, a lazy chunk that
  fetches nothing; turn-based only under reduced motion, and the end of
  the wait stops it. `nix/tests/wait-game.nix` plays it during a real
  claim wait and a real rebuild unit, and films it.
- `identity.nix` + `login.nix` (`losos.identity.enable`): sign-in is LosOS
  Login, the box's own `losos-login` (`backend/src/signon/`, unit
  `losos-login.service`, sessions, second factors and OAuth tokens in its own
  rqlite, `modules/login-rqlite.nix`: password and TLS always, HTTP on loopback) on `127.0.0.1:9091`, its page at
  `https://<host>/auth/` (https only), over the people file `/var/lib/losos-identity/users.yml` that
  lososd alone writes (`backend/src/people.rs`, argon2id). nginx asks it
  before every `/api/` request and passes `Remote-User`; a Bearer request
  (the spare key) skips it. `backend/sections.json`, read by
  `backend/src/sections.rs` and nginx, maps each route to a section
  (`losos-<section>` groups, `losos-admins`, `losos-viewers`); a missing
  route is admin only. The claim makes the first person an administrator
  and puts them in `losos-owner`. `nix/tests/identity.nix` boots it.
  An administrator's own password rules are a script in a language on Rhai
  (`backend/password-rules-core`, run by lososd and, built to WebAssembly, by
  the page; `handbook/docs/reference/password-rules.md`). They hold new
  passwords only and are saved with an example that keeps them. The rules of
  The Password Game are examples in it. `nix/tests/password-rules.nix` boots it.
  LosOS Cloud and LosOS Repos take the person from nginx in
  `X-Losos-Cloud-*` headers (`modules/app-sign-in.nix`: LosOS Cloud reads
  them in `backend/src/cloud/auth.rs`, LosOS Repos in
  `backend/src/forge/auth.rs`); the owner maps to `notshared`. nginx sets
  the headers on every request to either app, and each app believes them
  only on a Unix socket nginx alone opens (LosOS Repos's `127.0.0.1:3000`
  takes tokens and nothing else); drop either and anything on the box can
  name anyone. `nix/tests/app-sign-in.nix` boots LosOS Repos on the headers
  and `nix/tests/cloud.nix` LosOS Cloud.
- Terminal access (`docs/terminal-access.md`, `docs/edge-terminal.md`):
  `losos`, a Rust client in `admin-ui/tui` (clap derive, miette reports,
  tracing without time, ratatui) with the web UI's panes, catalogue and
  palette, read from `admin-ui/app` by its `build.rs`. It pins a box's
  self-signed certificate by SHA-256 at login. `.#losos-static` (musl) is
  on every tag's GitHub release (`cli-release.yml`), signed with the
  key whose public half is `admin-ui/tui/release-key.pem`
  (`docs/provisioning/release-key/`); `admin-ui/tui/install.ts` installs it. Each call is one OpenPGP
  message signed by a key seeded at install (`losos.access.gpgKeys`,
  installer-fixed, never added at runtime) and encrypted to the host's own
  key, carrying a personal access token from the Access tokens pane;
  `backend/access` opens and seals it. A token carries its owner, and
  lososd's `/api/access/call` replays the call against its own loopback API
  with the admin token as `X-Losos-As: <owner>`, never `/api/access` or
  `/api/setup`. An edge
  (`losos.edge.access.gpgKeys`, `edge/registrar/src/operator.rs`) answers
  four paths and seals secrets through `losos-seal-credential` under
  `systemd-run`; its tokens come from `provision token` behind the GitHub
  allowlist. The client keeps keys and tokens in the Secret Service through
  `secret-tool`, never a file; `losos ci setup` pushes a separate CI key with
  `gh`, never an edge-made key. `losos cloud setup` and `losos repos setup` mint an
  app password and a LosOS Repos token per computer with the owner's password
  (`backend/src/devices.rs`); `losos repos credential` is git's helper.
- Calls (`modules/calls.nix`, `losos.calls.enable`, wherever chat runs):
  `losos-calls` (`backend/src/calls/`, str0m, ICE-lite, VP8 and Opus) is an
  SFU as `notshared` on `/run/losos-calls/http.sock` (nginx's group only),
  `/calls/api/` behind LosOS Login with no spare-key bypass. nginx hands
  the SFU the signed-in person as `Remote-User` (`calls/person.rs`), the
  Matrix id `@<name>:<server>`. Calls are a MatrixRTC application of
  their own, `org.losos.call`, one slot per room (`org.losos.call#room`,
  `src/chat/rtc.ts`): `m.call` is LiveKit-only, and this one is str0m.
  A membership is a sticky `m.rtc.member` event (MSC4354)
  with a delayed leave (MSC4140), both of which only Synapse has; each
  publishes an `org.losos.sfu` transport, and the page always dials its own
  `/calls/api/ws`. The SFU also tells every page of a person's what rings
  them (`GET /calls/api/rings`, `calls/rings.rs`): away from `/chat/`,
  `src/calls/incoming.tsx` draws the card and answers in a frame of
  `/chat/answer.html`, and `chat/handover.ts` keeps one Matrix client per
  browser. The SFU
  owns the call id: `startCall` (`/calls/api/graphql`, `src/calls/calls.graphql`)
  hands back the room's live call (`created:false`), so two starts never split. Ringing is MSC4075
  (`org.matrix.msc4075.rtc.notification`, the SDK's receiving rules),
  decline MSC4310. New private rooms and DMs carry the open slot; in an
  older room an admin's first call opens it. A start also sends an `m.notice` with a
  `/chat/?join=` link for other Matrix apps, which LosOS Chat hides.
  MatrixRTC's own media keys are off: every frame is AES-GCM sealed by the
  browser's encoded transform (`admin-ui/app/src/calls/e2ee.ts`, worker
  `e2ee-worker.ts`), and its sender keys travel as MatrixRTC per-member
  keys (`io.element.call.encryption_keys` over Olm) to the devices the
  SFU lists in the call, since a membership can sync later than its sender
  joins. The legacy `org.losos.call` timeline event is kept for
  end markers and old history. In Chromium a worker held
  by an `RTCRtpScriptTransform` loses its own `postMessage` and timers, so
  stats go over a MessagePort from the frame path. `--address IP=OFFERED`
  offers a forwarded port's address; `nix/tests/calls.nix` reaches the SFU
  that way and reads its `--tap` (`lososInternal.callsTap`) to prove the
  box holds only ciphertext. Behind an edge (`losos.proxy.enable`) the SFU
  keeps one QUIC link to the edge's relay (`calls/relay.rs`,
  `edge/registrar/src/calls_relay.rs`) and opens no port. The screen is a
  third transceiver (`p<pid>-screen`); the black background is MediaPipe's
  selfie segmenter in the browser before the seal (`calls/background.ts`,
  files under `/chat/calls-ml/`, model from `LOSOS_SEGMENTER_MODEL`).
  Podcast mode composites on the host's canvas and sends WebM to
  `/calls/api/stream`, which ffmpeg passes to RTMP: the one plaintext path,
  marked public in the UI. LosOS in the call (`admin-ui/app/src/voice/`,
  `nix/voice.nix`, `nix/whisper-wasm.nix`, `losos.calls.agent.enable`): the
  box cannot hear an E2EE call, so the agent is a second `CallSession` of
  the page that added it (same user and device, `agent:true`; the SFU sends
  it audio only and does not count it as a person), its keys passed to the
  page's first session in memory (`voice/keys.ts`). Whisper (whisper.cpp
  built to WebAssembly) reads each member's stream, Kokoro (ONNX Runtime
  Web) speaks into its microphone, and a question goes to LosOS Tag as a
  `voice` ask (`POST /api/tag/ask`, polled at `GET /api/tag/asks/{id}`).
  The models are served by nginx at `/voice/`, not put in the UI package;
  `/chat/` is cross-origin isolated (COOP/COEP in `containers.nix`) for
  their threads, so nothing cross-origin may load there.
  `tests/voice-agent.browser.mjs` speaks a question through the real SFU
  and reads the answer back. A direct chat with an assistant
  (`@tag-<slug>`, `assistantOf` in `chat/calls.tsx`) is a call it joins by
  itself, as a `direct` persona: no name to say, its own Kokoro voice from
  the slug (`voiceFor`), a face drawn on a canvas as its camera
  (`voice/avatar.ts`), asks addressed to that assistant with `grounded` on;
  `tests/voice-assistant.browser.mjs` reads the face through the SFU. The
  voice changer is a worklet on the
  microphone before the seal (`calls/voice-changer.ts`,
  `public/voice-worklet/voice-changer.js`). Guests: only an official edge answers
  `POST /calls/guest-link`; the box serves `/calls/guest/` (built again on
  its own by `build.ts`) and `/calls/guest/ws` without LosOS Login,
  and the link's `#` secret, which no server sees, keys an ECDH pair per
  guest (`calls/guests.ts`). lososd runs `HTTP_WORKERS` (8) and a 120 s
  `client_request_timeout` because its handlers block; one worker per core
  and the 5 s default 408'd chat on a two-core box.
- LosOS Diagrams at `/diagrams/` (sidebar entry Diagrams; `/lab/` 301s
  there; internal names stay `lab`: the section, `/api/lab/*`, the crate,
  `src/lab/`): an infinite canvas in the admin SPA (`src/lab/app.tsx`, a
  lazy chunk; the route fills the window) over a Rust model in
  WebAssembly (`admin-ui/lab/core`, `losos-lab-core`, contract in its
  README; the admin CSP carries `'wasm-unsafe-eval'` for it). Files are
  JSON Canvas 1.0 `.canvas` with Advanced Canvas `styleAttributes`,
  unknown keys kept on save, so Obsidian opens them. Cards are text, notes,
  shapes, groups, links, Cloud files, devices (`losos.device`) and machines
  (`losos.machine` over `/api/vms`); the page is `stage/` (SVG drawing,
  gestures, snapping), `panels/` (tool bar, layers, properties), `ops/`
  (what a click does) and `live/` (the shared room). It opens and saves in
  LosOS Cloud with `ifMatch`, and Cloud opens `.canvas` in it
  (`src/cloud/open-diagrams.ts`). A diagram is edited together through the
  Yjs room every Cloud file has (`?share=` for a mesh share), with each
  person's cursor drawn with their profile picture (initials for a person
  on another box, which the CSP's `img-src` keeps out). No Python in
  Diagrams.
- `cloud.nix` + `backend/src/cloud/` (`losos-cloud`): LosOS Cloud, the
  owner's files, photos, calendars, contacts and boards, in the browser at
  `/cloud/` (`admin-ui/app/cloud/`) and to desktop and phone apps over the
  addresses they know (`/status.php`, `/remote.php/`, `/ocs/`,
  `/index.php/`). `cloud.db` (`losos-db`, the Turso engine; every process
  opens it through `cloud/tables.rs`, never as root) plus files under
  `/var/lib/losos-cloud/<login>/files`,
  a Unix socket only nginx opens.
  LosOS Cloud draws the admin SPA's own top bar, sidebar and palette
  (`components/app-shell.tsx`). It is a screen of the shell
  (`src/cloud/app.tsx`), so a link from another page loads nothing; a page
  load of `/cloud/` still gets a document of its own
  (`src/cloud/document.tsx`, `src/lib/site.tsx` for its links), since a
  tunnel reaches it and not the admin pages; `nix/tests/cloud-shell.nix` measures that frame on every page
  and copies 4.5 GiB in over WebDAV. Every auth_request location keeps
  `client_max_body_size 0`: nginx holds the request's length to the
  asking location's limit, and the server's 10m turned every upload over
  10 MB into a 500. `/cloud/api/graphql` (`backend/src/cloud/graph/`, schema in
  `backend/graphql-cloud/`): each field calls the service's own route in the
  process; from outside only `kept.json`'s routes answer. A new route needs a
  field or a line in `kept.json`; with neither it is a 404 from outside and
  no test says so. `/kb/api/graphql` (`backend/graphql-kb/`,
  open to signed-out readers) and `/office/api/graphql`
  (`backend/graphql-office/`) work the same way. VM tests ask through
  `nix/tests/graph/`.
- `containers.nix`, `cluster.nix`: there is no Kubernetes on a box. Apps run
  in rootless containers, and the mesh is Docker Swarm on the rootless
  daemons of `docker.nix` (`losos.cluster.enable`). nginx holds 80 and 443: `/cloud/`,
  `/repos/`, admin SPA on `/`. Traefik holds `losos.apps.ports` (modules/apps/).
- `volumes.nix` + `backend/volumes` (`losos-volumes`, its rules in
  `backend/volumes-core`): the Docker volume
  driver `losos` while the box is in a Swarm: a volume in 1 to 5 copies on
  mutually paired boxes, or boxes of one gateway, written by one box at a time. `losos-hivemind`
  (`backend/hivemind-server`, its rules in `backend/hivemind-server-core`) holds
  the copies (files on Turso) and answers for them on `/volume` of its LAN port;
  `losos-volumes` (root) is Docker's plugin and serves a mounted volume to the
  kernel over NBD. A flush returns only once a majority of the copies took it;
  a takeover needs promises from a majority and waits out a 30 s lease. The
  unit must keep the host's mount namespace: `ProtectSystem`, `PrivateTmp`
  and their like would hide every volume from Docker.
  `nix/tests/swarm-volumes.nix` cuts the power of two boxes in turn.
- The pool of one gateway (`docker/storage-pool.nix`,
  `edge/registrar/src/{pool,server/pool}.rs`, `hivemind-server/src/pool.rs`):
  every minute a box that shares gives its name, port and key to the gateway's
  `POST /cluster/pool` and gets the other boxes'. Such a box is not paired: it
  reaches `/volume` alone, never `/link`, and `volumes-core`'s `Guest`
  (`scope.rs`) files its copies under `pool.<box>.local.` and shows it nothing
  else. Only volumes with `Record.sealed` go there, and only between boxes
  whose `About.apart` says they keep to this. Never send an unsealed volume to
  a pooled box: on an open gateway any device of the LAN can be one.
- Apps in the pool (`modules/apps/pool.nix`, `pool/*.sh`, `losos.apps.pool`,
  `backend/volumes/src/sealing.rs`): with three sharing boxes in reach, each
  app and Store service of `notshared` keeps its folder on a `losos` volume of
  three copies, mounted over the old path. The app still runs only on its own
  box. Every volume of an account other than `mesh` is `Record.sealed`:
  dm-crypt here, keyed from the recovery code, so the peers hold ciphertext.
  `losos-app-pool home` brings the files back and must succeed before a system
  without the driver is switched to (`preSwitchChecks`) and before a restore
  replaces the recovery code: never drop either, or the files cannot be opened
  again. The box's own backups do not hold them. `nix/tests/app-pool.nix` boots
  three boxes.
- `git.nix` + `backend/src/forge/` (`losos-repos`, a second binary of the
  backend crate): LosOS Repos, the box's Git server.
  Smart HTTP (`git upload-pack`/`receive-pack --stateless-rpc`, protocol
  v2), repositories in `/var/lib/losos-repos/repositories/<owner>/<name>.git`,
  accounts and SHA-256-hashed scoped tokens in `git.db` (Turso's engine
  through `losos-db`; `sqlite3` finds it locked while the server runs). Beside each `.git`
  is a speedrun store, `<name>.speedrun` (`forge/store.rs`,
  `losos.repos.speedrun`, `tools/speedrun/README.md`): it is the truth and
  the `.git` an export of it with the same SHA-1s; git pushes are taken in
  by a `reference-transaction` hook, speedrun clients talk to
  `/<owner>/<name>/speedrun/{refs,upload,receive}`. Two listeners: the
  unix socket nginx reaches (headers trusted) and `127.0.0.1:3000`
  (tokens only; lososd uses the admin token in
  `/var/lib/losos-repos/admin-token` with `X-Losos-As`). Issues, PRs,
  comments, labels and attachments are in the same file. Pull requests
  are writable: compare, open, line comments in threads, reviews with a
  verdict, requested reviewers, merge (merge, squash, fast-forward) in a
  temporary worktree (`forge/pulls.rs`). The base branch's `CODEOWNERS`
  (`forge-core`'s `owners.rs`) names who is asked to review, and `Replaces
  #12` closes pull request 12 on merge only when its author or the code owner
  of every file in it wrote the words (`forge/pulls/replacing.rs`). Worktrees are marked by push
  options `worktree=` and `computer=` (`forge/worktrees.rs`). The pages
  are a fifth page of the admin UI (`admin-ui/app/git/`, `src/repos/`)
  at `/repos/`: nginx serves them, strips `/git` from `/repos/api/` and the
  smart-HTTP paths to the socket. A write with sign-in headers and no
  token is refused when `Sec-Fetch-Site`/`Origin` say another site sent
  it (`server::cross_site`). Its API is GraphQL at `/repos/api/graphql`, with
  a schema of its own in `backend/src/forge/graph/schema/`: a new route needs
  a field there or a reason in `forge/graph/kept.json`
  (`forge/graph/kept_tests.rs`). `nix/tests/repos.nix` boots it with a laptop.
  The service reaches no other site itself. A picture linked from one
  is read by the socket-activated `losos-repos-outside@`
  (`modules/repos-outside.nix`, `forge/outside.rs`), which reaches no address
  of the box or its networks. An import from another forge
  (`forge/importing/`, one file per site in `importing/work/`; what each
  site's answers mean is forge-core's `import`, `github` (also Forgejo and
  Gitea), `gitlab` and `bitbucket`) goes the same way, its code through
  `losos-repos-code@`. A person's or group's address lists all they have.
  `nix/tests/repos-outside.nix` boots both.
- Hints in Repos' diffs (`modules/mason.nix`, `backend/plugins/mason`,
  `admin-ui/app/src/{language-servers,repos/hints}/`): language servers that
  run in the reader's browser, never on the box. The plugin is a port of
  mason.nvim's registry: it reads the newest release of mason-registry, takes
  the servers with a browser build (`Server`: TypeScript, basedpyright) from
  npm, checks both sums, and keeps them with an `index.json` in
  `/var/lib/losos-mason/servers`, which nginx serves at
  `/language-servers/kept/`. rust-analyzer has no published browser build, so
  `nix/rust-analyzer-web` makes one, from nixpkgs' source and a patch. The page
  puts a server in `<iframe sandbox="allow-scripts">` under a policy with no
  network, and hands it the package and
  `GET /repos/api/v1/repos/{owner}/{repo}/sources/{commit}/{language}`
  (`forge/sources.rs`, which files is `backend/code-hints-core`).
  `nix/tests/language-servers.nix` boots it with the real servers.
- LosOS Wiki (`backend/src/forge/wiki.rs`, `admin-ui/app/src/{wikis,wiki}/`):
  a repository's wiki is `<name>.wiki.git` beside it (`names::repo` refuses
  `.wiki` names, adoption skips them). The repository's people read and write it;
  a save is a commit made with plumbing, refused with 409 over a page that
  changed meanwhile. `/wikis` in the admin SPA is the box's directory of
  wikis (spaces, LosOS Cloud's knowledge bases from `/kb/api/graphql`, the
  handbook) and the editor; `/wiki/<owner>/<name>/` is each space as a
  site, its own page of the admin UI under nginx's `/wiki/` location beside `/repos/`,
  not LAN-guarded. Pictures come from `…/wiki/raw/`, raster only.
  `nix/tests/wiki.nix` boots it.
- `modules/apps/` + `backend/apps-core` + `backend/src/{apps,compose}.rs`: the run-as
  user picks the account. Apps (a Compose file in the LosOS app format from
  `POST /api/apps/compose`, the box's own `losos.apps.builtin`) run on
  `notshared`'s rootless Docker as Swarm stacks, `app-<name>`, no other box
  needed; Helm and the chart search are gone, and a chart an older
  box installed is only removable. `losos-app-shape` (`apps-core`) puts
  every service on the host network without root, turns volumes into
  folders in that user's data domain and refuses privileges. Each one's
  Compose file is committed, as `notshared`, to that user's own Git repo
  `/var/lib/losos-podman/notshared/apps`, apart from `/etc/nixos`.
  `losos-app-<name>` transient units do the work through `losos-stack`
  (`modules/stacks.nix`): secrets and configs named by their hash, health
  checks, start-first only for a service with no port and no data, and back
  to the last working stack when an update fails. Each account's Docker is
  its own one-box Swarm on loopback (2471 to 2473). `losos-traefik` (its own
  user) holds `losos.apps.ports`, an entrypoint `port-<n>` each, LAN only
  through the `lan-only@file` ipAllowList (RFC 1918 minus 10.42/16), IPv4
  only (Go listens on both families, so the firewall resets IPv6 to the
  range; an IPv6 LAN address looks like anyone's). Routes
  are one file per app in `/var/lib/losos-apps/traefik/` (`app-<name>`; an
  app's own `traefik.*`/`losos.*` labels are dropped). No nginx forward, no
  reload. API and metrics on `127.0.0.1:8089`
  (`losos.apps.traefikPort`), the job waits on it. Settings › Statistics and
  the Overview's Statistics tile draw `src/statistics/` (shared with the
  edge's manage page). `nix/tests/apps.nix` boots it,
  `nix/tests/apps-update.nix` updates, breaks and rolls one back. The store's
  services are stacks too, `store-<id>` (`modules/store/`,
  `nix/tests/store-docker.nix`); its MCPs stay Podman quadlets.
  A Compose file is read, checked and saved through `apps::AppEditor` (an
  app) or `store::ServiceEditor` (a Store service, administrators only), and
  the page is `/apps/compose` (`src/apps/compose/`). A service's own file lies
  in `<store>/sources/<id>/source`; the sync writes the Store's version of it
  to `held/store-<id>/stores` (`modules/store/service-compose.sh`), and a file
  it refuses leaves the running one. `nix/tests/store-own-compose.nix` runs it
  for every listed service with no VM.
- `chat.nix` + `backend/src/chat.rs` + `admin-ui/app/src/chat/` (LosOS
  Chat, `/chat/`, its own page of the admin UI): Synapse (unit
  `losos-chat`, SQLite) as `notshared` in `/home/notshared/data/chat/synapse`
  (a box that ran Dendrite keeps its files beside it, unread), on by
  default with no edge, mesh or sharing (`lososInternal.chat`: only
  `losos.chat.enable`, LosOS Login and the admin pages gate it);
  `losos-chat-setup` moves a Synapse folder an older box kept in the
  `shared` or `kindashared` domain into the owner's once; off, nginx
  sends `/chat/` home and `/_matrix/` 404s. No Matrix passwords: lososd is an
  application service over every user and the only way in
  (`/api/chat/session`), and nginx asks `/internal/chat/authz` before every
  client and media request (LosOS Login cookie plus a token of that same
  person). Other Matrix apps (Element) sign in by single sign-on: Synapse's
  CAS server is lososd (`/api/chat/sso` behind LosOS Login makes a one-time
  ticket; Synapse checks it through nginx's loopback `losos.chat.ssoPort`,
  since lososd's port refuses Synapse's uid). A token alone passes authz
  only for a device that is not a page's (`LOSOS_CHAT_PAGE_DEVICES`). The application service's user namespace is not exclusive:
  Synapse leaves an exclusive one's users out of its directory. The client is matrix-js-sdk with its Rust
  crypto under the Lab's CSP arm. `nix/tests/chat.nix` boots it and drives
  two browsers (`chat-browser.ts`); its output holds the screenshots.
- `mail.nix` + `backend/src/mail.rs` (`losos.mail.*`): LosOS Mail. Stalwart
  as `shared`, mailboxes in `/home/shared/data/mail`, loopback HTTP only (no
  SMTP or IMAP listener), its own unit rather than nixpkgs' module because a
  tmpfiles line inside the locked fscrypt domain fails at boot. lososd is the
  only client, over JMAP as `<person>%losos` (master user) with a secret from
  `losos-mail-secret`. All of it, `/mail` (a screen of the SPA, inside its
  top bar and sidebar like every pane, `src/mail/`) and
  `/api/mail*` exist only while `lososInternal.mail.live` (the shared side,
  `lososInternal.sharedSide`: sharing on and `cluster.enable`);
  otherwise `/mail`, `/mail/` and the API answer 404 and `/api/me`'s `shared` omits
  `mail`, which hides the sidebar entry. Mail stays between people on the
  box (`local_only`). `nix/tests/mail.nix` boots it; `losos-mail-screens`
  is the same run with the real UI and Chromium, for screenshots.
- `search.nix` + `backend/src/textsearch/` (`losos-search`): text inside
  files for the palette. A timer pass keeps an index of the words in the
  owner's cloud files (`losos-db`, not Turso's own full-text index; blocks
  written once and merged, as FTS5 does) in `/var/lib/losos-search` as
  `losos-cloud` (only what changed is re-read);
  Git is `git grep` per query as `losos-repos`. Both answer
  on Accept=yes sockets under `/run/losos-search` that only root (lososd's
  `/api/{cloud,git}/text`) can open. `nix/tests/search.nix` boots it.
- `tag.nix` + `backend/src/tag.rs` + `backend/src/tag/queue.rs`
  (`losos.tag.*`, Settings › LosOS Tag): LosOS Tag, the assistant people
  tag in LosOS Chat. Every assistant is a real Matrix user
  (`@tag-<slug>:<serverName>`) lososd mints through its application
  service and an ordinary member of the rooms it is invited to: one sync
  loop per assistant (`http/tag_hear.rs`), as that user, since Synapse
  refuses `/sync` to the service's own. It leaves encrypted rooms, keeps
  the bodies in a 4,000-event ring, and each message that names it becomes
  an ask on the queue. `nix/tests/chat-bots.nix` boots it. The queue is the T3 Code fork's scheduler shape: a
  5 s cached `/proc/meminfo` probe (<10% available = pressure), pressure
  pauses suggestion-origin work and never drops it, the reaper sweeps
  done jobs on the normal or the compressed (60 s floor) threshold and
  logs why, and an answer's own `@handle` hands the turn to the next
  assistant (three handoffs, then the thread stops). Every ask runs one
  loop (`queue::turn`) on the box's own Ollama model, the one model
  every AI feature shares (`ai.model`, Qwen 3.5 0.8B by default, kept
  loaded), calling the box's tools natively for a few rounds; when the box
  cannot answer, the mesh's head (`tag.meshUrl`, OpenAI-compatible)
  answers the same prompt. User-defined confidentiality levels grade areas
  (cloud paths, repos, rooms, mailboxes, units); a tag reads an area only
  at or above its clearance, and `GET /api/search` is the unified search
  (cloud words + git grep + the person's JMAP + the ring), every hit
  graded. No-gos are a guard, not a prompt alone: no sudo/shell, no
  market or storage trades, nothing on disk in `notshared`'s
  directories. `losos-mcp` (`backend/src/bin/losos-mcp.rs`, its rules in
  `backend/mcp-core`) exposes the
  box's features as one stateless MCP server (JSON-RPC over stdio, each
  tool a field of `/api/graphql`, `LOSOS_MCP_TOKEN`); web search and browser
  actions go through native tool calling on the self-hosted Unsloth
  endpoint; queries stay local, nothing confidential leaves the box.
- `ci.nix` + `backend/src/ci/` (`losos-ci`, page at `/ci`): Mesh CI, the
  mesh's build service: the GitHub Actions workflows of LosOS Repos's
  repositories on push and Run workflow, only on a box that shares and is
  in a mesh. No `pull_request` runs and no commit statuses: checks are
  `speedrun check` in LosOS Repos. `losos-ci serve` (user `losos-ci`) plans runs
  and hands jobs to the edge's `/ci/*` queue; `losos-ci runner` (as
  `shared`) takes them and starts each job's containers through pm
  (`nix/pm.nix`, flake input `pm`, never patched) with Mesh CI's signed pm
  plugin (`backend/plugins/pm-ci`, `nix/ci-pm-plugin.nix`), which answers
  for `lci-*` containers alone. pm has no exec, so the job container runs
  an agent that takes steps through a shared folder. `uses:
  losos-project/pm` builds a signed recipe in pm's jail. `upload-artifact`
  keeps files on the run's own box (`ci/artifacts.rs`; a mesh job's go
  through the edge's `/ci/artifact/*`, held only until that box takes
  them), and `uses: losos/nix-build` builds a flake output with the Nix in
  the base image into one. `nix/tests/mesh-ci.nix` boots an edge and two
  boxes.
- `windows.nix` + `backend/src/windows.rs` + `backend/src/cloud/watch.rs`
  (`losos.cloud.windows.enable`, on by default): the box under Network in
  File Explorer (wsdd, LLMNR) and each person's LosOS Cloud files as
  `\\<box>\<name>` over Samba, SMB2 and up, LAN only; ksmbd stays
  blocked. NTLM needs the NT hash, so lososd makes one whenever a LosOS
  password passes through it in the clear (`People` add, set, check) and
  writes Samba's `smbpasswd`, shares and name map, and the
  `losos-win-<name>` accounts as userdb records on /run. Samba writes as
  `losos-cloud`; `losos-cloud serve --watch` scans what changed so ids and
  ETags follow. While on, `_smb._tcp` replaces the WebDAV mDNS entry so
  Finder and GNOME list the box once. `nix/tests/windows.nix` boots it.
- `hidden-services.nix` + `hidden-lib.nix` (`losos.hidden.{tor,i2p}.enable`)
  and `edge-hidden.nix` (`losos.edge.hidden.*`): Tor and I2P addresses.
  Each side writes a list of services; `losos-hidden-sync` turns it into a
  torrc fragment (`%include` of `/var/lib/losos-hidden/tor/`) and an i2pd
  tunnels file, reloads the daemon and collects the names into
  `/var/lib/losos-hidden/addresses.json`. The box's address lands on the
  front vhost's loopback listeners 8480 (http) and, through nginx's stream
  TLS on 8443, 8481 (taken as https by `$losos_proto`), never on port 80,
  where the manage vhost trusts loopback; the leaf certificate is signed
  by the box's own. An edge makes one address per box and routes it on
  Traefik's loopback entry points `losos-hidden`/`losos-hidden-tls` only
  (`edge/registrar/src/hidden.rs`), and the heartbeat's answer hands the
  names to the box (`edge.json`). LosOS Login takes both as cookie
  domains; `GET /api/hidden` is the `hidden` plugin.
  `nix/tests/hidden-services.nix` boots private Tor and I2P networks.
- `edge-exit.nix` + `edge/registrar/src/exit.rs` (`losos.edge.exit.*`,
  `handbook/docs/in-depth/edge-exit.md`): the edge as a VPN-like way out
  for tenants marked `exit`, LosOS Desktop's network machine among them.
  `POST /exit` enrols a WireGuard key and hands back an address on
  `losos-exit`; the registrar only writes `/var/lib/losos-exit/peers.json`
  and `losos-exit-sync` (root) sets the peers. The FORWARD chain lets out
  only public addresses, never peer to peer. With `onion.enable`,
  `losos-registrar exit-socks` (user `losos-exit`) answers SOCKS5 behind
  the edge's own onion with the enrolment's password, public destinations
  only, for a desktop in schizo mode.
- `admin-ui/themes/`: the SPA's `tokens.css` is shipped byte for byte as
  `losos-tokens.css` into LosOS Login's page; LosOS Cloud and LosOS Repos are
  part of the SPA's own build, so one colour change moves all of them.
  `default.nix` is the data every caller imports. Owners see LosOS Cloud and
  LosOS Repos.
- `credentials.nix` + `backend/src/credentials.rs` (`losos.credentials.entries`):
  every secret of the box (admin token, LosOS Login's keys, lososd's OIDC
  client secret, the mail master secret, the backup bucket's keys) is a
  systemd-creds file in `/etc/credstore.encrypted`, sealed to the TPM with no
  PCRs or to the host key, persisted, wiped on erase, and handed to its units
  by `LoadCredentialEncrypted=`. The boot unit `losos-credentials` makes the
  box's own values, adopts an older build's plaintext and deletes it, and
  sets aside a file that no longer opens. lososd lists them
  (`GET /api/credentials`, the Credentials pane, `losos credentials`) and
  makes new values for the rotatable ones; no value is ever in the API.
  `nix/tests/credentials.nix` boots it with and without a TPM.
- `hardening.nix` (install only): KSPP primitives, on by default, with
  AppArmor always on for the containers (`lososInternal.apparmor`; the old
  `losos.hardening.apparmor` is retired) and `malloc`, `nosmt`, `usbguard` opt-in.
  `modules/docker/apparmor.nix` holds the containers' profiles: rootless
  dockerd can apply none, so the host loads them and `docker/runtime.nix`, a
  front before runc and krun, names one in each container's config. Never
  name the runtime `runc`: that one is unconfined, `losos-runc` is not.
  `nix/tests/docker-apparmor.nix` boots it. The kernel half is
  losos-project/common's `hardening` module (flake input `common`, shared
  with LosOS Desktop); this file sets it from `losos.hardening.*` and keeps
  the appliance's own half. `nix/tests/hardening.nix` asserts both halves.
- `secure-boot.nix` (iso only): the medium's `EFI/BOOT/BOOTX64.EFI` is a
  signable UKI (ukify: kernel + initrd + cmdline) in place of GRUB, with
  the squashfs's SHA-256 on the signed cmdline and a stage-1 unit that
  checks it. `losos-sign-iso` (common's `tools/sign-iso`) signs the finished
  ISO in place via the El Torito EFI image; CI and the release job run it
  with the secret from the `secure-boot` environment (main and `v*` tags only),
  `nix/tests/secure-boot.nix` under OVMF with a throwaway key. The
  certificate is `nix/keys/secure-boot-db.pem`.
- `ventoy.nix` (iso only, imported by `secure-boot.nix`): the ISO as a file
  on a Ventoy stick. Ventoy cannot patch the initrd inside the UKI, so stage
  1 reads its `VentoyOsParam` EFI variable and puts a loop device on the ISO;
  under BIOS Ventoy's own hook still does it. Never add `/ventoy.dat` to the
  medium: it turns that hook off. The stick must look in use, or the
  installer may wipe it. `nix/tests/ventoy.nix` boots both.
- `branding.nix` (both systems) and `live-branding.nix` (iso only): LosOS
  and the release tag from `nix/version.nix` on the boot menus, the boot
  pictures (losos-project/common's `branding` module, drawn from the
  salmon), os-release, the console palette and banners. The installed box keeps `ID=nixos`. Nobody bumps the
  file: `version.yml` opens a `bot/version-<tag>` pull request that moves it
  to the newest tag, and the jobs that build a release stamp the tag over it
  first (`.github/actions/stamp-release`). Every crate has the same version
  (`version.workspace = true`; `nix/check-crates.ts` holds it), so a new crate
  names none of its own.
- `splash.nix` (both systems, `losos.splash.enable`): Plymouth with the
  LosOS theme in `modules/splash/losos.script`. `console.nix` sends it the
  tty1 rows (`plymouth update --status=losos:…`) and keeps drawing the text
  banner underneath; plymouth-quit is out of multi-user.target, so the
  splash is the box's screen after boot. `nix/tests/console.nix` asserts it.
  On the ISO the installer is a tty1 service (`installer.nix`), not a
  login shell, and runs under the splash. `installer-core` builds the
  panel's rows, keys come from `plymouth watch-keystroke` (Plymouth holds
  the keyboard), and a getty's hangup on tty1 would pull the terminal from
  under it. `nix/tests/installer-screen.nix` asserts both modes.
- `startup-sound.nix` (install only, `losos.startupSound.enable`): the end
  of the launch film's score, synthesised at build time by
  losos-project/common (`losos.common.branding.sound`, no recording in
  either tree), played on
  every ALSA output once `losos-console` is up. A reboot leaves a marker so
  the nightly reboots stay quiet.
- `builder.nix` + `backend/src/builder.rs` + `backend/ai-core/src/builder/`
  (the rules, `no_std`) (install only, `losos.builder.enable`): Build with AI, for widgets and for the owner's
  own apps. Ollama on `127.0.0.1:11434` serves `losos.builder.model`
  (qwen2.5-coder:1.5b, sized for a 4 GiB two-core box, pulled once by
  `ollama-model-loader` into `/var/lib`); lososd streams one build at a
  time from `/api/chat`, parses the answer (a fenced block plus `Name:` and
  `Summary:` lines) and runs the loop: write, check (`jsx::check`, the
  widget checks, an example from the prompt sent back), try, fix, up to
  three fixes for an app and one for a widget, keeping the best answer.
  The try runs in the owner's browser: the build sets `trial`, the page's
  app frame fills every field, presses the first button and posts what was
  kept to `/api/builder/builds/{id}/tried`; with no page within
  `LOSOS_BUILDER_TRY_SECS` the step is skipped. The box drives the loop on
  purpose: the 1.5B model cannot call tools. The prompts are chat turns with
  examples: `backend/ai-core/src/builder/{widget,app}-prompt.md`. No edge,
  no key, no charge.
- `repair.nix` + `backend/repair-core` + `backend/src/repair/`
  (`losos.repair.*`, off by default, needs `losos.ai.disable` off too):
  OpenCode's hosted models find out why an app or a Store service does not
  start. This is the one AI feature that leaves the box, so what it may do is
  code, not a prompt: every image is first proven public by asking its
  registry as a stranger (`probe.rs`; a registry off the list, or no clear
  answer, is private), names and values are veiled (`veil.rs`), the log is
  redacted, and an answer is a list of typed changes checked in `guard.rs`.
  A change that does not help is taken back, also after a restart
  (`repair-undo.json`). No switch may let a private image through. OpenCode
  runs in `losos-repair.service`: rootful podman over a read-only root file
  system from the store with no shell, uid 8010, an nft table that leaves it
  https to public IPv4 addresses. It is told nothing of the box; lososd hands
  it a prompt on stdin and reads its output. `nix/tests/repair.nix` boots it
  against stand-ins for the models and the registries.
- Your apps (`backend/src/{user_apps,jsx}.rs`, `admin-ui/app/src/apps/`,
  `src/app-frame/`): an app is one React component in JSX that lososd
  parses, checks for names that do not exist and compiles with oxc, then
  keeps in `user-apps.json` with its data under `user-apps/<id>.json`.
  It runs only in the browser, in `<iframe sandbox="allow-scripts
  allow-forms" src="/app-frame/">` under nginx's `/app-frame/` CSP arm,
  with the runtime (React, the 16 LosOS components, `useCollection`,
  `useStored`, `losos`) as one classic script; data goes through
  postMessage to `/api/user-apps/<id>/data`. No app code runs on the box.
- `inference-lend.nix` (box, `losos.inference.lend.*`) + `edge-inference.nix`
  (edge, `losos.edge.inference.*`) + `edge/registrar/src/{inference,meter}.rs`
  + `market/taps.rs`: AI models split across boxes. A lending box runs
  `ggml-rpc-server -d CPU` (the default device is BLAS, which crashes) as
  `shared` on loopback, reached only by root through a second tunnel
  service `<id>:llm`. The registrar groups lenders until a model fits and
  runs one `losos-llm-head@<group>` llama-server per group; it counts the
  tokens itself and bills them through escrow taps (a USDC balance per
  buyer, one rate-capped tap per seller, a one-hour head start, a 48 h
  withdrawal notice). The Market pane is `ai-models.tsx`.
  `nix/tests/inference-lend.nix` and `inference-payg.nix` boot it.
- `updates.nix`: `system.autoUpgrade` at 03:00 from `losos.upgradeFlakeUri`
  (default `git+file:///etc/nixos#install`, set a `github:` URI to really
  upgrade), `nix.gc` at 04:30 with `--delete-older-than 14d`, five boot
  generations, unconditional reboot at 00:07. All but the reboot go through
  losos-project/common's `losos.common.updates`. `nix/tests/invariants.nix`
  pins these at eval time.
- Release channels (`losos.updates.channel`, `channels.yml`,
  `.github/scripts/channels.py`): boxes follow `channel/weekly`
  unless the owner picks `channel/daily`, `channel/monthly` or `main`. A cut takes the newest main whose `ci` passed with
  `publish-switches`, as a fast-forward or a merge commit with main's tree; a
  merged PR labelled `hotfix` is cherry-picked onto each channel as
  `hotfix/<channel>/<n>`, CI is dispatched there, and the channel
  fast-forwards when it passes. All through the API, never a force push.
  Each channel commit carries `Channel-Base: <sha> <unix>`, and
  `FollowPlan::decide` holds a box that moved to a slower channel
  until the channel passes it. The installer clones the channel.
- A box compiles nothing: `publish-switches` in `ci.yml` publishes the systems of
  `nix/every-switch.nix` (each switch of the option document on), and
  `nix/check-cached.ts` fails on a program the cache lacks. A switch that cannot
  be on beside the others goes into its `apart` or `off`, with the reason.
- `lockfile-updates.yml` (daily, 04:17 UTC) refreshes Nix, devenv, Cargo, Bun
  and Foundry locks, moves the tree to the next minor version
  (`next-minor.ts`), runs the Git hooks (`refresh-checks.ts`), has OpenCode fix
  what fails within `refresh-fix.ts`, and pushes to main with `[skip ci]`,
  which it leaves out while the week's release is still due.
  `minor-release.yml` releases once a week, from Monday on, when main's CI is
  green and the last release has every file.
- `logs.nix` (install and edge) caps every log: the journal at
  `losos.logs.journalMaxUse` and a month, container logs by the
  daemon that writes them, logrotate for lososd's `audit.log`
  and `moderation.log` and a size bound on nixpkgs' nginx rule, Nix build logs
  after 30 days. A new service that writes its own log file gets a cap
  here or in its own flags. `nix/tests/invariants.nix` pins it.
- `log-reader.nix` + `backend/src/logs/` (`losos-logs`, a third binary of
  the backend crate, `losos.logReader.enable`): Settings › Logs, the
  journal in the admin pages. Its own user in `systemd-journal`, on
  `/run/losos-logs/http.sock` (root and nginx's group), apart from lososd so
  the page works while lososd is down: nginx sends it `/api/logs/graphql`,
  `/api/logs/download` and `/basic/settings/logs*`, and the no-JS page draws its own spare-key
  sign-in (`backend/plugins/page/src/logs.rs`, shared with the basic
  plugin). Every line is redacted (common's `losos-redact`) before it is shown,
  searched (never `--grep`, so a search cannot probe for a secret),
  downloaded or handed to lososd's problem reports at
  `/internal/logs/excerpt`, which refuses anything nginx forwards
  (`X-Losos-Front`). The Service list is `/etc/losos/log-units.json`, the
  units this box runs. The backend's services log through
  `losos_trace::Stderr::init` (losos-project/common), which prefixes each
  line on a journal stream with its syslog level (`<3>`, `<4>`) so
  journald files it at that priority; a plain `tracing_subscriber::fmt()`
  lands every error as info. `nix/tests/logs.nix` boots it and stops lososd.
- `grow.rs`: `losos-ctl grow` runs lvextend, `cryptsetup resize`, `resize2fs`
  online, asserted against the plan and in `nix/tests/resize.nix`.
- `backup.nix` + `backup.rs` + `erase.rs`: restic backups to an S3 bucket,
  encrypted on the box with the recovery code as the password, run as
  `losos-backup-<job>` units outside lososd's sandbox; the fscrypt domain is
  unlocked for the copy. The erase is phased in `state.json` (backup,
  cancellable countdown, leave the edge, reset, reboot) and
  `losos-factory-wipe.service` deletes the data before sysinit on the next
  boot. `nix/tests/erase.nix` runs the cycle against RustFS.
- `edge/vercel/`: the registrar's router as one Vercel Function over Neon
  Postgres, for demos. `/cluster/join` and `/market/*` answer 503 there.
- `edge/registrar/src/{domains,zone}.rs` + `losos.edge.dns`: an official
  edge serves its own zone with Knot and routes an owner's domain once its
  TXT token and CNAME check out, only for a box the market can pay (a payout
  address or coin key, sent with its box UUID).
  lososd writes the live names to `/var/lib/losos-public-names`, which
  LosOS Login reads for its cookie domains.
- Traefik finds the boxes through its HTTP provider: it polls the
  registrar's loopback provider listener (`server/provider.rs`,
  `losos.edge.traefikProviderPort`, 8090) every 2 s for `config::Routes` as
  JSON. The registrar writes nothing into `/etc/traefik/dynamic` (NixOS-owned
  `register*.yml` only; tmpfiles removes an old edge's `losos.yml`). No routes
  is the document `{}`: an empty `routers: {}` is refused and Traefik keeps
  the old routes, as it does on any non-200. Box routers carry the
  `losos_offline` errors middleware (502/504 → the edge's page).
  `websecure` also answers HTTP/3 on UDP 443. `nix/tests/edge-vm.nix` and
  `edge-federation.nix` curl real HTTPS and HTTP/3 through Traefik with -k.
- `edge/graph/` (`losos-edge-graph`, its README): the edge's GraphQL schema,
  served at `POST /graphql` beside the registrar's older routes and read by
  the box from the same files; `graphql-manage/` is the manage page's, at
  `POST /manage/api/graphql`. A route that stays REST is in `kept.json`.
- `edge/registrar/src/routes.rs`: custom domains of mesh boxes behind a
  local edge. The official edge keeps the routes in the registrar's own
  state (`relay-routes.json` beside the registry, no etcd) and binds a box
  to a local edge only by the box's relay pass, an HMAC the local edge
  forwards but cannot make.
- `edge/registrar/src/market.rs`: the market, third opt-in of the
  registrar, USDC and coins only (`--market-usdc`; no card payments). The
  USDC networks are the mode (`market/mode.rs`): test and live each keep
  their own ledger (`market-test.json`, `market.json`), and an edge never
  mixes them. Secrets are sealed on the edge (`losos-seal-credential`,
  `modules/edge-credentials.nix`) through the terminal client.
  USDC is held in `LososEscrow` on EVM networks and in the `losos-escrow`
  program on Solana (`edge/contracts/solana`, `solana_escrow.rs`, signed by
  a key derived from the EVM releaser's); a live edge counts no payment into
  a program that still has an upgrade authority. A storage order is
  one Swarm service `rest-ord-<hex>` on the seller's box (`src/storage/`,
  held there by the node label `losos.appliance`): `rest-server` as nobody
  on a one-copy volume of the `losos` driver, image
  `losos.local/rest-server:1` loaded by `modules/docker/storage.nix`. A box
  has 16 places: slot `n` is `127.0.0.1:22300+n`, the tunnel service
  `<box>:store-<n>` and an edge loopback port from
  `--market-storage-port-range`. It counts as delivered only once it has
  answered the edge through the tunnel, and a lapse scales it to 0 and
  keeps the volume. The buyer reaches it only as a backup target:
  `/market/storage/<order>/` (`src/server/storage/`, outside the guard like
  the VM uploads) forwards restic's REST protocol and opens to the SHA-256
  of a key the buyer's box derives from its recovery code and the order
  (state-core's `Door::secret`, `modules/backup.nix` makes it again each
  run). `nix/tests/mesh-backup.nix` boots an edge, a seller and a buyer.
  The buyer's box encrypts first, so lenders hold ciphertext.
- `backend/jobs` (`losos-jobs`, pure: the request, the Swarm service, the
  state, the logs, the record) + `backend/src/jobs/` (`/api/jobs`) +
  `edge/registrar/src/server/jobs.rs` (`losos.edgeGateway.jobs.*`,
  `/market/compute/{rent,jobs}`): run-once containers as Docker Swarm
  `replicated-job` services on `docker-mesh`, which replaced SkyPilot. A job
  has no network, a read-only root, no capabilities and uid 65534; its output
  comes back as `docker service logs` through the manager, so a box opens no
  port. `engine.labels.losos.node` places it, `node.labels.losos.window ==
  open` keeps a rented one inside the seller's window, and its run is never
  restarted. A box runs any image for its administrators; an edge only the
  digests its operator listed, paid from a compute order (worst case drawn at
  the start, the rest given back at the end). `idle/owner.rs` leaves
  `docker-mesh`'s CPU out of the owner's load, or a rented job would close the
  window it runs in. `nix/tests/swarm-jobs.nix` boots two boxes.
- `edge/registrar/src/{machines,vms,server/vm}` + `backend/machine/` +
  `modules/docker/{machines,fence}.nix` + `modules/edge-vms.nix`: virtual
  machines on the mesh, sold per replica-month through the market with a
  fixed 50/50 fee the escrow invoice carries. Each replica is one Swarm
  service, held to its box by the `losos.node` engine label, running
  `losos-machine` (QEMU as uid 8006 in `nix/machine-image.nix`, no
  capabilities) with its disk in a Docker volume there; a lapse scales it to
  0 and keeps the disk. An nft table in docker-mesh's own network namespace
  keeps uid 8006 off the box and the LAN, and dockerd does not start without
  it. A box has 16 places: slot `n` is `127.0.0.1:22200+n` and the tunnel
  service `<box>:vm-<n>`, which the edge opens on its own loopback.
  Offered only to a box with `sharingMyStorage` (lososd's `/api/vms`, the
  SPA's `/machines`); uploads stream through lososd to the edge's merged
  transfer router, outside the guard's body limit.
  An image can also come out of the caller's own files in LosOS Cloud
  (`backend/src/vm_upload/`, `/api/vms/images/cloud`): lososd copies it, one
  at a time, and the edge keeps it unencrypted.
  `nix/tests/cloud-image.nix` boots an edge and a box for it.
  `nix/tests/swarm-machines.nix` boots one and tries to get out of it.
- T3 Code (`losos.t3code.*` on a box, `losos.edgeGateway.t3code` on its edge,
  both off by default): one T3 Code for a person's boxes, on the edge, signed
  in once; its agents run in one virtual machine per box. The operator names
  the boxes, which must all be one person's. On the edge `modules/edge-t3code/`
  runs T3, fetched from npm at its first start (its package holds Anthropic's
  SDK, which is not free: never a flake output). T3 starts `losos-t3-shim`
  (`backend/t3-agent`) for `codex`, `claude` or `opencode`; the registrar's
  door (`edge/registrar/src/t3code/`, a unix socket) picks the least busy box
  and joins the shim to `losos-t3-worker` in that box's machine, which runs the
  agent. Both keep the project's files in step, and the edge's copy counts
  (`backend/t3-core`, `no_std`). A box needs `vmHost`, the mesh and, to turn it
  on, an edge in reach (`backend/edge-core/src/edge_only.rs`, 409
  `edgeRequired`). Its machine is the unit `losos-t3code-machine`, a `docker
  run` on docker-mesh and not a Swarm service, since a worker cannot make one:
  port 22350 on loopback, for the tunnel only. The guest is Ubuntu 26.04's
  cloud image made into a t3os (github.com/pingdotgg/t3os) at its first boot
  (`t3os.nix` pins it and says what is left out, `setup.nix` skips its steps
  by stamping them done); t3os, Codex, OpenCode and the worker come on a
  read-only disk (`modules/t3code/tools.nix`), Claude Code, which LosOS may not carry, from
  npm at each boot. The worker is root and holds a secret made from the box's
  token (`secret.nix`); the agents are `coder` with sudo, as t3os has it, so the
  machine is the boundary and the edge must never trust a worker. `backend/plugins/t3code` (`/api/t3code`) says how
  the machine stands and deletes its disk once T3 Code is off; nothing else
  ever does. lososd itself asks the edge for its state and sign-in code
  (`backend/src/t3code_edge.rs`, `/api/t3code/edge`): no plugin gets the box's
  token. `nix/tests/t3code.nix` boots a box with a stand-in guest,
  `nix/tests/t3code-edge.nix` an edge and two boxes.
- "Only show in" (`nix/only-show-in.nix`, `modules/only-show-in.nix`,
  `admin-ui/app/src/lib/only-show-in.ts`): a feature whose code lands before
  its release names it, and its settings, switch and pages wait until
  `nix/version.nix` reaches it (`docs/development.md`). lososd's routes do
  not wait.
- `nix/fast-build.nix`: every Rust binary links with lld and compiles
  through ccache and sccache, in shells and in `nix build` alike.
- CI is `.github/workflows/ci.yml`, kept in step with `devenv.nix` by hand.
  A pull request runs only the jobs its files reach: the `changes` job maps
  them to lanes with `.github/scripts/ci-changes.ts`, and `result` is the
  one check that sums the run up. Main, tags, the weekly run and the
  `ci: full` label run everything. A new file a job reads from outside its
  own folders goes into that job's lane in the script.
  `fmt-bot` opens a pull request with `cargo fmt` when a push to main
  leaves the tree unformatted (`main` refuses a bot push), `iso` imports
  `losos-ctl` as an artifact and boots the ISO under OVMF and SeaBIOS, tags run
  `release-media`. `history-scrub.yml` rewrites the history after every push
  to main (rules in `.github/scripts/scrub-message.py`), pushing branches
  with the `HISTORY_SCRUB_DEPLOY_KEY` deploy key and tags with the CI token.
  `stale-branches.yml` deletes, each Sunday, branches with no commit in 30
  days that no open PR uses as head or base, never `channel/*`, `app-repos` or the branch
  Render deploys the demo edge from (`KEEP`).
  `failed-runs.yml` deletes, each day, unsuccessful workflow runs whose
  commit is no longer a branch tip or an open PR's head.
  `merged-runs.yml` cancels the runs of a pull request that closes.
  `branch-update.yml` merges `main` (or the branch below, in a stack)
  into each open PR that is behind, once its checks have finished, with
  a subject the scrub keeps; it needs the `BRANCH_UPDATE_TOKEN` secret.
  `merge-conflicts.yml` takes the branches it leaves with a conflict: it
  merges the base in, lets OpenCode's free tier (no key, no token, no
  shell) resolve the conflicted files, regenerates lock files, refuses a
  resolution that loses anything either side added
  (`merge-conflicts-keep.ts`) and pushes with `LOCKFILE_UPDATE_TOKEN`.
  `known-flaws.yml` compares what a box and an edge run with the NVD's flaws
  each day and keeps an issue per package with a serious one
  (`.github/scripts/known-flaws/`); a flaw LosOS is not open to goes into
  `nix/accepted-flaws.json` with its reason.
  `opencode-issues.yml` has OpenCode (`.github/actions/opencode`, free models,
  no shell, no web) fix the issues our own workflows file and the ones a
  maintainer wrote and labelled `opencode`, and opens `bot/issue-<n>-<run>`;
  `opencode-babysit.yml` mends those pull requests when a check or a
  maintainer's review asks. The job that runs a model's code holds no secret,
  and `.github/scripts/opencode/patch-guard.ts` keeps it out of the workflows
  and the gates: never join the two jobs or widen who is trusted.
  `dependency-hashes.yml` (`pull_request_target`, branches of this repository
  only) runs `.github/scripts/fix-hashes.py` on a pull request that changes
  a `Cargo.lock` or `bun.lock`, Dependabot's included, and pushes a
  Git crate's new hash (`nix/cargo-git-hashes.json`) or the node_modules `hash` back to the branch, and on a push to main
  that still carries a stale one opens a `bot/dependency-hashes-*` pull
  request; run it yourself after moving a Git crate or touching `bun.lock`.
  `discovery` boots the netboot box `nix/tests/discovery/box.nix` on Linux,
  macOS and Windows runners, and `nix/tests/discovery/check.py` has each
  find it and read and write files over SMB and WebDAV.
  The nixos-test VM tests are not in CI.

## Rules

1. Anything that must survive a reboot goes into
   `environment.persistence."/persist".directories`, or it is gone next boot.
2. Run `devenv test` before trusting a change, and let the git hooks run. `doCheck` is off in both
   crates, so a green `nix build` ran no tests.
3. Bump `flake.lock`, the rev in `devenv.yaml` and `devenv.lock` together.
   `check-pins` and CI's `pins` job fail when they differ.
4. Keep `--impure` on both rebuild paths (`system.autoUpgrade.flags`,
   `supervisor.rs`) and the `#install` fragment on the flake URI. Pure
   evaluation cannot see `/etc/nixos/modules/install-target.nix`, and without
   the fragment `nixos-rebuild` asks for `nixosConfigurations.$(hostname)`,
   which does not exist.
5. Keep the `rp_filter = 2`, non-zero `user.max_user_namespaces` and
   executable `/tmp`. Strict rp_filter drops the multicast replies that make
   the box reachable, zero namespaces stops rootless Docker and Podman,
   noexec `/tmp` stops nix builds. `nix/tests/hardening.nix` asserts all three.
6. No Kubernetes on a box: no k3s, no rke2, no system containerd.
   Containers run on rootless Podman and Docker, and
   `nix/tests/invariants.nix` fails when one of them comes back.
7. Never run the box's own apps in the mesh. They would go down for any mesh
   outage spanning the 00:07 reboot.
8. Never write an nginx `deny` rule for a container subnet. Containers use
   the host's network and arrive from `127.0.0.1` or the LAN address.
9. `lanOnly` denies loopback on purpose: the edge's tunnel delivers from
   `127.0.0.1`. Test against lososd's `:8082` or with a LAN source address.
10. LosOS Cloud listens on a Unix socket only nginx's group may open; that
    is what makes `X-Losos-Cloud-User` believable. Never give it a TCP port.
11. Keep `/status.php`, `/remote.php/`, `/ocs/`, `/index.php/` and
    `/public.php/` routed to LosOS Cloud. Desktop and phone apps keep
    calling them.
12. Sign-in is LosOS Login (`losos-login.service`) at `/auth/` over the
    people file lososd writes. Keep the spare-key Bearer bypass in the authz
    location and the spare-key path in the dialog. lososd trusts
    `Remote-User` only from loopback with `LOSOS_IDENTITY=losos-login`.
    losos-login starts only after `users.yml` exists: before the claim there
    is nobody to sign in.
13. The keyfile is 4096 hex characters, no NUL, no newline, at
    `/etc/keys/persist-keyfile`. disko reads it through
    `<(echo -n "$(cat FILE)")`, the initrd and cryptenroll read it raw, and
    `ProtectHome=true` hides `/root` and `/home` from lososd.
14. `losos-ctl grow` is correct only in the order lvextend with `+`,
    `cryptsetup resize`, `resize2fs`. Any binary lososd shells out to
    (lvm2, cryptsetup, e2fsprogs, curl) must be on its unit `path`; `path`
    replaces PATH.
15. Keep `start_supervisor`'s re-attach in `supervisor.rs`. `nixos-rebuild
    switch` restarts lososd mid-rebuild and a rebuild would otherwise read
    `building` forever.
16. A secret the box makes for itself is a credential in
    `/etc/credstore.encrypted` (`modules/credentials.nix`), the admin token
    included: a module declares it under `losos.credentials.entries` with
    the units that read it, not as a new plaintext file under `/var/secrets`. Seal with
    `--tpm2-pcrs=` (no PCRs), and list an old plaintext path under `legacy`
    so the boot unit adopts and deletes it. A script that seals a file moves
    it into place with `modules/credentials-keep.nix`, never a bare `mv`: a
    power cut could leave an empty file. `nix/tests/power-cut-secrets.nix`
    cuts the power to prove it.
17. The compute window's time zone travels with its bounds and the edge
    evaluates `now` per node in `modules/edge-mesh.nix`. Hoisting it enforced a
    Berlin window in UTC and slid an hour at each DST change.
18. `tenantsJson` in `modules/edge.nix` must keep the `market` key or every
    trade 403s. The `/api/market*` relay answers 200 `{available:false}`
    when the market is off; the SPA latches a 404 as "not served". Never add
    a registrar key that can move escrowed money alone.
19. In `nix/fast-build.nix` the stdenv is lld first with ccache around it,
    and `RUSTC_WRAPPER` is a script not named `sccache`. Either way round
    silently caches nothing.
20. Don't add `restrict=on` to the ISO boot test's netdev; QEMU then offers
    no DNS server and the test never sees its query. The ISO's UEFI loader
    is a UKI (`modules/secure-boot.nix`), signed after `nix build` by
    `losos-sign-iso` with the `SECURE_BOOT_DB_KEY` secret, never inside a
    derivation: a key in the store would reach the public cache. The
    production key is made only by `docs/provisioning/secure-boot/keygen.ts` on
    the owner's machine; `nix/tests/secure-boot.nix` uses a throwaway one.
21. `system.stateVersion = "26.11"` is set once. `result` is never committed.
22. Docs go in `handbook/`; there is no wiki. Every handbook page has Slovak
    and German copies under `handbook/i18n/`: change all three together.
23. No `Co-Authored-By`, `Generated with` or session links in commits, PRs
    or branch names. The commit-msg hook refuses them and the scrub bot
    rewrites what gets through. After a rewrite, `git pull --rebase`.
24. Match `.github/workflows/ci.yml` and `devenv.nix` by hand when adding a
    gate. Neither calls the other.
25. PR descriptions follow `.github/pull_request_template.md`, every section
    filled: Before / After prose, a screenshots table (one Before and one
    After per screen, same window size and state) for anything a person can
    see, or "No visible change." and why; under Tested, name what did not
    run (a session has no KVM, so the VM tests are usually "not run").
    Screenshots are committed under `.github/screenshots/<topic>/` and
    embedded by a short-SHA raw URL; an attribution block, when one is
    required, goes above the template as the first two lines.
    `.github/scripts/pr-rules.ts` checks all of this, the title's
    Conventional Commits form, and that the body holds no em dash, session
    link or tool credit: `pr-rules.yml` on every edit, and CI's required
    `result` at the end. Try a draft with `bun .github/scripts/pr-rules.ts
    --file BODY.md "TITLE"`.
26. No file over 200 lines, no function over 100. `nix/check-lines.ts`
    (pre-commit, `check-lines`, CI's `pins` job) fails on a new long file
    and on any file in `nix/line-limit.json` that grows; clippy's `all`,
    `pedantic`, `perf` and `too_many_lines` are denied, never silenced by an
    `allow` or `expect` attribute. Split by purpose, one job per file with a
    name that says it, then run `bun nix/check-lines.ts --update`. Never
    add to the baseline.
27. `cargo losos-rules` (losos-project/common's, `nix/shared-programs.nix`; pre-commit,
    `check-cargo-rules`, CI's clippy job) holds the rest: every fn a method
    (`main` and test code aside), no `const` or `static` (an enum instead),
    doc comments of five lines at most, no one-letter names, and with no
    baseline at all no `allow`/`expect`, no `unsafe`, and `[lints]
    workspace = true` in every member. The old findings of the first four
    are counted in `nix/cargo-rules.json`, which only falls
    (`cargo losos-rules --update`). Never add to it. Two more are counted
    per crate in `nix/rule-debt/cargo/`: tests live in their own files (a
    source file only declares `#[cfg(test)] mod tests;`), and a struct's
    fields carry no `pub` of any kind, so other code goes through methods.
    That debt may follow code to a new file (`--update`), but the
    workspace's total may not rise for a rule listed in
    `nix/rule-debt/rules.json`. A crate is also
    `#![no_std]` with `alloc`, or its `[package.metadata.losos]` says why not
    (`std`, `std-dependency`; `docs/decisions/0004-no-std-by-default.md`);
    `--bare` (`check-no-std`) builds the `no_std` ones that name no
    `std-dependency` for `wasm32v1-none`.
28. Two of them hold for TypeScript too: doc comments of five lines at
    most, and enums instead of SCREAMING_CASE top-level constants.
    `nix/check-rules.ts` (pre-commit, `check-rules`, CI's `pins` job) fails
    on a new break and on any count in `nix/code-rules.json` that rises;
    `bun nix/check-rules.ts --update` after a cleanup. Never add to it. It
    also counts, per area in `nix/rule-debt/bun/`: open fields of a class,
    tests outside a test file, Node APIs in the JS packages, comments that
    silence a linter, and in every text file em dashes and session links.
29. `nix/check-tree.ts`: no film, sound, office document, archive or disk
    image in the repository; one `Cargo.lock` and one `bun.lock`; every
    `package.json` in the Bun workspace; no linter but Bun's and Cargo's;
    and a new dependency only with its reason under `why` in
    `nix/tree-rules.json`.
30. A list of old violations is never raised by hand.
    `nix/check-baselines.ts` compares each with main's; a renamed file keeps
    its entry. `nix/check-code.ts` (`check-code`) runs 26, 28, 29, 31, 33 and this
    in one go, and CI's `pins` job blocks a merge on it.
31. No gray text on a screen (`nix/check-gray.ts`): words are `text-ink`, an
    explanation is a `<Hint>` (`ui::hint` in the no-JS pages), an icon is
    `text-glyph`. `nix/gray-text.json` may only fall.
32. Every AI feature's system prompt is built with `Writing::with`
    (`losos_ai_guard`, `losos_ai_core::writing`), the one text that says LosOS
    draws answers in Slop Sans and asks for wording it does not underline.
    `nix/check-prompts.ts` fails on a system message without it.
33. `nix/version.nix` is the one version of LosOS. A Nix package of ours says
    `version = import ./release.nix;`, a `package.json` names none
    (`nix/check-versions.ts`), the crates inherit the workspace's
    (`nix/check-crates.ts`), and `release.yml` makes no tag that differs.
    Move it with `bun .github/scripts/stamp-version.ts vX.Y.Z`, never by hand.

## Rationalizations to reject

| Excuse | Why it fails |
|---|---|
| "`allow 127.0.0.1` fixes the 403 in the VM test" | It opens the admin surface to the internet whenever the proxy tunnel is on. |
| "Strict rp_filter is on every hardening checklist" | It drops the mDNS replies of an SSH-less box. |
| "One cluster is simpler" | Midnight reboots plus an edge outage take the owner's LosOS Repos down. |
| "Raw random bytes are a stronger key" | disko's command substitution drops NULs; the volume is formatted with one key and unlocked with another. |
| "Pure evaluation is cleaner, drop `--impure`" | A `github:` upgrade flips a keyfile box to TPM, forgets its drives and resets every setting. |
| "`nix build` passed" | It compiled. The suites run in `devenv test` and CI only. |
| "A `192.168.*` wildcard is simpler than a header" | It trusts `192.168.attacker.example` too. |
| "A container-subnet deny adds depth" | There is no subnet to match; the containers share the host's netns. |
| "It is only a few lines over 200" | The baseline only shrinks. Split the file by purpose instead of growing it. |
| "Attribution trailers are standard practice" | Not here. The hook refuses them and the bot rewrites history to remove them. |

## Before you finish

One flake check is not a VM: `losos-invariants` (`nix/tests/invariants.nix`)
evaluates the published `install` configuration and asserts the option values
the appliance cannot afford to lose by a default drifting (garbage collection,
the boot-menu cap, the unlock mode, the `#install` fragment). `nix flake check
--no-build` runs it, so CI's eval job fails on it at zero build cost.

The VM tests are the real acceptance gate for the control plane and are *not*
run by CI, so run them locally when touching either:

```sh
nix build .#checks.x86_64-linux.losos-admin-daemon   # lososd: D-Bus + HTTP + token
nix build .#checks.x86_64-linux.losos-install        # installer: detect + disko + LVM (keyfile path, BIOS)
nix build .#checks.x86_64-linux.losos-tpm-unlock     # installer: format + enrol + reboot + unlock from swtpm
nix build .#checks.x86_64-linux.losos-iso-install    # losos-install from the medium's system onto an empty disk, offline, then that disk boots and answers on :80
```

Inside the dev shell, `bcd` → `cd backend`, `rcd` → `cd edge/registrar`.

`admin-ui/app` is the shipped SPA and **is** built by nix
(`nix build .#losos-admin-ui` installs `node_modules` from `bun.lock`, then runs
`bun build.ts`, which fails on an import that does not resolve).
For an iteration loop it also has `bun run dev` (with `LOSOS_API_ORIGIN`
pointed at a real box) and `bun run test:browser` — the
last is the playwright check that `.#checks.x86_64-linux.losos-admin-ui` wraps.

`admin-ui/design-system/react` has its own `bun run test`
(Bun, no CI; its build emits declarations with tsc, which lints nothing) — dev-machine-only, run manually from
`admin-ui/design-system/react/` when touching the React wrapper. It is not
what the appliance serves.

## Pull requests

`.github/pull_request_template.md` is the shape of every PR description:
Before / After prose, a **screenshots table**, How, Tested, notes for the
reviewer. Fill every section. The screenshots are **required for any change
a person can see** — the admin UI, the wizard, the installer and tty1
screens, the two app themes, the handbook and docs pages — one Before and one
After per screen, taken at the same window size and in the same state so
the only difference is the change. A change with nothing visible says
"No visible change." under that heading and why, instead of the table.
Commit the PNGs under `.github/screenshots/<topic>/{before,after}/` and
embed them in the table by
`raw.githubusercontent.com/dasmatus/losos/<short-sha>/…` URLs, pinned to a
commit so they outlive the branch; images and Markdown are the only
non-code files that go into the repository. An attribution block, when one
is required, goes above the template as the first two lines. Under Tested, say what did not run and why — a session
has no KVM, so the VM tests are usually "not run" rather than silently
missing.

## Architecture (cross-file big picture)

**Two NixOS systems share one module set** (`flake.nix`):
- `iso` — a minimal live ISO that carries the `disko` layout so it can format
  the target disk and enroll encryption keys. Imports only `options.nix` +
  `disko.nix` + `installer.nix`.
- `install` — the target system installed on disk. Imports everything:
  `options`, `configuration`, `impermanence`, `disko`, `boot`, `services`,
  `cloud`, `containers`, `daemon`, `overrides`, `updates`, `defaults`. The
  flake passes `specialArgs.self = self` so `defaults.nix`
  can reach `self.packages.${system}.{losos-ctl,losos-admin-ui}` to wire the
  control plane and the admin UI.

**Stateless-by-impermanence model** (`impermanence.nix` + `disko.nix` +
`boot.nix`): the root is tmpfs; `/persist` is LUKS-encrypted ext4 (with the
`encrypt` feature, because fscrypt needs it and btrfs cannot provide it). Only the
dirs in `environment.persistence."/persist".directories` survive a reboot
(`/nix`, `/var`, `/etc/ssh`, `/etc/keys`, `/etc/nixos`,
`/etc/credstore.encrypted`, the two data homes, `machine-id`). **Anything new that must persist across reboot must be added
to that list** or it silently vanishes on the next boot. `/persist` is
`neededForBoot` so impermanence bind-mounts resolve before the sysroot is
populated. The volume is always formatted, unattended, from a random keyfile
the installer generates at `/etc/keys/persist-keyfile`. Unlock is TPM2 by
default (`losos.tpm.enable = true`): the installer runs `systemd-cryptenroll
--tpm2-device=auto --tpm2-pcrs= --unlock-key-file=…` right after `disko`, so
the initrd carries no secret and the keyfile stays only inside `/persist` as
the recovery slot (`losos-ctl grow` authenticates with it). No PCR binding, on
purpose: the box updates itself unattended with no shell to recover a lockout
from. Where the installer medium sees no
`/dev/tpmrm0`, or with `losos-ctl install --no-tpm`, the box is in keyfile
mode: `tpm.enable = false` in `install-target.nix` and the keyfile injected
into the initrd as `/crypto_keyfile.bin`, on the unencrypted ESP. The two
crypttab shapes are exclusive: systemd-cryptsetup given a key file *and*
`tpm2-device=` reads the file as a sealed blob. `nix/tests/invariants.nix` pins the
default and that the TPM path declares no initrd secret; `nix/tests/tpm.nix` boots
it end to end under swtpm. A remote `github:` upgrade URI evaluates a tree
without `install-target.nix`, so `flake.nix` prefers the live
`/etc/nixos/modules/{install-target,overrides}.nix` whenever it can read them,
and both rebuild paths (`updates.nix`, `supervisor.rs`) pass `--impure` for
that; see the auto-upgrade section.

**Two isolated data domains, no shell** (`configuration.nix`): `notshared`
(uid 1000) is the owner's account (their LosOS Cloud files carry the name), `shared` (uid 1001) owns the contributed mesh
storage domain; both homes are
mode `700`, each with its own primary group, so neither can read the other —
`isNormalUser` without an explicit `group` puts both in `users`, and a `750`
home then grants that group r-x, which silently defeated the isolation until
`nix/tests/impermanence.nix` caught it. Neither has a password, and
`services.openssh.enable = false`. The only config change reachable from the
running box is via the standalone admin UI: the **Local ↔ Mesh** storage
toggle, **join the compute mesh**, and **share my compute when I sleep**.

**The lososd daemon, losos-ctl facade, and admin endpoint**
(`modules/daemon.nix` + `backend/` + `admin-ui/`): the privileged logic lives
in a root systemd daemon `lososd` (Rust, `backend/`, one crate with two
binaries; zbus for D-Bus, actix-web for HTTP, clap for the CLI). It runs the
bus listener and the rebuild supervisor on a tokio runtime and the HTTP server
on its own thread under an actix `System` — the two runtimes are deliberately
not shared. It owns `/var/lib/losos/state.json` (sole writer,
atomic temp+rename), exports a method per subcommand on the **system D-Bus**
(bus `org.losos1`, path `/org/losos1`, interface `org.losos.Control1`), and
serves a **Bearer-authed loopback JSON HTTP API** on `127.0.0.1:${losos.admin.apiPort}`
(default 8082). Rebuilds run as `systemd-run` transient units
(`losos-rebuild-<job>`); a daemon watcher thread polls the unit and records
done/failed, and re-attaches after a daemon restart (which happens because
`nixos-rebuild switch` restarts lososd itself mid-rebuild). `losos-ctl` is a
thin **facade** CLI that keeps the old subcommand/JSON surface
(`state`, `change --mode`, `status`, `settings`, `apply` (stdin),
`factory-reset`; `--json` no-op) and relays each call to lososd over D-Bus.
`losos-ctl install` stays a local subcommand (the ISO installer runs as root,
no bus needed). The admin UI (`admin-ui/app/`, packaged as `losos-admin-ui`
with Bun) is a React 19 + Tailwind v4 SPA on real paths, bundled by Bun,
(`/`, `/apps`, `/storage`, `/mesh`, `/settings/<pane>`), whose built `dist/`
**is** the front Nginx vhost's document root — served with
`try_files $uri $uri/ /index.html`, without which every deep link and every
reload 404s. The vhost proxies `/api/*` to lososd's loopback API. It replaced
a `dashboard/` + `settings/` pair of plain-JS pages; if you find a reference
to those, or to `/ds/` or `/common.js`, it is stale. The SPA's primitives
(`admin-ui/app/src/components/ui/`) are **shadcn/ui components on the box's
palette** (`components.json` points the CLI at `src/styles/index.css`, which
aliases shadcn's colour names onto `tokens.css`; `accent` and `muted` are
deliberately not aliased because the app already uses both names for
something else). Which flavour each one comes from is decided by the admin
page's `style-src 'self'`, which (verified in Chromium) allows React `style`
props and every other CSSOM write but refuses `setAttribute("style")` and any
`<style>` element a library creates at runtime: sonner renders unstyled unless
its shipped `styles.css` is imported into the bundle, and Radix's scroll lock
(react-remove-scroll) silently does nothing, so nothing modal is Radix. The
Sidebar and its sheet, tooltip and folds are shadcn's *base* registry on
Base UI, whose scroll lock is CSSOM; the Switch is shadcn's React Aria
flavour (`react-aria-components`), laid into settings rows by `SwitchRow` as
shadcn's "Switch with a description" Field; only the confirmation Toast is
Radix, which needs no scroll lock. Dialog stays on the native `<dialog>`.
`tests/app.browser.ts` serves the real CSP header and fails on any new
violation, so a library swap that injects styles turns a check red. The command layer is written against a `Losos` effect
**trait** with a real (`io_backend`) and an in-memory (`fake`) implementation,
so the state machine is unit-tested with no filesystem; the installer repeats
the pattern with `Install` + `plan_install`, whose plan is data, so the
ordering of destructive steps is asserted without formatting anything. Wire
contract: `backend/schema.json`. Set `losos.backend.package = null` to run
without it.

**Every option on one pane, and the configuration in LosOS Repos**
(`nix/options-doc.nix` + `modules/config-repo.nix` + `backend/state-core/src/options.rs`
+ `backend/src/config_repo.rs` + `admin-ui/app/src/screens/settings/pane-advanced.tsx`
+ `pane-history.tsx`): the `losos.*` declarations are walked at build time
into `/etc/losos/options.json` (name, editor kind, default, description, the
running value, danger and read-only flags); lososd joins the current
`overrides.nix` into it at `GET /api/options`, and the Advanced pane draws a
typed editor per row. `classify` in the Nix file is the gate: a declaration
with a type it does not know is a `throw`, so the eval job goes red rather
than an empty row landing on the pane, and `tests/advanced.browser.ts`
renders the real document (`nix/tests/admin-ui.nix` passes the
`losos-options-doc` check) and fails on any row the pane cannot draw.
`POST /api/apply` is now checked line by line against the document
(`check_body`): undeclared, read-only (installer-fixed, packages) and
ill-typed values, and any `${`, are refused with the key named. Every
apply, mode change and reset is a commit in `/etc/nixos` (the repository
the installer made), and a reconciler thread in lososd polls every 30 s:
it creates the owner's LosOS Repos account (`notshared`, no password: the
owner signs in with LosOS Login) and a private `losos-config` repository
through LosOS Repos's admin API (admin token at
`/var/lib/losos-repos/admin-token`, `X-Losos-As` to act as the owner), pushes
when behind, and when a clone has pushed ahead fast-forwards, gates
the new `overrides.nix` the same way, and rebuilds; a diverged history is
reported, never touched. There is deliberately **no CI runner**
behind this. `POST /api/config/sync` runs one pass on demand. The fourteen settings the other panes own are linked
from the Advanced pane, not edited twice; `OWNED` in
`admin-ui/app/src/lib/option-value.ts` and `OWNED_NAMES` in `lib/api.ts`
are that list, and `buildOverridesNix` filters extras against it so the
file never carries a key twice. Two parser facts matter here:
`Line::assignment` in state-core's `overrides/line.rs` cuts a value at the first `#` *outside*
quotes (it used to cut inside them, which mangled the default
`upgradeFlakeUri`), and a list is one `[ "a" "b" ]` line, strings only.

**Workloads and the single front door** (`modules/containers.nix` +
`modules/cluster.nix` + `modules/cloud.nix` + `modules/repos.nix`):
systemd-nspawn is gone. LosOS Cloud and
LosOS Repos are host services of their own on Unix sockets, and apps run
in rootless containers. Nginx holds the web ports
(Traefik holds only the installed apps' LAN range): path-based routing on the appliance's mDNS name
(`/cloud/` plus the app client addresses, `/repos/`) and the admin SPA on
the same vhost. `admin-ui/design-system/` (`tokens.css` + `losos.css`, plus
a `react/` wrapper package for claude.ai/design) is **dev-machine-only and no
longer served at all** — the shipped SPA carries its own palette in
`admin-ui/app/src/styles/tokens.css`, which `index.css` republishes as
Tailwind v4 theme keys. It stays out of the Nix closure
because `losos-admin-ui`'s source *root* is `admin-ui/app`; that is a stronger
guarantee than the `design-system` name filter it replaced, which would have
stopped matching on a rename.

**One look across the admin pages, LosOS Cloud, LosOS Repos and LosOS Login** (`admin-ui/themes/`):
LosOS Cloud and LosOS Repos are pages of the admin UI's own build
(`admin-ui/app/cloud/`, `admin-ui/app/git/`), so they share the components
and `tokens.css`. `tokens.css` is plain CSS on purpose, because LosOS
Login's page ships it byte for byte (as `losos-tokens.css`) and maps its own
variables onto it — change a colour there and everything moves together.
Owners see the two apps as **LosOS Cloud** and **LosOS Repos**, and both get
logos drawn from `admin-ui/themes/brand/` (`marks.py` wraps
`salmon.png`, a live coho salmon cut out of a NOAA Fisheries photo, kept
in losos-project/common's `modules/branding/art/`, into
the SVGs and copies it to the SPA and the handbook; every PNG and the
`.ico` is rendered from those at build time). `plate.png`, the plate of
salmon from Matus's own photo, is the Halloween logo. The SPA and the
handbook each swap it in on 31 October by the viewer's local date, in their
own `src/lib/logo.ts`. The apps' marks never change. `brand/CREDITS.md`
records both sources. A new picture needs a licence that allows use in a
logo, and Pixabay's does not. The old
pixel-art fish was dropped over a copyright worry and does not go back in. The rest of the upstream marketing goes by config (no skeleton
files, no help or sign-up links, no "Powered by").
`admin-ui/themes/default.nix` is plain data every caller imports. The containers use
the host's network, so they answer on loopback — see
the gotcha about what that costs the `lanOnly` guard.

**The Vercel demo host** (`edge/vercel/`): a third Rust crate, outside the
flake, that runs the registrar's router as one Vercel Function with the
registry as one `jsonb` row in a Neon Postgres (tokio-postgres over rustls;
`DATABASE_URL` from Vercel's marketplace integration, loaded before and
upserted after every request) and two demo-only routes (`/status`,
`/status/traefik`) plus a static page. It exists for presentations and is
meant to be deleted afterwards: the only changes it needed in
`edge/registrar` are `server::build` (the router and reconciler without
the listener and the timer; `serve` calls it) and `Registry::{export,import}`
(a snapshot with ages, so the registry can travel between processes;
`import` applies the heartbeat TTL because no reconciler ran in between).
The tunnel, Traefik, the mesh and the market cannot run there, so on
that host `/cluster/join` and `/market/*` answer 503 and `/tunnel-pin`
404. `devenv.nix`'s `crates` list and CI lint/test it like the other two;
`nix build` never sees it. Its `tests/postgres.rs` is gated on
`LOSOS_TEST_DATABASE_URL` (CI's test job provides a Postgres service); the
rest of its suite runs on the in-memory store. Its second static page,
`public/find.html`, is the "find my box" flow: Chrome's Local Network Access
permission lets it read a box's `/setup/state.json` from the public origin,
which `modules/setup.nix` allows for exactly the origins in
`losos.setup.finderOrigins` (an nginx map, asserted by `nix/tests/setup.nix`),
never `*` — the document is LAN inventory.

**Edge federation and the box's path rule** (`handbook/docs/in-depth/edge-federation.md`,
`edge/registrar/src/relay.rs`, `modules/edge-gateway.nix`,
`modules/proxy.nix`): a user-hosted edge (a *spoke*) relays its boxes to an
official edge (a *hub*) with `POST /relay`; the hub lists the spoke as a
tenant with a `relayZone` and routes `<spoke>.<box>` with the spoke's token.
A spoke with `losos.edge.lan.openEnrolment` enrols unknown boxes
trust-on-first-use under `/var/lib/losos-registrar/enrolled/`; the option
asserts `lan.advertise`, never set it on a VPS. `losos.edge.gateway.enable`
is the preset the `losos-disk-edge-qcow2` image boots. On the box, `lososd`
picks the path (LAN edge, else the configured one, else none) and drives
`losos-tunnel-client` + `losos-registrar-announce` through
`/run/losos/edge-path.env` and the `/run/losos/edge-none` marker, so a box
with no edge in reach runs no tunnel; both files are on `/run`, so the
units dial the configured edge until the first scan, which is what
`nix/tests/edge-vm.nix` (no lososd) relies on. `nix/tests/edge-federation.nix` is the
three-VM acceptance test; it is not run by CI.

**The `losos.*` option namespace** (`options.nix`): all project-specific
knobs (`targetDrive`, `tpm.enable`, `sharingMyStorage`, `git.enable`,
`cloud.*`, `cluster.*` (mesh join, compute window), `shared.fscrypt.*`,
`upgradeFlakeUri`, `backend.package`,
`admin.{enable,port,apiPort,tokenFile,ui}`, `proxy.*` (appliance side of the
master proxy), `edge.*` (VPS side, consumed via the `nixosModules.edge` flake
output)) live
under `options.losos`, with defaults applied in `defaults.nix`. **Modules
never read bare `config.X`; they read `config.losos.X`.** This is the only
sanctioned place to add new options — earlier code wrongly declared options
inside `config` blocks.

**Hardening** (`hardening.nix`, `install` only, its kernel half from
losos-project/common's `hardening` module): `losos.hardening.*` is built from
KSPP primitives rather than wrapping an upstream profile, because there is none
left to wrap — `profiles/hardened.nix` was removed in 26.05 and
`linux_hardened` is now a `throw`. `hardening.enable` (default true) is the
layer that costs nothing: kernel params, sysctls, a module blacklist that also
blocks explicit `modprobe` (plain `boot.blacklistedKernelModules` does **not** —
it only stops alias autoloading), `boot.tmp.useTmpfs`, dbus-broker, and systemd
sandboxing on `nginx`/`lososd`. mDNS is systemd-resolved (`mdns.nix`,
`losos.mdns.*`, set by modules and kept off the Advanced pane), on every
physical interface and with LLMNR off; there is no Avahi. AppArmor is always on; three opt-in flags, `malloc`,
`nosmt` and `usbguard`, carry what can break something. Not imported by
`iso`: the live medium needs squashfs. `nix/tests/hardening.nix` asserts both halves,
including that nothing blocks the kernel surface rootless Docker, containerd
and Docker Swarm need.

**Online growth** (`grow.rs` + `losos.storage.fillPercent`): the LV deliberately
stops short of the whole volume group, so `/persist` — which *is* `/nix`, via
impermanence — can be grown without opening the box. `losos-ctl grow` runs
lvextend, then `cryptsetup resize`, then `resize2fs`, in that order, online.
The order is the whole correctness argument and the failure is silent, so it is
asserted against the *plan* in `grow.rs` and end-to-end in `nix/tests/resize.nix`.

**BIOS and the tty1 banner** (`losos.bios`, `modules/console.nix`): the
installer writes `losos.bios` into `install-target.nix` and asks nobody:
`--bios`/`--uefi` decides, then the medium's `losos.installer.firmware`
(`LOSOS_FIRMWARE` in an impure build), then whether `/sys/firmware/efi`
exists (`backend/installer-core/src/firmware.rs`). Booting the medium
therefore erases the disks with no key pressed, after a 10 s countdown any key
cancels (`backend/src/bin/losos-ctl/countdown.rs`; none over the network). BIOS
switches `boot.nix` to GRUB and adds an EF02 partition to the first drive in
`disko.nix`; the ESP stays `/boot` either way. `console.nix` replaces getty on
tty1 with a banner service showing the LAN IPv4 and `<hostName>.local`.

**Auto-upgrade + nightly reboot** (`updates.nix`): `system.autoUpgrade`
rebuilds from `losos.upgradeFlakeUri` at 03:00. The default,
`git+file:///etc/nixos#install`, only advances the system consistently and
does not pull new nixpkgs; set a `github:` URI to actually upgrade. **Both
rebuild paths are `--impure` on purpose** (`system.autoUpgrade.flags` and
lososd's `RebuildUnit::command`): the published tree carries neither this box's
`modules/install-target.nix` nor its `modules/overrides.nix`, so `flake.nix`
imports the live copies from `/etc/nixos` when it can read them, and only an
impure evaluation can. Drop the flag and a `github:` upgrade flips a keyfile
box to the TPM shape, forgets its drives and firmware mode, and resets every
setting. `builtins.pathExists` on an absolute path is `false` under pure
evaluation (not an error), so CI, `nix flake check` and the installer stay
pure and see the in-tree file or the defaults. `nix/tests/invariants.nix` pins
the flag.
`nix.gc` runs at 04:30 with `--delete-older-than 14d`, and `boot.nix` caps
both loaders at five generations: `/nix` *is* `/persist`, the ESP is 500 MiB,
and `linuxPackages_latest` lands a new kernel there most nights, so without
both the box fills itself up and the 03:00 switch fails on the bootloader
step. `nix/tests/invariants.nix` asserts both at eval time.

**The `#install` fragment is load-bearing.** Without it `nixos-rebuild`
resolves `nixosConfigurations.$(hostname)`, which this flake does not export
— it exports `iso` and `install` — so every nightly run died with "flake does
not provide attribute", silently, on a box with no shell to notice it from.
The daemon had it right all along (`io_backend.rs`, `/etc/nixos#install`);
only the NixOS-side default was wrong.

A separate `midnight-reboot.timer` reboots unconditionally at 00:07 with
`Persistent=true` to catch up if the box was off.

## Gotchas that bite silently

- **Three hardening settings are deliberately *not* applied**, and all three are
  on every checklist you will be tempted to copy from. `rp_filter` is `2`
  (loose), not `1` — strict drops the multicast replies that make an SSH-less
  box reachable. `user.max_user_namespaces`
  stays non-zero — zeroing it stops rootless Docker and Podman.
  `/tmp` is not `noexec` — nix builds execute there and the nightly unattended
  rebuild is the only self-repair path. `nix/tests/hardening.nix` asserts all three
  absent, so "fixing" one turns a test red instead of bricking a box.
- **`fileSystems."/tmp"` does not mount anything.** NixOS masks `tmp.mount`
  unless `boot.tmp.useTmpfs` is set, so the declaration silently produces no
  mount and `/tmp` inherits the root filesystem's options. Cost one VM-test
  round trip to find.
- **The allocator preload file is `/etc/ld-nix.so.preload`**, read by NixOS'
  patched loader — not the glibc-standard `/etc/ld.so.preload`, which never
  exists here. Asserting the standard path passes when the allocator is off and
  fails when it is on.
- **`losos-ctl grow` runs three commands and only the order is load-bearing.**
  `resize2fs` asks the LUKS *mapping* for its size, so running it before
  `cryptsetup resize` reads the pre-grow size, prints "Nothing to do!" and
  exits 0. And `lvextend -l 77` without the `+` is an absolute extent count,
  which *shrinks* a larger volume — under mounted ext4 that destroys it.
  `lososd` needs lvm2/cryptsetup/e2fsprogs on its unit `path` or the first
  step fails with "No such file or directory". The same applies to `curl`,
  which the store's lookups shell out to: `path` **replaces** PATH, so a
  binary left off that list is not on it by accident, and the failure surfaces
  to the owner as a feature that quietly never works. `nixos-rebuild` is on
  that list for the same reason: systemd-run resolves a bare command against
  the *caller's* PATH, so without it every Apply failed before the rebuild
  unit existed. And lososd must not get `ProcSubset=pid`: it hides
  `/proc/devices`, and vgs exits 4 without it. `nix/tests/invariants.nix` pins
  both.
- **The LUKS keyfile is hex text, and must stay NUL-free.** disko hands
  `passwordFile` to `luksFormat` as `<(echo -n "$(cat FILE)")`, a command
  substitution that drops NUL bytes and a trailing newline, while the initrd
  (`/crypto_keyfile.bin`) and `systemd-cryptenroll --unlock-key-file` read
  the file raw. The installer used to write 4096 random bytes, so the volume
  was formatted with one key and unlocked with another on practically every
  install; nothing reached that failure until `nix/tests/tpm.nix` enrolled the
  chip. `ensure_keyfile` now writes 2048 random bytes as 4096 hex characters.
  Don't "harden" it back to raw bytes, and don't put a newline in it.
- **The LUKS key file must not live under `/root` or `/home`.** `lososd` runs
  with `ProtectHome=true` — on purpose, so a compromised request handler cannot
  read either data domain — and that hides `/root` too. `cryptsetup resize`
  then fails with "Failed to open key file", *after* `lvextend` has already
  grown the volume. `/etc/keys/persist-keyfile` is the path everything agrees
  on: `disko.nix` formats from it, the installer keeps it inside `/persist`
  on both unlock paths, `daemon.nix` passes it as `LOSOS_LUKS_KEYFILE`, and
  `nix/tests/resize.nix` uses it rather than a fixture of its own, so they cannot
  drift apart unnoticed.

- **`lososd` is restarted mid-rebuild.** `nixos-rebuild switch` restarts the
  changed `lososd.service`, killing the watcher thread that was tracking the
  rebuild. `Daemon.startSupervisor` re-attaches on daemon startup: if
  `state.json` says `Building`, it spawns a fresh watcher for
  `losos-rebuild-<job>`. Without this the rebuild records `building`
  forever. Don't drop the re-attach.
- **The admin routes deny loopback on purpose** (`lanOnly` in
  `containers.nix`): master-proxy tunnel traffic reaches the front vhost *from
  127.0.0.1* (the tunnel client's `local`), so the LAN-only guard on `/`,
  `/assets/`, `/setup/` and `/api/` must not allow loopback — a
  `curl localhost/` on the box (or in a VM test) gets 403 by design. "Fixing"
  it with `allow 127.0.0.1` exposes the whole admin surface to the internet
  whenever `losos.proxy.enable` is on. Test against lososd's :8082 directly,
  or curl with a LAN source address.
- **Sign-in is LosOS Login (`losos-login`), over a people file lososd writes.**
  nginx asks LosOS Login (`modules/identity.nix`, `modules/login.nix`)
  before every `/api/` request and passes `Remote-User`, which lososd
  believes only from loopback with `LOSOS_IDENTITY=losos-login`. lososd
  alone writes `/var/lib/losos-identity/users.yml` (`backend/src/people.rs`),
  and `losos-login.service` starts only once it exists. A box that ran
  Authelia has its second factors carried over once by
  `losos-login-import` (`modules/login-import.nix`). A Bearer request skips
  LosOS Login and lososd checks the token itself, so the spare key opens
  the box while LosOS Login is down; keep that bypass and the dialog's
  spare-key path. `backend/sections.json` decides who may call what, for lososd and
  nginx alike; a route missing from it is admin only. `signin.rs` is left
  for the shape check of a password one of the owner's computers offers
  (`crate::devices`) and the LosOS Repos requests: never `curl -u`, and
  `signin::validate_candidate` checks shape only.
- **LosOS Cloud keeps answering app addresses.** `modules/cloud.nix`
  routes `/status.php`, `/remote.php/`, `/ocs/`, `/index.php/` and
  `/public.php/` to the same socket, and `/.well-known/{caldav,carddav}`
  redirect to `/remote.php/dav/`. A phone or desktop app signs in with its
  app password. Dropping a route strands those devices silently.
- **Hand-written widgets run in `/widget-frame/`, never in the admin page.**
  The owner's HTML/script (`backend/src/look.rs`, `GET/POST /api/look*`)
  is drawn by `<iframe sandbox="allow-scripts" src="/widget-frame/">`
  (`admin-ui/app/src/widgets/hand-frame.tsx`, page in
  `admin-ui/app/public/widget-frame/`). Two things are load-bearing: no
  `allow-same-origin` (the frame is an opaque origin with no token and no
  API), and the `~^/widget-frame/` arm of nginx's header map in
  `containers.nix`, the one path served under a permissive CSP. An
  `<iframe srcdoc>` or a `blob:` document would inherit the admin page's
  strict policy and refuse the inline script just the same, so don't
  "simplify" the frame into one. `nix/tests/front-vhost.nix` asserts the arm and
  that the strict policy still covers everything else.
- **The admin token is a credential, not a NixOS file.** `modules/credentials.nix`
  makes it at first boot and seals it as `admin-token` in
  `/etc/credstore.encrypted`; lososd reads `%d/admin-token`.
  `losos.admin.tokenFile` is only the old plaintext path, adopted once and
  deleted. Don't declare it as a store path.
- **Containers have no distinguishable source address.** The
  box's containers share the host's netns, so nginx sees them as `127.0.0.1` or the LAN IP. The old nspawn design relied on
  containers having their own subnet, and the `lanOnly` guard denied it first.
  That depth is gone: never write a `deny` rule for a container subnet, because it can't match.
- **The compute window is enforced on the edge, in the appliance's zone.** A
  box's Swarm node can only be labelled by a manager, and the edge's
  `losos-mesh-window` sets `losos.window=open|closed` on it
  (`modules/edge-mesh.nix`, the node found by the `losos.node` engine label of
  `docker-mesh`); windowed work is constrained to `open`, and a service paid
  around the clock is not. So the comparison happens on a machine that is not the owner's — an
  edge VPS running UTC against an appliance shipping `Europe/Berlin`. The zone
  therefore travels with the two bounds (`--window-tz`, `ComputeWindow.tz`) and
  the edge evaluates each node with `TZ="$tz" date`. Before that it read its own
  clock, and a 23:00–07:00 window entered in Berlin was enforced 00:00–08:00 in
  winter and 01:00–09:00 in summer, sliding an hour at each DST change — which
  handed strangers' pods the first hours of the owner's working day, the exact
  thing the feature exists to prevent. Don't hoist `now` back out of the
  per-node loop in `modules/edge-mesh.nix`: it is per-node because the zone
  is. lososd's node tending (`backend/docker-core/src/tend.rs`) keeps every label it does not
  set, `losos.window` included, and only undoes its own drain.
- **The market is the registrar's third opt-in.** `/market/*` (USDC and coins,
  `edge/registrar/src/market.rs`, `handbook/docs/in-depth/market.md`) answers 503 unless
  `losos.edge.market.enable`, and 403 unless `losos.edge.tenants.<id>.market`.
  `modules/edge.nix`'s `tenantsJson` hardcodes its attributes, so the `market`
  key must stay listed there or every trade silently 403s. A paid order is an
  entitlement: storage orders get a Swarm service and a volume on the
  seller's box (the volume is never deleted from the edge), compute is a
  ledger credit only. Listing and ordering are gated on what the seller's node already shares
  (`Sharing`, from the registry's compute windows) — the market monetises the
  mesh, it is not a second product. The admin UI reaches it through lososd's
  `/api/market*` relay (`backend/src/market.rs`), which answers 200
  `{available:false}` rather than 404 when the market is off, because the SPA
  latches a 404 as "route not served". Payments wait in escrow and move only
  with two of three keys (buyer's box, seller's box, the edge's releaser), so
  the registrar alone can move nothing; its RPC URLs and releaser key arrive
  by `LoadCredentialEncrypted=`, and a missing blob reads `unsealed` (503 for
  that network). The box sends its UUID (`backend/state-core/src/box_id.rs`, a SHA-256
  derivative of the recovery code — never the code itself) with its payout
  address and coin keys.
- **Any edge opens sharing; only an *official* edge opens the market.**
  lososd scans for edges (`backend/src/edge.rs`: DNS-SD `_losos-edge._tcp`,
  plus an opt-in `losos.proxy.registrarUrl` when set, `/health` probed) and refuses to turn
  `sharingMyStorage`/`cluster.enable` on with none in reach (409
  `edgeRequired`; enable-only, so a box can always leave). A sharing box
  that then finds no edge for `losos.proxy.pauseSharingAfter` (600 s) turns
  `sharingMyStorage` off itself and back on a minute after one answers
  (`edge::OutageClock::step`, `State::sharing_paused_at`, `/api/edge`'s
  `sharingPausedAt`); only its own pause is undone, and a box that never
  reached an edge while sharing (the shared side's VM tests) is never
  paused. On top of that,
  each answering edge is checked as an open gateway (`GET /passport?nonce=`,
  `POST /passport/attest`; `backend/access/src/gateway/check.rs`, the edge's
  half `edge/registrar/src/gateway.rs`, `losos.edge.passport.enable`) and
  counts as official only if its owner's OpenPGP passport holds, its TPM's
  endorsement certificate chains to `losos.proxy.gateways.tpmRoots`, its
  quote over PCRs 4, 11 and 15 shows a published image
  (`losos.proxy.gateways.images`) and the settings it measured at boot, and
  those settings pay LosOS's 2% to `losos.proxy.gateways.payouts`. The
  market relay refuses everything else (`{available:false,
  reason:"noOfficialEdge"}`, 409 `officialEdgeRequired`); proof of
  tampering disables the edge on that box for good
  (`/var/lib/losos/gateways.json`). `nix/gateway/images.nix` and
  `payouts.nix` are **empty on purpose** until the image and the addresses
  are published: nothing official, market off. There is no root key.
  `nix/tests/open-gateway.nix` is the VM tests' fixture (a throwaway TPM
  maker, swtpm EK certificates, passports). `losos-registrar provision
  {whoami,token}` (`edge/registrar/src/provision.rs`) runs **on the
  operator's own machine** behind GitHub's OAuth device flow (public client
  id only, no secret) and refuses unless the account's *numeric id* is in
  `edge/registrar/operators.json`, which is compiled into the binary. The
  box runs no CI runner, and
  `docs/provisioning/edge-identity/README.md` is the operator runbook. The
  operator's machine has no Nix store, so `.#losos-registrar-static`
  (`pkgsStatic`, musl, the same vendored crates) is the binary for it: CI's
  `publish-tool` job pushes it to GHCR as `images:<channel>-x86_64`
  (`losos-registrar` + `SHA256SUMS`, one layer each) and the proxy serves
  it at `/updates/<channel>/x86_64/<file>`, the one route of the LosOS
  Desktop proxy that hands out plain files; the runbook has the curl line.
- **`system.stateVersion = "26.11"` is set-once** — matches the nixos-unstable
  this flake tracks; don't change it.
- **The `result` symlink is a `nix build` artifact** (pointing into
  `/nix/store`), gitignored, never committed.
- [ ] `devenv test` passed, not only `nix build`?
- [ ] No new file over 200 lines, no baselined file grew, no `allow` or `expect` on a clippy lint?
- [ ] New persistent path listed in `impermanence.nix`?
- [ ] New option declared under `options.losos`, default in `defaults.nix`?
- [ ] New binary lososd calls added to the unit `path`?
- [ ] VM tests run locally if the installer or control plane changed?
- [ ] CI and `devenv.nix` still in step; the three nixpkgs pins agree?
- [ ] Docs changed in `handbook/`, in every language the page has?
- [ ] Commit message carries no trailer and no session link?
- [ ] PR body follows the template; screenshots, or "No visible change." and why?
