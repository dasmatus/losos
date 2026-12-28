---
title: Boot assessment
sidebar_position: 8.5
mdx:
  format: md
---

# Boot assessment

The box rebuilds itself at night and nobody watches it start. If a new
generation cannot boot, the box must go back to the last one that could, by
itself. GRUB does this on both UEFI and BIOS machines. The module is
`boot-assessment` from losos-project/common, switched on in
`modules/boot-assessment.nix`.

## How it works

1. Each install of a new generation (the nightly rebuild, an Apply in the
   admin pages) gives it **three tries** in GRUB's environment block,
   `/boot/grub/grubenv` on the ESP. It also records which menu entry starts
   the last generation known to be good.
2. Before every start, GRUB spends one try. With none left, it starts the
   known good generation instead and marks the new one as failed.
3. Once the box is up, `losos-boot-health` waits until
   `multi-user.target`, `lososd` and `nginx` are active, for up to 15
   minutes. If they are, the booted generation becomes the known good one.
   If one fails, or time runs out, a generation still on trial reboots to
   spend its next try.
4. A generation marked as failed gets no new tries, so the next night's
   rebuild of the same tree does not loop. A different generation starts
   over with three.

## What ends a start

| Failure | What happens |
| ------- | ------------ |
| Kernel panic | `panic=10` reboots after ten seconds. The try is spent. |
| initrd hangs or cannot mount `/persist` | The initrd watchdog reboots after ten minutes. Time a passphrase prompt is open does not count. |
| A service fails after boot | The health check fails and the box reboots while tries are left. |
| Power cut or reset during a start | The try was spent before the kernel started, so it counts. |
| UEFI or BIOS | The same. GRUB keeps its environment block on the vfat ESP, which it can write from either firmware. |

After the last try, GRUB starts the known good generation. The failed
generation stays the menu's first entry until the next install, but GRUB
does not start it again.

## Reading the state

`grub-editenv /boot/grub/grubenv list` shows it:

- `losos_good`: the last generation that passed the health check
- `losos_trial`, `losos_tries`: the generation on trial and its tries left
- `losos_fallback`: the menu entry GRUB starts when no try is left
- `losos_failed`: a generation that ran out of tries

The first generation of a new install has nothing to fall back to, so it
is not counted. It becomes the known good one the first time it passes the
health check.

## Boxes that booted systemd-boot

Older UEFI boxes booted with systemd-boot. The first switch to GRUB removes
systemd-boot's entries for every generation but the running one, because
both loaders' kernels do not fit in the 500 MiB ESP together. The running
one stays until GRUB has started the box, then the rest of systemd-boot's
files go. GRUB is also copied to `EFI/BOOT/BOOTX64.EFI`, so a firmware that
loses its boot entries still finds it.
