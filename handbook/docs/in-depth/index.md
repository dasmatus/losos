---
title: In depth
sidebar_position: 0
sidebar_label: Overview
slug: /in-depth
mdx:
  format: md
---

# In depth

![The Overview for Juraj, with the team's recent files.](../img/overview.png)

The rest of this handbook is for the owner of a box. This chapter is for the
people who build LosOS, run an edge or make a release: how the parts work
together, why each one is where it is, and how to change them.

LosOS is a NixOS appliance for a mini-PC. It runs LosOS Cloud for your own files
and can lend spare disk and CPU to a mesh of other LosOS boxes. There is no SSH
and no login shell. You administer it from a web page, and it upgrades itself.

The root filesystem is a tmpfs that is rebuilt on every boot. Only the
directories listed in `modules/impermanence.nix` survive, on an encrypted
`/persist` partition.

## Pages

- [Install in depth](install.md). The installer ISO, Secure Boot, TPM, the demo image,
  growing the disk.
- [Administration](administration.md). The admin UI, settings, upgrades and the
  nightly reboot.
- [Mesh](mesh.md). Contributing storage and compute to other boxes.
- [Market](market.md). Selling the disk and CPU a box already shares.
- [Virtual machines](virtual-machines.md). Renting machines on the mesh and
  hosting other boxes' machines.
- [AI models](ai-models.md). Lending memory to models split across boxes,
  and paying for their answers by the token.
- [App format](app-format.md). One Compose file per app, run as a stack on
  notshared's Docker: what the box does to it and how to install one.
- [Docker per account](docker.md). A rootless Docker for each account, run by
  a user of its own that only lososd can reach, and Swarm between boxes.
- [Docker volumes on several boxes](docker-volumes.md). A service's data in
  copies on paired boxes, so it is there when a box is off.
- [Build with AI](widget-builder.md). A language model on the box writes a
  widget or an app from a description, and the box checks and tries it.
- [Edge gateway](master-proxy.md). Reaching the box from the internet without
  opening a port.
- [Edge federation](edge-federation.md). Your own edge on the LAN, relayed through the official ones.
- [Edge web page](edge-web-ui.md). The page a company edge manages its boxes from, at `/manage/`.
- [One sign-in address for all boxes](edge-sign-in.md). A page on the edge, `/sign-in`, that takes a person to the box their account is on.
- [Diagrams](diagrams.md). The diagram editor at `/diagrams/`: an endless
  canvas of cards and arrows in JSON Canvas files, edited together, with
  LosOS Cloud and machine cards.
- [Hardening](hardening.md). The default hardening baseline and the opt-in flags.
- [Boot assessment](boot-assessment.md). GRUB counts a new generation's tries
  and goes back to the last good one by itself.
- [The binary cache](binary-cache.md). Where the built packages are, and what
  the LosOS cache stores where.
- [TPM and the disk key](../reference/tpm.md). What the chip does, and what a
  box without one lacks.
- [Security model](../reference/security-model.md). What is and is not defended.
- [Architecture](architecture.md). How the parts work together.

## Compared with alternatives

LosOS is a NixOS appliance for a mini-PC, not a general-purpose server. The
table compares it with the systems people
most often pick for the same job.
The LosOS column comes from this repository only: the root `README.md`, [What
LosOS is](../start/what-is-losos.md), the [security
model](../reference/security-model.md) and `modules/cluster.nix`. The other
columns describe each product's general design, not a particular release. **This
is a qualitative design comparison, not a benchmark**:
nothing was measured, and no version-specific features or figures are claimed
for the alternatives.

| Dimension | LosOS | Unmodified NixOS | TrueNAS SCALE | Proxmox VE | OpenMediaVault | Synology / QNAP | Ubuntu Server |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Base and update model** | NixOS appliance built from a flake; it upgrades itself, rebooting nightly at 00:07 and updating at 03:00. It repairs itself with the nightly reboot. | NixOS declarative system; you assemble the appliance yourself and run `nixos-rebuild`. | Debian-based NAS distribution with its own release and update mechanism. | Debian-based virtualisation platform with its own release and update mechanism. | Debian-based NAS distribution with its own update mechanism. | Vendor-maintained appliance OS, updated through the vendor's UI. | General-purpose Ubuntu release, updated with the usual package tooling. |
| **Root filesystem** | tmpfs, rebuilt completely on every boot; only the listed directories survive, on encrypted `/persist`. | Persistent root by default; statelessness is something you would have to build. | Persistent install on disk. | Persistent install on disk. | Persistent install on disk. | Persistent install on internal storage. | Persistent install on disk. |
| **Administration** | Web admin UI at `<host>.local`, reachable only from the LAN. | No UI by default; configured from the shell. | Web UI. | Web UI. | Web UI. | Vendor web UI. | Command line; no web admin UI by default. |
| **SSH / login shell** | None; nothing on the box needs one. | Available; enable as needed. | Available (SSH is an optional service). | Shell and SSH on the host. | Available (SSH is an optional service). | Optional SSH; the vendor UI is the normal interface. | Shell is the primary interface; SSH is normally enabled. |
| **Shared or replicated storage** | LosOS Cloud (the LosOS app syncs with it) and LosOS Repos on the host; optional mesh disk from the `shared` user, replicated by Hivemind over Docker Swarm's encrypted `losos-mesh` overlay. | Whatever you install; nothing included by default. | ZFS-based NAS storage. | Storage for VM images; sharing is optional. | NAS file shares. | NAS file shares. | No storage service by default; add your own. |
| **Spare capacity to a mesh** | Yes, optional and restricted: spare disk and CPU are lent only inside an owner-set time window and only while the box is idle; a Docker Swarm mesh joins the edge or runs on the LAN for Hivemind-pooled storage and compute. | Not built in; you could write it yourself. | No. | No. | No. | No. | No. |
| **Target hardware** | Small or repurposed mini-PC; UEFI; TPM 2.0 preferred, but it works without one, with weaker key protection. | Any machine NixOS supports. | Server/NAS-class x86 hardware. | Server-class x86 hardware with virtualisation support. | Small x86 or ARM hardware. | Vendor appliances. | General-purpose servers and cloud instances. |
| **Licence / cost** | AGPL-3.0-or-later; libre software, you supply the hardware. | Open source; no licence fee. | Open source; no licence fee. | Open-source core; optional paid support. | Open source; no licence fee. | Commercial appliance; the OS comes with the hardware. | Open source and free; optional paid support. |

## What it is not

- **It is not a general-purpose server.** There is no shell because nothing on
  the box needs one.
- **It is not a backup.** Keep copies of `/persist` somewhere else.
- **The market is not open yet.** The code is built, but it stays off until an
  official edge exists to run it.
