---
title: Edgeless LosOS
sidebar_position: 4
mdx:
  format: md
---

# Edgeless LosOS

An edgeless box runs LosOS with no edge of any kind: no tunnel to an edge, no
edge registrar, and no edge Tang server holding the disk key. It is the
fallback for a mesh that has to work before the edge does. Everything the box
does on its own keeps working, boxes on the same network still find and connect
to each other, and they can start or join a Docker Swarm mesh on the LAN.

![The Mesh page on an edgeless box: This box runs without an edge gateway, no tunnel or mesh cluster, and the network and mesh switches greyed out.](../img/mesh-edgeless.png)

![The Mesh pane on teambox, an edgeless box: no edge, and the mesh switches that need one turned off.](../img/mesh-edgeless.png)

## What works, and what does not

| | Edgeless box |
| --- | --- |
| Your files, apps, LosOS Cloud, LosOS Repos, chat and calls on the LAN | works |
| Sharing files and editing together with people on other boxes of your network | works, over `<name>.local` |
| Unlocking the disk at boot | works: TPM2, TPM2 and a Tang server of your own, or the keyfile |
| Starting or joining a Docker Swarm mesh on the LAN (routing mesh, encrypted `losos-mesh` overlay, Hivemind pooled storage) | works: Settings → Mesh → Docker Swarm or [the box's API](../reference/api.md) |
| Publishing the box on the internet through an edge (the tunnel) | not available |
| Edge-routed sharing, pooled storage through an edge, and the Market | not available: they need the edge |
| Sealing the disk to an edge's Tang server (`--tang-edge`) | refused |

## How boxes find each other without an edge

Each box publishes its name, `<hostName>.local`, and the service
`_losos._tcp` over mDNS on every network interface it has. On an edgeless box
mDNS is always on, so a box on the same network can always be found by name.
Boxes reach each other at `https://<name>.local/mesh/v1/link`. Each box has
its own key: the first time two boxes connect, each stores the other's key,
and from then on refuses a box that comes with a different key under the same
name. That is the same link LosOS Cloud uses with an edge, so sharing files
and editing together work the same way. On an edgeless box it is on by
default (`losos.cloud.mesh.enable`).

![Shared with you for Eva on labbox: Booth plan.md from juraj@teambox.local, shared over the LAN with no edge.](../img/edgeless-shared.png)

## The switch

One option turns the edge off: `losos.edgeless`. It is off by default. On, it
keeps everything only an edge can serve turned off, whatever the other settings
say: `losos.edgeGateway.tunnel.enable`, `losos.sharingMyStorage`,
`losos.sharingLocally` and `losos.inference.lend.enable`. The Docker Swarm mesh
is not turned off: a box can still start or join a Swarm on its LAN. A
configuration that seals the disk to an edge's Tang server is refused when it
is evaluated, not at the first boot that cannot reach the edge.

`lososd` gets this setting as `LOSOS_EDGELESS=1`. It then probes no registrar
and searches the network for no edge, `GET /api/edge` says `edgeless: true`,
and turning on a setting only an edge can serve is refused with a sentence
saying why. Starting or joining a Swarm through **Settings → Mesh → Docker
Swarm** or [the box's API](../reference/api.md) still works.

## Building it

Two flake outputs:

```console
nix build .#nixosConfigurations.iso-edgeless.config.system.build.isoImage
nix build .#nixosConfigurations.install-edgeless.config.system.build.toplevel
```

The first is the edgeless installer stick, labelled `LOSOS_EDGELESS`. Its
install runs with `--edgeless`, so the box it installs has
`losos.edgeless = true;` in `modules/install-target.nix`, and every later
rebuild of the box keeps it. You can also add `--edgeless` to
`losos-install` on any installer stick yourself. It cannot be combined with
`--tang-edge`.

The second is the box itself, for checking a configuration or building a
demo. A box's own rebuilds go through `#install`; what makes it edgeless is
the line in `install-target.nix`.

## Checking it

`nix build .#checks.x86_64-linux.losos-edgeless-eval` evaluates both
edgeless outputs and asserts that nothing an edge serves is on, that the
box-to-box link and mDNS are on, that the stock box is unchanged, and that an
edge Tang key is refused.

For the two-box runtime check, run:

```console
nix build .#checks.x86_64-linux.losos-edgeless-mesh
```

It boots two complete edgeless appliances, discovers each through real mDNS,
claims their owners, transfers and accepts a file, checks the reciprocal key
pins, and verifies that a changed box key is refused in both handshake
directions without replacing the old pins or delivering new shares.

## Presenter demo

The same complete two-appliance run can be shown in a browser with Bun and
Nix:

```console
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/edgeless/bootstrap.ts | bun run - --edge none
```

Add `--pause` after the final `-` to wait for Enter at each step. The demo
forwards the two appliances to `https://127.0.0.1:18081/` and
`https://127.0.0.1:18082/` and writes their temporary credentials and
presenter instructions. `--host-mdns` optionally joins the host to vlan 77
so it can open `boxa.local` and `boxb.local`; creating that tap is the only
step that needs root. The normal flake check opens no host ports.

The generated `~/.local/share/losos-edgeless-demo/stage2.ts` can be run again
with `build`, `demo`, `down` or `clean`. The test driver stops both VMs when the
run ends. See
[the demo README](https://github.com/dasmatus/losos/tree/main/nix/demo/edgeless) for all
options and cleanup details.
