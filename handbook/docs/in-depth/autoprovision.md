---
title: Autoprovision
sidebar_position: 5
mdx:
  format: md
---

# Autoprovision, including the netboot medium

Autoprovision is the LosOS installer for machines the mesh boots from the
network, plus the sync that keeps the modified box configuration the same on
every box of the local mesh. The three pieces:

* `losos-ctl provision` — `losos-ctl install` with one extra step in front:
  the machine takes the mesh's configuration from a *mirror*, so a box that
  provisions runs what the mesh runs, not the stock defaults.
* `nixosConfigurations.netboot` — the netboot flavor of the install medium:
  kernel, initrd and squashfs store for a PXE/iPXE client, whose autorun ends
  in `losos-ctl provision`.
* `losos.autoprovision.enable` — the box-side sync: lososd keeps this box's
  `modules/overrides.nix` in step with the same mirror, so a change applied
  on one box reaches the others.

## The mirror

One branch of one git URL, reachable without a prompt from every box of the
mesh (plain http(s), a bare repository on a file path, or an ssh address the
daemon opens with no key questions). Everything on it is shared within the
mesh and nothing on it is secret: LUKS keys and tokens never leave the box
they belong to.

```
refs/heads/provision
├── modules/overrides.nix                the mesh's modified configuration
└── boxes/
    ├── box-9f13c4ad/install-target.nix  a provisioned box's own hardware
    ├── box-9f13c4ad/overrides.nix       the configuration it was installed with
    └── mattbox/…
```

A machine netbooted to provision calls itself `box-<first 8 hex of the
machine id>` unless an operator asks for a name (`losos-autoprovision
--name lease-3`). Within a mesh box's LosOS Repos this is one more private
repository clone: create a repository there for the mirror, or point at any
git remote the mesh reaches.

## Signatures

Nobody's word on the mirror is taken unchecked, so the transport does not
have to be trusted: plain `git://` or `http://` is as safe as ssh. Every box
with the sync on has its own Ed25519 key (the `mesh-config-key` credential,
on the Credentials pane), and every configuration it pushes carries a
signature beside it, `modules/overrides.nix.sig`, over the text, the box's
name and the moment it pushed.

A box takes the mirror's configuration only when all of these hold:

* the signature is by a key in `losos.autoprovision.trustedKeys`, or the
  box's own;
* it is not dated more than five minutes ahead of the box's clock, nor
  before the configuration the box already has (an older signed text put
  back on the mirror is refused, not rolled back to);
* it leaves the settings that decide what the box trusts as they are on
  this box: `upgradeFlakeUri`, `cache.*`, `autoprovision.*` (except
  `trustedKeys`), `configRepo.*`, `admin.*`, `backend.*`, `hardening.*`,
  `installer.*`, `access.*`, `proxy.*`, `edge.*`, `keyring`, the edge the
  box dials (`edgeGateway.registrarUrl`, `tunnelEndpoint`, `tunnelPinFile`,
  `tokenFile`, `bansFile`) and LosOS Tag's model servers (`tag.url`,
  `tag.meshUrl`). Set those on each box yourself;
* and then the gates every Apply goes through.

Anything else stays refused, with the reason (and, for an unknown key, the
box and key that signed) in the History pane's mesh line.

To enrol the boxes, read each box's key (`mesh.key` in `GET /api/config`)
and add all of them on one box that the others already trust:

```sh
losos options set autoprovision.trustedKeys '[ "ed25519:…alpha…" "ed25519:…beta…" ]'
```

`trustedKeys` is the one autoprovision setting a take carries, so the
other boxes learn the list from that box's next push. The first time, each
box trusts only itself, so set the list on every box once, or provision the
others from a mirror that already lists it.

## Provisioning a netbooted machine

Boot the machine with the netboot image's `boot.ipxe`, or run the command by
hand on any installer medium:

```
nix build .#nixosConfigurations.netboot.config.system.build.netbootImage
# serve the result over http, point iPXE at boot.ipxe, and
# replace SERVER in it with the netboot server
```

What one provision does, in order:

1. Read the mirror (`git ls-remote`, then a shallow fetch of the `provision`
   branch) and take its `modules/overrides.nix`. A mirror with no branch, a
   branch with no configuration, a configuration not signed by a key the
   medium was given (`--mesh-key ed25519:…`, or `LOSOS_MESH_KEYS` in the
   environment of the medium's build), one whose own `trustedKeys` does not
   list the key that signed it, or one that does not pass the same shape
   check an Apply runs on the box stops here, before disks.
2. The firmware menu, unchanged from the stick: it waits out its 30 seconds
   and shows what it will do.
3. The normal installer plan, with one extra step: the mesh's
   `modules/overrides.nix` is laid into the flake clone next to the generated
   `modules/install-target.nix`, so the install builds the mesh's settings.
4. After the tree is on the disk, the box records itself on the mirror, as
   `boxes/<name>/` on a new commit over the branch's head (fast-forward only,
   so two machines provisioning at once refute each other instead of
   overwriting). A mirror that cannot take a record is a warning, never a
   failed install.

Anything the install flags accept, `provision` accepts: the disk-opening
choices (`--tpm`/`--no-tpm`, `--tang`/`--tang-edge`, `--bios`/`--uefi`, the
drive list) and `--no-install`. It refuses the test paths a prebuilt disko
script or `--emit-target` forms, because those do not build the box's tree.

The medium can prefill its mesh's own choices, so nobody types at the box:
`losos.autoprovision.tang` (or `LOSOS_TANG=URL#THUMBPRINT[,more]` in the
environment of the build) has the autorun install with `--tang`, the disk
key sealed to the TPM2 *and* the named Clevis Tang server (`tang-show-keys`
on that server prints the thumbprint). A box provisioned that way cannot
be opened from its disk alone, from the first boot; `--tpm`, `--tang-edge`
and every other typed flag still outranks the prefill.

## How the boxes stay in step

Give each box the mirror on **Settings → Advanced**
(`losos.autoprovision.mirror`), or from a terminal:

```sh
losos options set autoprovision.mirror '<the mesh's git URL>'
# optional: the box's own name on the mirror, otherwise its host name
losos options set autoprovision.box mattbox
```

With `mirror` set, the sync is on by default, so `autoprovision.enable`
needs no change (`modules/autoprovision.nix`).

lososd's configuration reconciler — the same thread that keeps the
configuration repository on the box's own LosOS Repos — then also looks at the
mirror every half minute, and decides with two facts: the box's text and the
mirror head's text, against what it last recorded of both. Both moved → the
newest writer wins (the time in the head's signature against the moment
this box last pushed; a head whose signature does not verify loses). Only
one side moved → that side is the truth; the box pushes or takes.

A take goes through the checks under [Signatures](#signatures) and then the
gates every Apply does — the shape check, the option document, and the edge
gate — and if anything is refused it stays refused with the reason in the
History pane's mesh line (`GET /api/config`, field `mesh`). No box ever force-pushes. When the mirror has no branch yet, the
first box to check pushes its own configuration to seed it. And when a
provisioned box installs a configuration that later moves on, the next sync
pushes it back and every box rebuilds with it; that is precisely the point.

The History pane carries the mirror's answer beside
the LosOS Repos sync's and the published branch's (`mesh.sync.state`).

## The interplay

All three keepers of `/etc/nixos` run on one daemon thread and take the one
state lock, so they cannot write at the same time:

* LosOS Repos — this *box's own* configuration, private (`losos.configRepo.
  enable`), covering every file it holds.
* the published branch — new LosOS versions ([Install in depth](install.md)).
* the mirror — the *mesh's* `modules/overrides.nix` only, machine facts
  never coming back from a `boxes/` record.

Publishing to a mesh mirror that is public to strangers is exactly as
deliberate as lending storage: `losos.autoprovision.enable` is on by default
once `losos.autoprovision.mirror` is configured, and off while it is not;
taking a mesh's configuration means running what the boxes you trust sign.
