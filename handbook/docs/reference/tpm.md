---
title: TPM and the disk key
sidebar_position: 4.5
slug: /reference/tpm
---

# TPM and the disk key

A box without a TPM chip is less secure than one with it. This page says what
a TPM is, what LosOS uses it for, and what a box without one gives up.

## What a TPM is

A TPM (Trusted Platform Module) is a small security chip on the mainboard. On
most recent machines it is part of the processor's firmware instead of a
separate chip. Intel calls that PTT and AMD calls it fTPM. Windows 11 requires
TPM 2.0, so a machine sold with Windows 11 has one. Older mini-PCs often have
one too, sometimes switched off in the firmware setup.

The chip holds a key of its own that never leaves it. Software can send the
chip a secret to seal, and only that same chip can unseal it again. A sealed
secret copied to another machine, or read off the disk, is useless there.

That is what an unattended box needs. It has to unlock its encrypted disk at
every boot with nobody at the keyboard to type a passphrase. The key has to be
somewhere the box can reach on its own, and the TPM is the one place that is
not the disk itself.

## What LosOS uses it for

The data volume (`/persist`) is LUKS-encrypted on every box. The installer
makes a random key, formats the volume with it, and then seals the key to the
TPM with `systemd-cryptenroll`. At boot the initrd asks the chip for the key
and opens the volume. The boot partition carries no secret.

The box seals smaller secrets to the chip as well:

- The key that encrypts the mesh's storage directory (`modules/fscrypt.nix`).
- Every secret in its credential store: the spare key, LosOS Login's keys
  and the backup bucket's keys (see [Credentials](credentials.md)).

:::note[The recovery copy of the key]
A copy of the disk key also stays inside the encrypted volume at
`/etc/keys/persist-keyfile`. **Use the reserve** on the Storage pane uses it
to resize the volume.
It cannot open the volume from outside, because it is inside it.
:::

![The installer finishing on a machine with a TPM2 chip, showing /dev/tpm0 and a LUKS2 systemd-tpm2 token on the encrypted volume.](../img/install-done-tpm.png)

## What a box without a TPM gives up

The installer still encrypts the volume the same way. What changes is where the
key is stored at boot. Without a chip, the installer puts the key into the
initrd as `/crypto_keyfile.bin`. The initrd is on the boot partition (the ESP),
and the boot partition is not encrypted. The key and the volume it opens are on
the same disk.

That has two consequences.

1. Anyone who gets the disk can read everything on it. That covers a disk
   pulled out of the box, a stolen box, a disk image, a box sent off for
   repair, and an old disk sold or thrown away without a wipe. In each case
   the reader mounts the ESP, copies the key out of the initrd and opens the
   volume. That needs
   ordinary Linux tools and a few minutes. It exposes the owner's files in
   LosOS Cloud, the repositories in LosOS Repos, the admin key and the rest of
   `/persist`.
2. The mesh storage key is not sealed to a chip. It is a plain file at
   `/var/secrets/losos-shared-key`, on the same volume as the data it
   protects. A copy of `/persist` that leaves the box contains the key, and a
   bug that lets a service read any file as root exposes both the key and the
   data.

The network side does not change. The LAN guard, the sign-in, the tunnel,
the hardening and the separation of the two accounts work the same with or
without a chip.

## What a TPM does not protect against

LosOS seals the key without binding it to firmware measurements (PCRs). The
box updates its bootloader and kernel every night with nobody watching. A key
bound to those measurements would no longer open the box's own disk after an
update, and the box has no shell to recover from that.

:::warning[A thief with the whole box]
The chip gives the key to anything booted on that machine, including a
thief's USB stick. A TPM keeps the disk on its own unreadable. It does not
help once someone has the whole box, unless the box also needs a server on
its own network to open the disk (next section). The
[security model](security-model.md) lists this as a known limitation.
:::

## Choosing how the disk unlocks \{#choosing-at-install}

On a machine with a TPM2 chip, the installer's screen asks right after the
firmware menu, before anything is erased:

| Key | Choice                      | What it does                                                                    |
| --- | --------------------------- | ------------------------------------------------------------------------------- |
| 1   | Automatic                   | The installer decides, as below.                                                |
| 2   | The TPM chip                | The disk key is sealed to the chip alone.                                       |
| 3   | A key on the boot partition | No protection for a disk that leaves the house.                                 |
| 4   | The TPM chip and the edge   | Only on a stick made for an edge. See [below](#opening-the-disk-with-the-edge). |

Press the number next to the choice. With no answer in 30 seconds the
installer takes Automatic, so a stick left to install by itself never waits.
A machine without a chip gets no menu: the key file is the only way there.

Automatic seals the disk key to the TPM2 and the edge's Tang key when the
medium's edge answers `/health`, unless the install is edgeless, which never
uses an edge. Otherwise it seals the key to the TPM2 alone.

A stick can also be built with the way fixed, by setting
`losos.installer.unlock` on the medium to `tpm`, `keyfile`, `tang` (with the
server in `losos.installer.unlockTang`) or `tang-edge`. It then installs with
that way and shows no menu.

## Opening the disk only at home

A box can be set up so that the chip alone is not enough. Give the installer
a Tang server on the box's own network, with its address and thumbprint. The
installer's screen does not ask about this. Build the stick with
`losos.installer.unlock = "tang"` and the server in
`losos.installer.unlockTang`, or start the install by hand with
`losos-install --tang http://192.168.1.1:7500#THUMBPRINT`.

Tang is a small key server. OpenWrt has a `tang` package, and NixOS has
`services.tang`. Run `tang-show-keys 7500` on the server for the thumbprint.
The installer checks the server against it, so it trusts nothing on first
contact.

The installer then seals the disk key with Clevis to the TPM and the Tang
server together, instead of to the TPM alone. At every boot the box takes an
address on the wired network, asks the server, and opens the disk only with
both answers. The server never sees the key. It learns only that the box
started.

What that changes:

- A box carried away from its network does not open, and neither does a box
  whose server is gone. A thief with the whole box gets a passphrase prompt.
- The box asks the server for up to a minute, then the screen asks for
  a passphrase. Type the box's recovery code, which Settings, Backup shows.
  The box adds the code as a passphrase as soon as it has one, and swaps it
  when the code changes.
- The server has to answer whenever the box starts, including the nightly
  restart at 00:07. If it is off then, the box waits at the prompt until
  someone types the code.
- The disk alone is still unreadable, as on any TPM box.

A server given to the installer is in `modules/install-target.nix`
(`tpm.tang`), so only a reinstall changes it.

### On a box that is already installed

Open Settings, Security, "Open the disk only at home". Type the server's
address and thumbprint and choose **Turn on**. Write down the recovery code
from Settings, Backup first.

The box checks that the server answers with that key, makes the recovery code
a passphrase of the disk, seals the disk key and opens it again as a test. If
any of that fails, nothing changes. Then it rebuilds, and the page says
"Restart needed". The setting takes effect in two steps:

1. The next start asks the server.
2. Once a start has gone through the server, the box removes the chip's own
   way into the disk, and the page says "On". Until then the chip could still
   open the disk alone.

**Turn off** rebuilds the box and gives the chip its own way in again. The
recovery code then no longer opens the disk. A factory reset does the same.
If you go back to an older version from the boot menu, one from before the
server was turned on, the box asks for the recovery code.

The section is missing on a box without a TPM chip. A box installed with a
Tang server or the edge shows that server there, with nothing to change.

![The disk passphrase prompt on boot showing the LosOS logo above Please enter passphrase for disk persist.](../img/passphrase-prompt.png)

## Opening the disk with the edge

The [edge](../in-depth/master-proxy.md) can be the key server instead of, or
as well as, a server at home. Choose "The TPM chip and the edge" on the
installer's screen. The menu offers it on a stick made for an edge, and
Automatic takes it by itself when that edge answers. The installer asks the
edge for a key pair of the box's own, then seals the disk key to the TPM and
the edge together.

At every boot the box takes an address on the wired network and asks the edge
over HTTPS. The edge never sees the disk key. It learns that the box started
and the address it asked from, which it already sees whenever the tunnel is
up.

What the edge adds over a server at home:

- **A page that blocks a stolen box.** Open `/tang/lost` on the edge, for
  example `https://edge.example.org/tang/lost`, type the box's recovery code
  and choose "My box was stolen". The code stays in the browser: the page sends
  the edge only a value made from it. From then on the edge refuses that box's
  key, so the box does not open anywhere, at home included, until the owner
  chooses "I have it back" on that page. The recovery code still opens it at
  the box's own screen.
- The box tells the edge that value once Settings, Backup has a recovery
  code, and again when the code changes. Only the box that made the key can
  do that, with a secret the installer kept inside the encrypted disk.

The edge has to answer whenever the box starts, including the nightly restart
at 00:07. If the edge or the box's internet connection is down then, the box
waits at the prompt until someone types the recovery code.

## How to tell which mode a box is in

- The installer's screen names the choice, and on the keyfile path it warns
  that no TPM chip holds the disk key, during the install and at its end.
- The box's screen shows a warning under its address.
- The admin pages show a warning on Settings, Security, and in the setup
  wizard once the password is set.
- Settings, Advanced lists `tpm.enable` and the value the box runs.

## Moving a box to a TPM

The installer writes the unlock mode into `modules/install-target.nix`. The
admin pages cannot change it, because a line for it in `overrides.nix` would
conflict with the installer's. Moving to a TPM takes a reinstall.

1. Copy your files off the box. The reinstall formats the disk.
2. Turn the TPM on in the firmware setup. Look for "TPM", "Security Device",
   "Intel PTT" or "AMD fTPM", usually under Security or Advanced.
3. Reinstall from the [installer ISO](../start/install.md). The installer finds the chip
   and asks how the disk should open. Choose 2 or Automatic.

:::warning[Keep the swtpm state with the image]
A VM needs an emulated chip at install time and at every boot after it. The
swtpm lines are in [Install in depth](/in-depth/install.md#try-it-in-a-vm-bios). Keep the swtpm
state directory with the disk image, or the VM cannot unlock its disk.
:::

Keyfile mode is fine for a VM, a test box, or a box that holds nothing
private. For an owner's real files on a box that could ever leave the house,
use the TPM.
