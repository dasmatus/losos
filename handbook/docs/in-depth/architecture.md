---
title: Architecture
sidebar_position: 9
mdx:
  format: md
---

# Architecture

![The Overview, the admin page that nginx serves and lososd answers for.](../img/overview.png)

## Systems in the flake

| Output                        | What                                             |
| ----------------------------- | ------------------------------------------------ |
| `nixosConfigurations.iso`     | Live installer ISO (`options`, `disko`, `installer`) |
| `nixosConfigurations.install` | The installed appliance (all modules)            |
| `nixosModules.edge`           | The VPS side of the [edge gateway](master-proxy.md) and mesh |

All project options are defined under `losos.*` in `modules/options.nix`, with
defaults in `defaults.nix`. Modules read `config.losos.*`.

## Impermanence

`/` is a tmpfs. `/persist` is LUKS-encrypted ext4. `impermanence` bind-mounts
these from `/persist`: `/nix`, `/var`, `/etc/ssh`, `/etc/keys`,
`/etc/nixos`, the two data homes and `machine-id`.

:::warning[Unlisted state is lost on reboot]
**Anything not on that list is lost on reboot.** Add new state to
`modules/impermanence.nix`.
:::

## Control plane

| Component      | Role |
| -------------- | ---- |
| `lososd`       | Root systemd daemon (Rust). Sole writer of `/var/lib/losos/state.json`. D-Bus service `org.losos1` and a token-authenticated JSON API on `127.0.0.1:8082`. |
| `losos-ctl`    | CLI that forwards each subcommand to `lososd` over D-Bus. `losos-ctl install` runs standalone on the ISO. |
| `losos-admin-ui` | React + Tailwind SPA bundled by Bun, served by nginx, which proxies `/api/*` to `lososd`. |

Rebuilds run as transient systemd units (`losos-rebuild-<job>`).
`nixos-rebuild switch` restarts `lososd`, so on startup it re-attaches to any
rebuild still recorded as `building`.

See [`backend/README.md`](https://github.com/dasmatus/losos/blob/main/backend/README.md)
for the crate layout and [`backend/schema.json`](https://github.com/dasmatus/losos/blob/main/backend/schema.json)
for the wire format.

## Workloads

LosOS Cloud (`modules/cloud.nix`, `backend/src/cloud/`) and LosOS Repos
(`modules/repos.nix`, `backend/src/forge/`) are services of their own on the
host, each listening on a Unix socket only nginx may open. Rootless Docker
runs one daemon per account (`notshared`, `shared`, `kindashared`); apps
installed as `shared` run on the `shared` account's daemon while the box
shares its disk with a mesh. Docker Swarm is the sole mesh and container
orchestration layer, with its built-in routing mesh, load balancer and the
encrypted `losos-mesh` overlay network, and Hivemind pools storage over it.
nginx listens on the box's web ports and routes by path. Traefik listens on the
installed apps' LAN ports (`losos.apps.ports`) and reads each app's route
from the labels on its containers.

## Repository layout

```
admin-ui/app/            the admin SPA
admin-ui/tui/            losos, the terminal client (Rust)
admin-ui/lab/            LosOS Diagrams' core and canvas (Rust, WebAssembly)
admin-ui/themes/         LosOS Cloud and LosOS Repos: themes on the SPA's tokens.css, logos, names
admin-ui/design-system/  dev-only tokens and React wrapper; not shipped
backend/                 lososd + losos-ctl (Rust)
edge/registrar/          the edge registrar (Rust)
edge/vercel/             the registrar as one Vercel Function, for demos
edge/contracts/          the payment and escrow contracts (Solidity)
modules/                 NixOS modules; options in options.nix
nix/                     packages, images and build helpers
nix/tests/               NixOS VM tests
docs/                    security model, developer notes, design specs and plans
handbook/                this handbook (Docusaurus)
```

:::note[The compressed form of this page]
`.claude/CLAUDE.md` in the repository is the compressed form of this page, and it
lists the mistakes that cause failures without an error message.
:::

## In depth

One paragraph per mechanism: why each part is where it is, and what a
well-meant change there breaks.

**Two NixOS systems share one module set** (`flake.nix`).

- `iso` is a minimal live ISO. It includes the `disko` layout so it can
  format the target disk and enrol encryption keys, and imports only
  `options.nix`, `disko.nix` and `installer.nix`.
- `install` is the system installed on disk. It imports everything:
  `options`, `configuration`, `impermanence`, `disko`, `boot`, `services`,
  `cloud`, `containers`, `daemon`, `overrides`, `updates`, `defaults`. The flake passes `specialArgs.self = self` so `defaults.nix`
  can reach `self.packages.${system}.{losos-ctl,losos-admin-ui}` and wire in
  the control plane and the admin UI.

**Stateless by impermanence** (`impermanence.nix`, `disko.nix`, `boot.nix`).
The root is tmpfs. `/persist` is LUKS-encrypted ext4 with the `encrypt`
feature, because fscrypt needs it and btrfs cannot provide it. Only the
directories in `environment.persistence."/persist".directories` are kept across
a reboot: `/nix`, `/var`, `/etc/ssh`, `/etc/keys`, `/etc/nixos`,
the two data homes and `machine-id`. **Anything new that must be kept across a
reboot goes on that list**, or it is lost on the next boot without an error.
`/persist` is `neededForBoot`, so the impermanence bind mounts resolve before
the sysroot is populated.

The installer always formats the volume unattended, from a random keyfile it
generates at `/etc/keys/persist-keyfile`. Unlock is TPM2 by default
(`losos.tpm.enable = true`). Right after `disko`, the installer runs
`systemd-cryptenroll --tpm2-device=auto --tpm2-pcrs= --unlock-key-file=…`, so
the initrd contains no secret and the keyfile stays only inside `/persist` as
the recovery slot, which `losos-ctl grow` authenticates with. There is no PCR
binding because the box updates itself unattended and has no shell to
recover from a lockout.

Where the installer medium has no `/dev/tpmrm0`, or when the keyfile is chosen
on the installer's screen, the box is in keyfile mode. `install-target.nix` sets
`tpm.enable = false`, and the keyfile goes into the initrd as
`/crypto_keyfile.bin`, on the unencrypted ESP. The two crypttab shapes
exclude each other: systemd-cryptsetup given a key file *and* `tpm2-device=`
reads the file as a sealed blob. `nix/tests/invariants.nix` pins the default and
checks that the TPM path declares no initrd secret. `nix/tests/tpm.nix` boots it
end to end under swtpm.

A remote `github:` upgrade URI evaluates a tree without
`install-target.nix`. So `flake.nix` prefers the live
`/etc/nixos/modules/{install-target,overrides}.nix` whenever it can read
them, and both rebuild paths (`updates.nix`, `supervisor.rs`) pass
`--impure` for that. See the auto-upgrade paragraph below.

**Two isolated data domains, no shell** (`configuration.nix`). `notshared`
(uid 1000) is the owner's account in LosOS Cloud. `shared` (uid 1001) owns the storage contributed
to the mesh. Both homes are mode `700`, each with its own primary group, so
neither user can read the other's files. `isNormalUser` without an explicit
`group` puts both in `users`, and a `750` home then grants that group r-x.
That broke the isolation without an error until `nix/tests/impermanence.nix`
detected it. Neither user has a password, and `services.openssh.enable = false`.
The only configuration changes reachable from the running box go through the
admin UI: the Local or Mesh storage toggle, **join the compute mesh**, and
**share my compute when I sleep**.

**The lososd daemon, the losos-ctl facade, and the admin endpoint**
(`modules/daemon.nix`, `backend/`, `admin-ui/`). The privileged logic lives
in `lososd`, a root systemd daemon in Rust (`backend/`, one crate with two
binaries; zbus for D-Bus, actix-web for HTTP, clap for the CLI). The bus
listener and the rebuild supervisor run on a tokio runtime. The HTTP server
runs on its own thread under an actix `System`; keeping the two runtimes
separate avoids blocking one with the other.

lososd owns `/var/lib/losos/state.json` as its sole writer, with atomic
temp-and-rename writes. It exports one method per subcommand on the system
D-Bus (bus `org.losos1`, path `/org/losos1`, interface `org.losos.Control1`)
and serves a Bearer-authenticated JSON HTTP API on
`127.0.0.1:${losos.admin.apiPort}` (default 8082). Rebuilds run as
`systemd-run` transient units (`losos-rebuild-<job>`). A watcher thread polls
the unit and records done or failed. It re-attaches after a daemon restart,
which happens because `nixos-rebuild switch` restarts lososd itself in the
middle of a rebuild.

lososd's work is being moved into plugins (`backend/plugins/`). Each plugin is a
WebAssembly component run by Wasmtime inside lososd that answers the API
routes listed in its manifest. Plugins have no WASI; files, programs,
systemd units, HTTP, locks and timers are host calls that lososd checks
against the manifest, so a plugin reaches only the paths, programs and
endpoints it declares. Sign-in, the sections in `backend/sections.json` and
D-Bus stay in lososd.

Each call runs in a fresh instance with a memory cap and a deadline, so a
plugin that loops or panics returns a single 500 without affecting the
daemon. lososd loads plugins only from `losos.backend.plugins`, a directory
in the Nix store (`.#losos-plugins`), and refuses to start if the directory
or any file in it is outside the store, writable, not owned by root or on a
read-write mount. So far, the look (background picture and widgets) and
sidebar pins are plugins; `nix/tests/plugins.nix` boots them.

`losos-ctl` is a thin facade CLI. It keeps the old subcommands and JSON
output (`state`, `change --mode`, `status`, `settings`, `apply` (stdin),
`factory-reset`; `--json` is a no-op) and relays each call to lososd over
D-Bus. `losos-ctl install` stays local, because the ISO installer runs as
root and needs no bus.

The admin UI (`admin-ui/app/`, packaged as `losos-admin-ui` with
Bun) is a React 19 and Tailwind v4 SPA, bundled by Bun, on real paths
(`/`, `/apps`, `/storage`, `/mesh`, `/settings/<pane>`). Its built `dist/`
**is** the front nginx vhost's document root, served with
`try_files $uri $uri/ /index.html`. Without that line every deep link and
every reload is a 404. The vhost proxies `/api/*` to lososd's loopback API.
The SPA replaced a pair of plain-JS pages, `dashboard/` and `settings/`. Any
reference to those, or to `/ds/` or `/common.js`, is stale.

The SPA's basic components (`admin-ui/app/src/components/ui/`) are shadcn/ui
components in the box's colours. `components.json` points the shadcn CLI at
`src/styles/index.css`, which maps shadcn's colour names onto `tokens.css`.
`accent` and `muted` are left unmapped because the app already uses both
names for something else.

The admin page's `style-src 'self'` decides which variant each component
comes from. Verified in Chromium, it allows React `style` props and every
other CSSOM write, but refuses `setAttribute("style")` and any `<style>`
element a library creates at runtime. sonner renders unstyled unless its
shipped `styles.css` is imported into the bundle. Radix's scroll lock
(react-remove-scroll) does nothing at all, so nothing modal is Radix. The
Sidebar and its sheet, tooltip and folds come from shadcn's *base* registry
on Base UI, whose scroll lock uses CSSOM. The Switch is shadcn's React Aria
variant (`react-aria-components`), which `SwitchRow` lays into settings rows
as shadcn's "Switch with a description" Field. Only the confirmation Toast is
Radix, and it needs no scroll lock. Dialog stays on the native `<dialog>`.
`tests/app.browser.ts` serves the real CSP header and fails on any new
violation, so a check fails after a library swap that injects styles.

The command layer is written against a `Losos` effect trait with a real
implementation (`io_backend`) and an in-memory one (`fake`), so the state
machine is unit-tested with no filesystem. The installer repeats the pattern
with `Install` and `plan_install`. Its plan is data, so a test asserts the
order of the destructive steps without formatting anything. The wire
contract is `backend/schema.json`. Set `losos.backend.package = null` to run
without the daemon.

**Every option on one pane, and the configuration in LosOS Repos**
(`nix/options-doc.nix`, `modules/config-repo.nix`,
`backend/state-core/src/options.rs`, `backend/src/config_repo.rs`,
`admin-ui/app/src/screens/settings/pane-advanced.tsx`, `pane-history.tsx`).
At build time the `losos.*` declarations are written to
`/etc/losos/options.json`: name, editor kind, default, description, the
running value, and the danger and read-only flags. lososd joins the current
`overrides.nix` into it at `GET /api/options`, and the Advanced pane draws a
typed editor per row.

`classify` in the Nix file checks every declaration. A declaration with a type
it does not know is a `throw`, so the eval job fails and the pane never shows an
empty row. `tests/advanced.browser.ts` renders the real document
(`nix/tests/admin-ui.nix` passes the `losos-options-doc` check) and fails on any
row the pane cannot draw. `POST /api/apply` checks each line against the
document (`check_body`). It refuses undeclared keys, read-only ones
(installer-fixed values, packages), ill-typed values and any `${`, and names
the key it refused.

Every apply, mode change and reset is a commit in `/etc/nixos`, the
repository the installer made. A reconciler thread in lososd polls every
30 s. It creates the admin's LosOS Repos account (`notshared`, an
administrator) and a private `losos-config` repository, with the admin token
LosOS Repos writes on its first start (`/var/lib/losos-repos/admin-token`). It
pushes when LosOS Repos is behind. When a clone has pushed ahead, it
fast-forwards, checks the new `overrides.nix` the same way, and rebuilds. It
reports a diverged history and never changes it. This uses **no CI runner**.

The Advanced pane links the fifteen settings the other panes own instead of
editing them twice. `OWNED` in `admin-ui/app/src/lib/option-value.ts` and
`OWNED_NAMES` in `lib/api.ts` are that list, and `buildOverridesNix` filters
extras against it so the file never contains a key twice. Two parser facts
matter here. `Line::assignment` in `overrides/line.rs` cuts a value at the first `#`
*outside* quotes; it used to cut inside them, which cut off part of the default
`upgradeFlakeUri`. And a list is one `[ "a" "b" ]` line, strings only.

**Workloads and the web ports** (`modules/containers.nix`,
`modules/cluster.nix`, `modules/cloud.nix`, `modules/repos.nix`).
systemd-nspawn and the old app modes have been removed. LosOS Cloud and LosOS
Repos run on the host, each as its own user, while rootless Docker runs one
daemon per account (`notshared`, `shared`, `kindashared`) for the box's apps.
nginx listens on ports 80 and 443, routes by path on `<hostName>.local`
(`/cloud/`, WebDAV/CalDAV/CardDAV and `/repos/`) and serves the admin SPA on the
same vhost.

Apps installed as `notshared`, along with the box's own apps, run on the
`notshared` rootless daemon (add-ons run on Podman as `notshared`; see
`modules/apps/` and [App format](app-format.md)), so a box that shares
nothing needs no mesh. Traefik (`losos-traefik`, running as its own user)
exposes each installed app on a LAN port from `losos.apps.ports`. The
box writes one route file per app for it, and no container engine's API is
open to Traefik. Traefik's API and Prometheus metrics answer on
`127.0.0.1:${losos.apps.traefikPort}` (8089), where lososd's statistics
plugin polls them once a minute for `GET /api/statistics`.

**LosOS Cloud's API** (`backend/src/cloud/graph/`, schema in
`backend/graphql-cloud/`). The pages ask `/cloud/api/graphql` for their data.
Each root field names one of the service's own routes and calls it inside the
process, as the person who asked, so the route alone decides what they may
do. From outside, those routes answer 404. The ones that stay open are listed
in `kept.json` with a reason: file and picture bytes, uploads that import a
file, exports, and the live editor's WebSocket. Knowledge bases answer at
`/kb/api/graphql`, and one published for anyone needs no sign-in. The folder
in `losos.office.folder` answers at `/office/api/graphql`, on the local
network only. When a route refuses a field, the response is HTTP 200 and
`errors[].extensions.status` holds the route's status. LosOS Cloud and the
Office folder answer 401 when nobody is signed in. WebDAV, CalDAV, CardDAV
and the addresses the desktop and phone apps know are not part of this:
those programs speak only these standards.

**LosOS Repos** (`modules/repos.nix`, `backend/src/forge/`, the `losos-repos`
binary of lososd's crate). The box's Git server, as its own user. git's
smart HTTP (`git-upload-pack` and `git-receive-pack --stateless-rpc`,
protocol v2 included) streams both ways, accounts, tokens and repository
records are one file that Turso's engine reads and writes inside the
server, and repositories are bare under
`/var/lib/losos-repos/repositories/<owner>/<name>.git`. It listens twice:
on `/run/losos-repos/http.sock`, which only nginx may open and the only place it
accepts the person LosOS Login names in the `X-Losos-Cloud-*` headers,
and on `127.0.0.1:3000` for tokens only, where lososd keeps the
configuration repository and makes computers' tokens. A token is stored as
its SHA-256 and has scopes. Issues, pull requests, comments, labels
and attachments are stored in the same file. Pages and programs read and
change all of it with GraphQL, posted to `/repos/api/graphql`. A few plain
addresses stay under `/repos/api/v1/`: the version, attachments, a wiki's
pictures, the calendar feeds and the sign-in with a Matrix account.

`admin-ui/design-system/` (`tokens.css` and `losos.css`, plus a `react/`
wrapper package for claude.ai/design) is dev-machine-only and no longer
served at all. The shipped SPA has its own palette in
`admin-ui/app/src/styles/tokens.css`, which `index.css` republishes as
Tailwind v4 theme keys. The design system stays out of the Nix closure
because the source *root* of `losos-admin-ui` is `admin-ui/app`. That is a
stronger guarantee than the `design-system` name filter it replaced, which a
rename would have broken.

**One look across the admin pages, LosOS Cloud and LosOS Repos**
(`admin-ui/themes/`). LosOS Cloud and LosOS Repos are pages of the admin UI's
own build (`admin-ui/app/cloud/`, `admin-ui/app/git/`), so they use the same
components and `tokens.css`. `tokens.css` stays plain CSS so LosOS
Login's theme ships it byte for byte as `losos-tokens.css` and maps its own
variables onto it, so a colour changed there changes in all of them.

The web UI's typeface is Slop Sans, an Inter under the SIL Open Font License
that underlines stock English phrases by itself. `nix/slop-sans/` takes the
pinned release, adds the medium and semibold weights it lacks and leaves out
the tables that score a whole passage. `src/styles/type.css` loads the three
files from `/assets/` and leaves the red line out of printed pages. The sign-in
page reads the same files under `/auth/fonts/` (`modules/slop-sans.nix`).

Owners see the two apps as **LosOS Cloud** and **LosOS Repos**. Both get logos
drawn from `admin-ui/themes/brand/`. `marks.py` wraps
`salmon.png`, a live coho salmon cut out of a NOAA Fisheries photo that
losos-project/common keeps for LosOS and LosOS Desktop alike, into the
SVGs and copies it to the SPA and the handbook. The build renders every PNG
and the `.ico` from those. On 31 October, by the viewer's own date, the admin
pages and the handbook show `plate.png` instead, a plate of salmon from
Matus's own photo. `brand/CREDITS.md` says where both pictures come from.
The old pixel-art fish was dropped over a copyright worry and does not go
back in. The rest of the upstream branding is removed by config (no skeleton
files, no help or sign-up
links, no "Powered by").

`admin-ui/themes/default.nix` is plain data that every caller imports. The
workload containers use the host network (rootlesskit's pasta namespace, with
no bridges), so they answer on loopback. The note in `.claude/CLAUDE.md` about
the `lanOnly` guard explains the drawback.

**The Vercel demo host** (`edge/vercel/`). A third Rust crate, outside the
flake, that runs the registrar's router as one Vercel Function. The registry
is one `jsonb` row in a Neon Postgres (tokio-postgres over rustls), with
`DATABASE_URL` from Vercel's marketplace integration, loaded before every
request and upserted after it. It adds two demo-only routes (`/status`,
`/status/traefik`) and a static page. It exists for presentations and is
meant to be deleted afterwards. It needed only two changes in
`edge/registrar`. `server::build` returns the router and reconciler
without the listener and the timer, and `serve` calls it.
`Registry::{export,import}` is a snapshot with ages, so the registry can be
passed between processes, and `import` applies the heartbeat TTL because no
reconciler ran in between.

The tunnel, Traefik, the mesh and the market cannot run there, so on
that host `/cluster/join` and `/market/*` answer 503 and `/tunnel-pin`
404. `devenv.nix`'s `crates` list and CI lint and test it like the other two
crates. `nix build` does not build it. Its `tests/postgres.rs` runs only when
`LOSOS_TEST_DATABASE_URL` is set, which CI's test job provides with a
Postgres service. The rest of its suite runs on the in-memory store.

Its second static page, `public/find.html`, is the "find my box" flow.
Chrome's Local Network Access permission lets it read a box's
`/setup/state.json` from the public origin. `modules/setup.nix` allows
exactly the origins in `losos.setup.finderOrigins` (an nginx map, asserted by
`nix/tests/setup.nix`), never `*`, because the document is LAN inventory.

**The `losos.*` option namespace** (`options.nix`). All project-specific
settings are under `options.losos`, with defaults in `defaults.nix`:
`targetDrive`, `tpm.enable`, `sharingMyStorage`, `git.enable`,
`cloud.*`, `cluster.*` (mesh join, compute window), `shared.fscrypt.*`,
`upgradeFlakeUri`, `backend.package`,
`admin.{enable,port,apiPort,tokenFile,ui}`, `proxy.*` (the appliance side of
the edge gateway) and `edge.*` (the VPS side, consumed through the
`nixosModules.edge` flake output). **Modules never read `config.X` directly;
they read `config.losos.X`.** This is the only place to add new options. Earlier
code wrongly declared options inside `config` blocks.

**Hardening** (`hardening.nix`, `install` only). `losos.hardening.*` is built
from KSPP primitives rather than wrapping an upstream profile, because none
is left to wrap. `profiles/hardened.nix` was removed in 26.05, and
`linux_hardened` is now a `throw`. `hardening.enable` (default true) turns on
the settings that cannot take the box off the network or stop a service or
container from starting: kernel parameters, sysctls, a module blacklist,
`boot.tmp.useTmpfs`, dbus-broker, and systemd sandboxing on `nginx` and
`lososd`. mDNS is systemd-resolved under its own upstream sandbox
(`modules/mdns.nix`). The blacklist also blocks explicit `modprobe`. Plain
`boot.blacklistedKernelModules` does **not**; it only stops alias autoloading.
AppArmor confines the containers and is always on. Three opt-in flags turn on
settings that can break something: `malloc`, `nosmt`, `usbguard`. The `iso`
system does not import the module, because the live medium needs squashfs.
`nix/tests/hardening.nix` asserts both halves, including that nothing blocks the
kernel features rootless Docker, containerd and Docker Swarm's overlay network
need.

**Online growth** (`grow.rs`, `losos.storage.fillPercent`). The logical volume
does not fill the whole volume group so that `/persist` can be
grown without opening the box. `/persist` *is* `/nix`, through impermanence.
`losos-ctl grow` runs lvextend, then `cryptsetup resize`, then `resize2fs`,
in that order, online. Only this order is correct, and a wrong order fails
without an error. So `grow.rs` asserts it against the *plan*,
and `nix/tests/resize.nix` checks it end to end.

**BIOS and the tty1 banner** (`losos.bios`, `modules/console.nix`). The
installer ISO's firmware menu writes `losos.bios` into `install-target.nix`;
BIOS and UEFI can be chosen explicitly, or `--bios` / `--uefi` bypass the
menu. Autodetect picks BIOS when `/sys/firmware/efi` is missing. The menu
exists only on the installer ISO and falls back to autodetect after 30 s so
unattended installs (and `nix/tests/iso-boot.py`) never block.

On the installer medium, the installer runs as a tty1 service
(`installer.nix`) rather than a login shell. When Plymouth has a display, the
installer runs under the splash: `backend/installer-core/src/screen.rs` draws the
menu, progress and outcome on the panel, reading keys via
`plymouth watch-keystroke`. If Plymouth falls back to text mode, the splash quits and
the installer runs in plain text; after installation, the splash exits to
reveal tty1's log and a root shell. `nix/tests/installer-screen.nix` tests
both paths.

On BIOS systems, `boot.nix` switches to GRUB, `disko.nix` adds an EF02
partition to the first drive (the ESP stays `/boot` either way) and
`gfxpayloadBios = "keep"` preserves a framebuffer for Plymouth from stage 1.
On the installed box, `console.nix` replaces getty on tty1 with a banner
showing the LAN IPv4 address and `<hostName>.local`. `splash.nix`
(`losos.splash.enable`, on by default) runs Plymouth with
`modules/splash/losos.script`: the logo animates in, fills its progress rule,
and moves up to open a panel once the banner service sends its lines.
Nothing quits Plymouth at the end of boot, so the panel stays visible while
the tty1 banner continues drawing underneath for text-mode displays.

`startup-sound.nix` (`losos.startupSound.enable`, on by default) plays the
last seven seconds of the launch film's score once the banner is up, on
every ALSA playback device. losos-project/common's `modules/branding/sound/`
synthesises it at build time, so the repository holds no recording. Nightly
and post-update reboots stay quiet: shutting down for a reboot leaves a
marker in `/var/lib/losos-startup-sound`, which the next boot removes
instead of playing.

**Log limits** (`logs.nix`, on the box and on an edge). `/var` shares a
volume with `/nix`, so a log that grows without limit fills the volume and
leaves the nightly rebuild no space to build. journald keeps at most
`losos.logs.journalMaxUse` (512 MB) and a month. Docker keeps three files of 10
MiB per container for Swarm services and containers, which covers LosOS Cloud,
LosOS Repos and the apps, since they log to stdout. logrotate rotates lososd's
`audit.log` and `moderation.log` at 10 MB and adds a 20 MB bound to the nginx
rule nixpkgs ships. A tmpfiles rule deletes Nix build logs older than 30 days,
which the garbage collector leaves behind. libvirt rotates its own log files,
and on an edge `bitcoind` logs only to the journal. `nix/tests/invariants.nix`
pins the journal cap, both logrotate rules and Docker's container log cap.

**Auto-upgrade and the nightly reboot** (`updates.nix`). `system.autoUpgrade`
rebuilds from `losos.upgradeFlakeUri` at 03:00, by default
`git+file:///etc/nixos#install`. Before it builds, `nixos-upgrade.service`
runs `losos-ctl config --update`, and lososd moves `/etc/nixos` to the
newest commit of `losos.configRepo.upstream.branch` at
`losos.configRepo.upstream.url` (`main` of the GitHub repository by
default). The fetch is shallow, and the result is one commit on the box's
own branch, not a merge. Its tree is the published tree with the box's
`modules/overrides.nix` and `modules/install-target.nix` put back. Apply
and the nightly rebuild then build the same tree. A `github:` URI here
would not give that, and an Apply would rebuild the older `/etc/nixos` and
undo the night's update. lososd skips the step and reports `kept` when a file
outside those two changed since the last update, so a hand edit pushed to
LosOS Repos is never overwritten. `nix/tests/invariants.nix` pins the step.

:::warning[Keep both rebuild paths impure]
**Both rebuild paths require `--impure`**: `system.autoUpgrade.flags`
and lososd's `RebuildUnit::command`. The published tree carries neither this box's
`modules/install-target.nix` nor its `modules/overrides.nix`, so `flake.nix`
imports the live copies from `/etc/nixos` when it can read them, and only an
impure evaluation can. Drop the flag, and a `github:` upgrade switches a keyfile
box to the TPM configuration, loses its drive and firmware mode settings, and
resets every other setting. Under pure evaluation, `builtins.pathExists` on an
absolute path is `false`, not an error. So CI, `nix flake check` and the
installer stay pure and use the in-tree file or the defaults.
`nix/tests/invariants.nix` pins the flag.
:::

`nix.gc` runs at 04:30 with `--delete-older-than 14d`, and `boot.nix` caps
both loaders at five generations. `/nix` *is* `/persist`, the ESP is 500 MiB,
and `linuxPackages_latest` adds a new kernel there most nights. Without both
limits the disk fills up, and the 03:00 switch fails at the bootloader
step. `nix/tests/invariants.nix` asserts both at eval time.

**The `#install` fragment is required.** Without it, `nixos-rebuild`
looks for `nixosConfigurations.$(hostname)`. This flake exports only `iso`
and `install`, so every nightly run failed with "flake does not provide
attribute", on a box with no shell to notice it from. The daemon already used
the right value (`io_backend.rs`, `/etc/nixos#install`). Only the NixOS-side
default was wrong.

A separate `midnight-reboot.timer` reboots unconditionally at 00:07, with
`Persistent=true` so a box that was off at that time reboots after it is
switched on.
