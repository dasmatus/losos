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

* `losos-ctl provision`: `losos-ctl install` with one extra step in front.
  the machine takes the mesh's configuration from a *mirror*, so a box that
  provisions runs what the mesh runs, not the stock defaults.
* `nixosConfigurations.netboot`: the netboot variant of the install medium,
  kernel, initrd and squashfs store for a PXE/iPXE client, whose autorun ends
  in `losos-ctl provision`.
* `losos.autoprovision.enable`: the box-side sync. lososd keeps this box's
  `modules/overrides.nix` the same as on the boxes it is paired with in
  [hivemind](hivemind.md), so a change applied on one box reaches the others.

## The mirror

The mirror is only for machines that have no system yet: a netbooted machine
has no paired box to ask. Installed boxes keep the same configuration over
hivemind ([How the boxes keep the same
configuration](#how-the-boxes-stay-in-step)). It is one branch of one git URL,
reachable without a prompt from every box of the mesh (plain http(s), a bare
repository on a file path, or an ssh address the daemon opens with no key
questions). Everything on it is shared within the mesh and nothing on it is
secret: LUKS keys and tokens never leave the box they belong to.

```
refs/heads/provision
├── modules/overrides.nix                the mesh's modified configuration
└── boxes/
    ├── box-9f13c4ad/install-target.nix  a provisioned box's own hardware
    ├── box-9f13c4ad/overrides.nix       the configuration it was installed with
    └── mattbox/…
```

A machine netbooted to provision is named `box-<first 8 hex of the machine
id>` unless an operator asks for a name (`losos-autoprovision --name
lease-3`). Within a mesh box's LosOS Repos this is one more private repository
clone: create a repository there for the mirror, or point at any git remote
the mesh reaches.

## Signatures

Every configuration is checked before a box takes it, so neither the mirror
nor a paired box has to be trusted: plain `git://` or `http://` is as safe as
ssh. Every box with the sync on has its own Ed25519 key (the `mesh-config-key`
credential, on the Credentials pane), and every configuration it writes has a
signature beside it, `modules/overrides.nix.sig`, over the text, the box's
name and the moment it wrote it.

A box takes the mesh's configuration only when all of these hold:

* the signature is by a key in `losos.autoprovision.trustedKeys`, or the
  box's own;
* it is not dated more than five minutes ahead of the box's clock, nor
  before the configuration the box already has (an older signed text put
  back is refused, not rolled back to);
* it leaves the settings that decide what the box trusts as they are on this
  box: `upgradeFlakeUri`, `cache.*`, `autoprovision.*` (except `trustedKeys`),
  `configRepo.*`, `admin.*`, `backend.*`, `hardening.*`, `installer.*`,
  `access.*`, `proxy.*`, `edge.*`, `keyring`, the edge the box connects to
  (`edgeGateway.registrarUrl`, `tunnelEndpoint`, `tunnelPinFile`, `tokenFile`,
  `bansFile`) and LosOS Tag's model servers (`tag.url`, `tag.meshUrl`). Set
  those on each box yourself;
* and it then passes the checks that every Apply runs.

Anything else stays refused, with the reason (and, for an unknown key, the
box and key that signed) in the History pane's mesh line.

To enrol the boxes, ask [the API](../reference/api.md) of each one for its key
with `{ configHistory { mesh { key } } }` and add all the keys on one box that
the others already trust:

```sh
losos options set autoprovision.trustedKeys '[ "ed25519:…alpha…" "ed25519:…beta…" ]'
```

`trustedKeys` is the one autoprovision setting a box takes from another box,
so the other boxes get the list from that box's next write. The first time,
each box trusts only itself, so set the list on every box once, or provision
the others from a mirror that already lists it.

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
   `modules/overrides.nix` is copied into the flake clone next to the
   generated `modules/install-target.nix`, so the install builds the mesh's
   settings.
4. After the tree is on the disk, the box records itself on the mirror, as
   `boxes/<name>/` on a new commit over the branch's head (fast-forward only,
   so when two machines provision at once, the second push is rejected and
   overwrites nothing). A mirror that cannot take a record is a warning, never
   a failed install.

Anything the install flags accept, `provision` accepts: the disk-opening
choices (`--tpm`/`--no-tpm`, `--tang`/`--tang-edge`, `--bios`/`--uefi`, the
drive list) and `--no-install`. It refuses the test paths a prebuilt disko
script or `--emit-target` forms, because those do not build the box's tree.

The medium can prefill its mesh's own choices, so nobody types at the box:
`losos.autoprovision.tang` (or `LOSOS_TANG=URL#THUMBPRINT[,more]` in the
environment of the build) has the autorun install with `--tang`, the disk key
sealed to the TPM2 *and* the named Clevis Tang server (`tang-show-keys` on
that server prints the thumbprint). A box provisioned that way cannot be
opened from its disk alone, from the first boot; `--tpm`, `--tang-edge` and
every other typed flag still overrides the prefill.

## How the boxes keep the same configuration {#how-the-boxes-stay-in-step}

Every box with `losos.autoprovision.enable` runs hivemind and holds the mesh's
configuration folder in it. Pair the boxes once, as any two hivemind boxes
pair (one shows a code, the other types it); from then on each box gathers the
folder from the boxes it is paired with over their encrypted link. A box
provisioned from a mirror has the sync on by default; on any other box turn it
on on **Settings → Advanced**, or from a terminal:

```sh
losos options set autoprovision.enable true
# optional: the box's own name in the folder, otherwise its host name
losos options set autoprovision.box mattbox
```

Each box writes only its own copy, `<box>/modules/overrides.nix` beside its
signature, so two boxes never write the same file and the folder merges the
same way on every box. The folder's key is the same on every box and no
secret: it holds what `/etc/nixos` of any mesh box holds, and the signatures,
not the key, decide what is taken.

lososd's configuration reconciler (the same thread that maintains the
configuration repository on LosOS Repos) checks the folder every half minute
and picks the newest copy with a valid signature, by signed time and then by
box name, so every box picks the same one. It compares the box's text and that
copy against what it last recorded for both. If both changed, the copy with
the later signature is used. If only one side changed, that side is used, and
the box either writes its own copy or adopts the remote one. A copy with an
invalid signature is ignored and named in the report, and a valid copy is
still used.

Adopting a copy runs the checks under [Signatures](#signatures) and then the
same checks as every Apply: the shape check, the option document and the edge
gate. If anything is refused, it stays refused and the reason appears in the
History pane's mesh line (`GET /api/config`, field `mesh`). When the folder
holds no signed copy yet, the first box to check writes its own. And when a
provisioned box installs a configuration that later changes, the next sync
writes it and every box rebuilds with it. That is the purpose of the sync.

## The interplay

All three jobs that write `/etc/nixos` run on one daemon thread and take the
one state lock, so they cannot write at the same time:

* LosOS Repos: this *box's own* configuration, private (`losos.configRepo.
  enable`), covering every file it holds.
* The published branch: new LosOS versions ([Install in depth](install.md)).
* The mesh's folder: the *mesh's* `modules/overrides.nix` only; machine facts
  are never written there.

Taking a mesh's configuration means running what the boxes you trust sign:
`losos.autoprovision.enable` is off unless the box was provisioned from a
mirror or you turn it on, and it reaches only the boxes you paired.
