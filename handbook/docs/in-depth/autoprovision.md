---
title: Autoprovision
sidebar_position: 5
mdx:
  format: md
---

# Autoprovision, including the netboot medium

Autoprovision installs LosOS on new PCs over the network. Plug a PC into the
network your boxes are on, start it, and it installs itself with your boxes'
settings. It also keeps the settings the same on every box of the local mesh.

An [edge gateway](edge-federation.md) on that network does the asking. The
boxes prepare the image.

## New PCs over the network

Turn it on once for each network: open the edge gateway's page, go to **New
PCs** and switch on **Install LosOS on new PCs**. From then on:

* a PC whose disks are all empty installs by itself. Nobody has to press
  anything, on the PC or on the page;
* a PC with something on any of its disks waits, and appears on the page with
  **Accept**. Nothing is written to it before that. After two minutes without
  an answer it starts its own system. Accept it later and it installs at its next
  start from the network. Installing erases all its fixed disks.

A disk counts as empty when its first and last 16 MiB hold only zeros or only
ones. A new disk does. One that held a system does not, unless it was erased.

In the PC's firmware settings, network boot has to be on and come before the
disk, or be chosen from its boot menu. Secure Boot has to be off. The PC needs a
wired connection, enough memory to hold the installer (4 GiB), and the internet, because
the installer fetches LosOS.

A PC that is switched off, or that starts from its own disk, does not ask the
network for anything, so the edge gateway cannot list it.

### What happens on the network

1. While the switch is on, the edge gateway broadcasts a DISCOVER (UDP port
   4793). It repeats it every 10 seconds until a box answers, then every five
   minutes.
2. Each box that shares with the network's gateways, or has
   `losos.autoprovision.enable` on, builds the install image from its own copy
   of LosOS and answers with an offer: where the image is, and its signed
   settings. The first build can take a while. The page shows **Preparing the
   image** until it is done.
3. A PC that starts from the network asks for a boot file. The network's own
   DHCP server still gives it the address, and the edge gateway adds which file to
   load. Your router's settings stay as they are.
4. The PC loads the image from a box. Its installer looks at the disks, asks
   the edge gateway for the settings and checks their signature.
5. It installs as from a USB stick, restarts, and starts from its own disk. The
   edge gateway sends an installed PC to its own disk from then on, even if it asks
   the network first.

The new box takes the settings of the box that offered the image, but not its name.
It trusts that box's key for later changes. The boxes that are already there
trust the new one only after you add its key ([Signatures](#signatures)).

### Turn it on only where you trust the network

* Any PC that starts from the network while the switch is on gets the image and
  your boxes' settings. Neither holds a password, a token or a disk key.
* The boot itself is not signed, as with any PC started from the network, so
  another machine on that network could answer first.
* The edge gateway answers every PC that boots from the network. If another
  server on it already does that, the two will compete.
* The new box joins as any box does on a gateway with open enrolment.

Turn the switch off when you are done, and nothing answers PCs any more. An edge
on the internet never offers this: `losos.edgeGateway.netboot.enable` is on only
in the edge gateway image.

To see it without a spare PC, run the [demo in VMs](../start/try-in-vms.md) and
add a PC to it.

## Signatures

Every configuration is checked before a box takes it. Every box with the sync
on, and every box that offers an image to new PCs, has its own Ed25519 key (the `mesh-config-key`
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
each box trusts only itself, so set the list on every box once. A PC installed
over the network already trusts the box its image came from.

## The installer by hand

The image is `nixosConfigurations.netboot`: the installer as a kernel and an
initrd that hold the whole system. It ends in `losos-ctl provision`, which is
`losos-ctl install` with the questions to the edge gateway in front:

```sh
nix build .#nixosConfigurations.netboot.config.system.build.netbootImage
```

`provision` takes the same choices as an install: how the disk opens
(`--tpm`/`--no-tpm`, `--tang`/`--tang-edge`), the firmware (`--bios`/`--uefi`)
and the drives. It stops before it writes to a disk when the settings are not
signed by the box that offered them, or do not pass the checks an Apply runs.

An image can carry your own choice for the disk key: with
`losos.autoprovision.tang` (or `LOSOS_TANG=URL#THUMBPRINT[,more]` in the
environment of the build) it installs with `--tang`, so the key is sealed to the
TPM2 *and* that Clevis Tang server (`tang-show-keys` on the server prints the
thumbprint). A box installed that way cannot be opened from its disk alone.

## How the boxes keep the same configuration {#how-the-boxes-stay-in-step}

Every box with `losos.autoprovision.enable` runs hivemind and holds the mesh's
configuration folder in it. Pair the boxes once, as any two hivemind boxes
pair (one shows a code, the other types it); from then on each box gathers the
folder from the boxes it is paired with over their encrypted link. Turn
the sync on on **Settings → Advanced**, or from a terminal:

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
holds no signed copy yet, the first box to check writes its own.

## The interplay

All three jobs that write `/etc/nixos` run on one daemon thread and take the
one state lock, so they cannot write at the same time:

* LosOS Repos: this *box's own* configuration, private (`losos.configRepo.
  enable`), covering every file it holds.
* The published branch: new LosOS versions ([Install in depth](install.md)).
* The mesh's folder: the *mesh's* `modules/overrides.nix` only; machine facts
  are never written there.

Taking a mesh's configuration means running what the boxes you trust sign:
`losos.autoprovision.enable` is off until you turn it on, and it reaches only
the boxes you paired. A PC installed over the network has it on if the box
its settings came from has.
