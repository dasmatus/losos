# The map

One page that says what is where, for the first hour in this tree. The
details are in [development.md](development.md), the recorded decisions
in [decisions/](decisions/), the box's trust boundaries in
[security-model.md](security-model.md); this page only says where things are
and which gate checks them.

## The two systems

`flake.nix` builds the NixOS configurations out of the modules in
`modules/`:

- `install` (and `iso`, its installer medium): the appliance on the mini-PC. No
  SSH and no login shell; lososd is the control plane, and every change an owner
  makes ends in `POST /api/apply`, which writes Nix and rebuilds.
- `edge-gateway`: the edge VPS side — the registrar's mesh, the server end of
  the tunnel.
- `edge-gateway-pc` (and `iso-edge-gateway`, its installer medium): the same
  gateway on a PC, `nix/edge-installer/`.

The VM tests under `nix/tests/` boot both for real; the flake exports them
as `checks`, and `devenv shell vm-tests` runs them.

## The Rust

One Cargo workspace ([why](decisions/0003-one-cargo-workspace.md));
[`crates.json`](../crates.json) says which gates cover each crate, and
devenv and the git hooks take their crate lists from it. CI keeps its own
list in `ci.yml`.

| Crate | Is | Used by |
|---|---|---|
| `backend` | `lososd`, the control plane; `losos-ctl`, its command-line program | the appliance |
| `backend/access` | the terminal envelope: OpenPGP, signed calls, tokens | `backend`, `edge/registrar`, `edge/vercel`, `admin-ui/tui`, LosOS Desktop (by git) |
| `backend/access-core` | the rules it uses, `no_std`: tokens, the sealed call, a gateway's checks | `backend/access`, which re-exports them |
| `backend/cloud-core` | LosOS Cloud's rules, `no_std`: WebDAV, CalDAV, search, notes, photos, the link between boxes | `backend` |
| `backend/convert` | number conversions without `as`, `no_std` | `backend`, `backend/cloud-core` |
| `backend/db` | the tables of the box's services on Turso's engine, and the copy a backup takes | `backend`, the backup |
| `backend/office-core` | LosOS Office's rules, `no_std`: packages, imports, folder ids | `backend` |
| `backend/search-core` | the rules of the search inside files, `no_std` | `backend` |
| `backend/handbook-core` | which parts of the box's handbook belong to a question, for Ask AI and LosOS Tag, `no_std` | `backend` |
| `backend/workbook-core` | LosOS Sheets' file formats, `no_std`: Excel, CSV, ODF | `backend` |
| `backend/apps-core` | an app's rules, `no_std`: its Compose file, its stack, names and ports | `backend`, `backend/store-core` |
| `backend/store-core` | the Store's rules, `no_std`: catalogues, installs, templates | `backend` |
| `backend/docker-core` | the Swarm's rules, `no_std`: joining, promoting, pruning, the lock | `backend` |
| `backend/repair-core` | the rules of repairing a broken service with OpenCode, `no_std`: which images count as public, what is sent, what may change, the limits | `backend` |
| `backend/windows-core` | the Windows shares' rules, `no_std`: Samba's files, who loses a share | `backend` |
| `backend/secure-chat-core` | the encrypted chat bridge's checks, commands and answers, `no_std` | `backend` |
| `backend/edge-path` | the edge path rule lososd ships to the edge | `backend`, LosOS Desktop (by git) |
| `backend/chat-core` | the rules of Chat, moderation and app sign-in, `no_std` | `backend` |
| `backend/mail-core` | the rules of Mail: JMAP, drafts, setup, key discovery, `no_std` | `backend` |
| `backend/ai-core` | the rules of the AI switches, Build with AI and LosOS Tag, `no_std` | `backend` |
| `backend/visibility` | private, internal or public, `no_std` | `backend`, `backend/ai-core`, `backend/forge-core` |
| `backend/installer-core` | the installer's rules with no I/O, `no_std`: screens, unlock, target file | `backend` |
| `backend/edge-core` | what the box concludes about edges, `no_std`: the browse, the gates, the pause rule | `backend` |
| `backend/market-core` | the box's half of the market, `no_std`: the operations, their checks, its escrow and coin keys | `backend` |
| `backend/mesh-core` | what boxes sign for each other, `no_std`: the mesh's configuration, vouched people | `backend` |
| `backend/agents-core` | the API as MCP tools, `no_std`: the catalogue and the grants | `backend` |
| `backend/wire-core` | what the web API reads out of a request and says when it refuses, `no_std` | `backend`, `backend/admission-core` |
| `backend/gateway-core` | the edge gateway's administrators and the people it keeps for its boxes, `no_std` | `edge/registrar` |
| `backend/admission-core` | who may call which route, wrong tries, the audit line, `no_std` | `backend` |
| `backend/host-core` | arguments and output of git, curl, disk and systemd-run commands, `no_std` | `backend` |
| `backend/owner-core` | schizo mode's wipe orders and the claim's receipt, `no_std` | `backend` |
| `backend/password-rules-core` | the language of an administrator's password rules on Rhai, `no_std` | `backend`, `admin-ui/tui`, and the web UI as wasm |
| `backend/editor-core` | what a code editor asks of a language and is told, `no_std` | `backend/{password-rules,code-help,settings-help,formula-help,lsp}-core`, `admin-ui/tui` |
| `backend/script-check-core` | the mistakes in a mini-app or a widget's script, found with oxc, `no_std` | `backend`, `backend/code-help-core` |
| `backend/settings-help-core` | help while settings, JSON files and shell commands are written, `no_std` | `admin-ui/tui`, and the web UI as wasm |
| `backend/code-help-core` | help while widgets, mini-apps and pages are written, in the links and tags of notes and wiki pages, and in the code blocks of documents, `no_std` | `admin-ui/tui`, and the web UI as wasm |
| `backend/yaml-help-core` | help while Mesh CI workflows, Compose files and cloud-init are written, `no_std` | `admin-ui/tui`, `backend/code-help-core` |
| `backend/formula-help-core` | help while the formulas of Sheets and of papers are written, `no_std` | `admin-ui/tui`, and the web UI as wasm |
| `backend/code-hints-core` | which files of a repository a language server is given, and the crates in them, `no_std` | `backend`, `nix/rust-analyzer-web` |
| `backend/lsp-core` | the Language Server Protocol over those languages without its streams, `no_std` | `admin-ui/tui` |
| `backend/graph` | the GraphQL engine: a schema whose fields each call a route | `backend`, `edge/graph`, `edge/registrar` |
| `backend/state-core` | the rules of a box's state, settings, options, disks, backups, mesh and configuration repository, `no_std` | `backend`, `backend/{edge,market,mesh}-core` |
| `backend/states` | every state and status word as one enum, `no_std` | `backend`, `backend/{state,ai,forge}-core`, `edge/registrar` |
| `backend/plugins` | the plugin SDK and one crate per area (virtual workspace) | lososd loads them as wasm components |
| `edge/graph` | the edge's GraphQL schema and the requests boxes make with it | `backend`, `edge/registrar`, `edge/vercel` |
| `edge/registrar` | the master-proxy registrar: orders, the market, passports | the edge |
| `edge/vercel` | the registrar's Vercel demo host | Vercel builds it; linted and tested here |
| `edge/contracts/solana` | the escrow program | the registrar settles through it |
| `admin-ui/tui` | `losos`, the terminal client | you, from your own machine |
| `admin-ui/lab/core` | LosOS Diagrams' model in wasm | the Diagrams page |
| `admin-ui/app/src-tauri` | the LosOS app's Tauri 2 desktop shell | built by `.github/workflows/native-app.yml` |

losos-mdx (Markdown and MDX to sanitized HTML) and losos-sheets-core (the
Sheets formula grammar) are in losos-project/common (`crates/mdx`,
`crates/sheets-core`) and are taken by git; their browser builds are
`.#losos-mdx-wasm` and `.#losos-sheets-wasm`.

The Sheets data model and the `.sheets` format are recorded in
[decision 0002](decisions/0002-sheets-data-model.md), and the engine the
workbooks are on in the decision on Turso and rqlite.

## Where to make a change

| You are changing | It is in | Its gate |
|---|---|---|
| an appliance service or option | `modules/*.nix` | the VM test that boots it (`nix/tests/`), `check-eval` |
| a lososd route ([steps](graphql.md#add-a-lososd-route)) | `backend/plugins/` for a new one, `backend/src/` for most, permissions in `backend/sections.json`, its AI tool in `backend/agents.json`, its GraphQL field in `backend/graphql/` | `backend`'s tests, the `discovery` and admin VM tests |
| a LosOS Cloud or Office route ([steps](graphql.md#losos-cloud-knowledge-bases-and-office)) | `backend/src/cloud/`, `backend/src/office/`, its field or `kept.json` line in `backend/graphql-{cloud,kb,office}/` | `backend`'s tests, `nix/tests/cloud.nix`, `nix/tests/notes.nix` |
| a LosOS Repos or Wiki route ([steps](graphql.md#add-a-losos-repos-route)) | `backend/src/forge/`, its GraphQL field in `backend/src/forge/graph/schema/` | `backend`'s tests, `nix/tests/repos.nix` and `wiki.nix` |
| an admin page or pane | `admin-ui/app/src/` | Playwright (`bun run test:browser`), the `ui` lane |
| a `losos-ctl` command | `backend/src/bin/losos-ctl.rs` | `backend`'s tests, the `ctl` lane |
| the installer or boot path | `backend/src/installer*`, `modules/installer.nix`, `modules/disko.nix` | `nix/tests/iso-install.nix` (the real install), the `install` lane |
| the terminal client | `admin-ui/tui/` | its TLS suite, `test-tui` |
| the edge | `edge/registrar/`, `modules/edge*.nix` | the registrar's regtest suites, the gateway tests |
| the escrow | `edge/contracts/` | `test-solana-escrow`, `test-evm-escrow` |
| the handbook an owner reads | `handbook/docs/` | the handbook build, the `handbook` lane |
| developer notes | `docs/` | nothing builds it; only the review checks it |

The lane table is `.github/scripts/ci-changes.ts`; the git hooks pick the
same lanes for the files you touch, so what passes locally is what CI
runs.

## The habits

- Comments explain why, not what; the gotchas in
  [development.md](development.md) each name the test that fails when someone
  "simplifies" them away.
- A regression gets a VM test, the way the `notshared`/`shared` boundary
  got `nix/tests/impermanence.nix`.
- The lists a gate iterates are read from the thing they iterate
  (`flakeAttrs` in devenv.nix, [`crates.json`](../crates.json)), so a new
  entry cannot be forgotten in a hand-typed copy.
