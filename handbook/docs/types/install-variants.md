---
title: Install variants
sidebar_position: 4
---

# Install variants

The installer makes two decisions and you make one. It records
all three in a file on the box, `modules/install-target.nix`. A reinstall
from the same medium repeats them, and a nightly update never undoes them.

## How the disk is unlocked

Every box has an encrypted disk. The installer formats it unattended, from
a random key it generates. The variants differ in where that key is stored at
boot.

| Variant                    | When                                                     | What it means                                                                                                                         |
| -------------------------- | -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| **TPM** (the default)      | The installer found a TPM 2.0 chip                        | The key is sealed into the chip. The boot partition carries no secret. The disk on its own, pulled or cloned, is unreadable. The box still boots unattended. |
| **Keyfile**                | No chip, or chosen on the installer's screen              | The key is on the unencrypted boot partition, so the box can boot unattended. Whoever takes the disk has the data. Fine for a VM or a test box. |

On a machine with a chip, the installer's screen asks which way to use and
takes Automatic after 30 seconds. On the keyfile way it warns that no TPM
chip holds the disk key. The TPM key is **not** bound to firmware measurements,
on purpose. The box updates its firmware, bootloader and kernel on its own
and has no shell to recover from a lockout. The disadvantage is that a thief who
takes the whole box, chip included, can still boot it. The
[security model](../reference/security-model) says so plainly.
[TPM and the disk key](../reference/tpm) explains what a box without a chip
gives up, and how to move it to one.

![Proof from an install in a virtual machine with an emulated TPM: the encrypted volume has a systemd-tpm2 token in key slot 1, and the key file stays on the encrypted volume only.](../img/install-done-tpm.png)

:::note[No passphrase at boot]
A box never asks for a passphrase at boot. If yours does, something is
wrong; see [Stuck at a passphrase prompt](../troubleshooting/stuck-at-passphrase).
:::

## UEFI or BIOS

The installer asks nothing here. It installs for the mode the stick was booted
in, the only one it knows works on the machine. Both modes boot with GRUB.
**UEFI** puts it in the ESP. **BIOS** adds a 1 MiB boot partition on the
first disk.

To fix the mode for a stick you build yourself, set
`losos.installer.firmware` to `bios` or `uefi`, or build it with
`LOSOS_FIRMWARE=bios` in the environment and `--impure`. An install started by
hand takes `losos-install --bios` or `--uefi`, which outrank the stick. UEFI
needs the stick itself booted in UEFI mode. On a BIOS-booted stick the
installer refuses UEFI before it changes any disk.

BIOS is mainly for virtual machines. Under UEFI the stick is signed, and a
firmware with the LosOS certificate enrolled verifies it. The installed box's own loader is not signed, so the box needs
Secure Boot off. See
[Secure Boot and signed media](../start/secure-boot).

## The media

| Medium                       | Size      | Use                                                                                          |
| ---------------------------- | --------- | -------------------------------------------------------------------------------------------- |
| **Installer ISO**            | small     | The normal one, attached to every release. The target downloads the system it installs.      |
| **ISO with the full system** | large     | Carries the built system, so the install copies instead of downloads. Build it yourself.     |
| **Edge installer ISO**       | small     | The installer ISO prefilled for one edge. It installs by itself, and the disk unlocks with the TPM and that edge. |
| **Edge gateway installer ISO** | large   | Installs an [edge gateway](company-edge#setting-it-up) instead of a box. Carries the whole system, so it needs no network. Attached to every release. |
| **Demo disk image** (QCOW2)  | large     | A preinstalled virtual disk for QEMU or virt-manager. No encryption, no installer. For demos. |

### The edge installer ISO

The edge installer installs a box, not an edge. It is the installer ISO with the disk
[opened through the edge as a key server](../reference/tpm#opening-the-disk-with-the-edge).
The edge address is fixed when the ISO is built. Boot it and leave it. The
install starts by itself, seals the disk key
to the TPM and to that edge, and reboots. Nobody types anything.

On a box with no TPM chip it stops and says why. It does not fall back to the
weaker keyfile unlock. A flag typed onto `losos-install` overrides the prefill,
so an operator on the phone can still choose differently for one run.

It is not attached to releases. The builder names the edge, so a release copy
would carry an edge that is not yours. Build one with:

```sh
LOSOS_EDGE_URL=https://edge.example.org nix build --impure \
  .#nixosConfigurations.iso-edge.config.system.build.isoImage
```

Its volume label is `LOSOS_EDGE` and its file name contains
`losos-installer-edge`, so you can tell it from the plain stick.

## Growing into the rest of the disk

The installer leaves 10 % of the disk unused on purpose. The box can grow
into that reserve later without anyone opening the case. The Storage pane's **Use the
reserve** button claims it; see [Disk growth](../manual/disk-growth).

![The disk from the outside in: one volume group holding the logical volume, the encryption layer inside it and the filesystem inside that, with a 10 % reserve beside them.](../img/disk-growth.svg)
