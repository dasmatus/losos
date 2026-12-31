<h1><img src="admin-ui/themes/brand/salmon-128.png" alt="" width="56" height="56" align="center"> LosOS</h1>

A NixOS appliance for a mini-PC. It runs LosOS Cloud for your own files and can
lend spare disk and CPU to a mesh of other LosOS boxes. There is no SSH and no
login shell: you administer it from a web page, and it upgrades itself.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="handbook/docs/img/overview-dark.png">
  <img src="handbook/docs/img/overview.png" alt="The admin pages of a box: the app tiles for LosOS Cloud and LosOS Repos, the storage card and a board of widgets." width="800">
</picture>

The root filesystem is a tmpfs rebuilt on every boot. Only listed directories
are kept, on an encrypted `/persist` partition.

**Owner's handbook: [losos.dasmat.us](https://losos.dasmat.us)** (source in
[`handbook/`](handbook/); every box also serves it at `/handbook/`).
**Developer documentation: [In depth](https://losos.dasmat.us/in-depth)**,
the handbook's last chapter.

## What runs on it

| Service          | Notes                                                                    |
| ---------------- | ------------------------------------------------------------------------ |
| **LosOS Cloud**  | Files, photos, calendars, contacts and boards for everyone who signs in, at `<host>.local/cloud/`; the LosOS app syncs with it |
| **Mesh storage** | Optional. Spare disk for the mesh as the `shared` user, pooled by Hivemind |
| **Mesh compute** | Optional. Spare CPU for the mesh inside a time window, only when idle    |
| **T3 Code**      | Optional. Coding agents in virtual machines of their own, used through T3 Connect |
| **LosOS Repos**  | The box's own Git server at `<host>.local/repos/`                        |
| **Admin UI**     | Settings page at `<host>.local` (or the IP on the box's screen), LAN only |
| **Edge gateway** | Optional. Public access through a tunnel to a VPS, no inbound port at home |

## Install

1. Download the ISO from the newest release on the
   [releases page](https://github.com/dasmatus/losos/releases), or
   build it with
   `nix build .#nixosConfigurations.iso.config.system.build.isoImage`.
2. Boot the target in UEFI mode, with Secure Boot off or with the LosOS
   certificate from the release page enrolled. Release ISOs are signed, and
   a firmware that trusts the certificate verifies the stick before it
   runs. The installed system is not signed yet, so turn Secure Boot off
   after the install, before the first boot from disk. See
   [Secure Boot](https://losos.dasmat.us/start/secure-boot) in the handbook.
3. Boot the stick with a network connection. The installer wipes every fixed
   disk, encrypts them and installs without prompting.

Where a box and an edge gateway already run, a PC needs no stick. Plug it into
their network and start it from there: a PC with empty disks installs itself
with the box's settings, and one with data on its disks waits until you accept
it. An admin turns this on once, under New PCs on the gateway's page. See
[Autoprovision](https://losos.dasmat.us/in-depth/autoprovision) in the
handbook.

Details, the demo VM image and disk growth: [Install in depth](https://losos.dasmat.us/in-depth/install).
The disk key is sealed to the machine's TPM chip; on a machine without one it
is stored unencrypted on the boot partition. See the
[security model](docs/security-model.md).

## Manage it from a terminal

`losos` is a terminal client with the admin pages' panes, for a box you
reach over the network. It needs no SSH. It signs in with LosOS Login, the
box's own sign-in, and then acts as that person. On 64-bit x86 Linux:

```sh
tag=$(curl -fsSL 'https://api.github.com/repos/dasmatus/losos/releases?per_page=1' | sed -n 's/.*"tag_name": "\([^"]*\)".*/\1/p')
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag"
curl -fsSLO "https://github.com/dasmatus/losos/releases/download/$tag/losos-linux-x86_64-$tag.sha256"
sha256sum -c "losos-linux-x86_64-$tag.sha256" && install -Dm755 "losos-linux-x86_64-$tag" ~/.local/bin/losos
losos login https://<address on the box's screen>
```

`login` prints a link. Open it, sign in to LosOS Login and approve the
terminal. [The terminal client](https://losos.dasmat.us/manual/terminal/)
describes every step.

## Develop

```sh
devenv shell        # or: direnv allow
devenv test         # check-pins, lint, rust tests, flake eval
devenv shell vm-tests
```

See [docs/development.md](docs/development.md) and
[`.claude/CLAUDE.md`](.claude/CLAUDE.md) for architecture notes and known
problems, [docs/map.md](docs/map.md) for a one-page overview of the tree, and
[CONTRIBUTING.md](CONTRIBUTING.md) for how to start contributing.

| Folder      | What is in it                                                     |
| ----------- | ----------------------------------------------------------------- |
| `admin-ui/` | The admin pages, the `losos` terminal client, LosOS Diagrams and the Tauri desktop app |
| `adversary/` | The adversary's notes: attack-surface coverage and findings      |
| `backend/`  | `lososd` and `losos-ctl`, the box's control plane (Rust)          |
| `edge/`     | The edge registrar, its Vercel demo host and the escrow contracts |
| `modules/`  | The NixOS modules both systems are built from                     |
| `nix/`      | Packages, images and the NixOS VM tests                           |
| `handbook/` | The owner's handbook                                              |
| `docs/`     | Developer notes, the security model and design records            |

## Licence

AGPL-3.0-or-later, except for `admin-ui/design-system` (the `losos-ds`
package), which is offered under AGPL-3.0-or-later or, at your choice,
GPL-3.0-only. The repository is [REUSE](https://reuse.software)-compliant;
see `REUSE.toml` and `LICENSES/`.
