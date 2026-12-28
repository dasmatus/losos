---
title: Hardening
sidebar_position: 8
mdx:
  format: md
---

# Hardening

![Settings, Security: the three extra protections, all off by default.](../img/settings-security.png)

`losos.hardening.enable` is on by default. It sets:

- KSPP kernel parameters
- sysctls for kernel pointers, logs, eBPF, ptrace, `userfaultfd`,
  `fs.protected_*` and the network stack
- a kernel-module blacklist that also blocks explicit `modprobe`
- a tmpfs `/tmp` and `noexec` on `/dev/shm`
- `noexec` on `/var`, and `/persist` open to root alone, so a service that is
  made to write a file there cannot run it. Mesh CI's job folder is the one
  exception, because a build runs what it made
- dbus-broker
- systemd sandboxing for `nginx` and `lososd`
- the clock over NTS (below)
- no setuid `sudo`, `su`, `passwd`, `chsh`, `newgrp`, `sg` or `mount.cifs`,
  since nobody logs in to the box
- `proc_mem.force_override=never`, so a process cannot use `/proc/PID/mem` to
  change its own read-only code
- no 32-bit programs (`ia32_emulation=0`), in containers either

These hold whether or not it is on:

- Intel and AMD microcode, loaded before the kernel starts
- `nosuid,nodev` on `/` and `/persist`, and `noexec` too on `/boot`

:::note[Why the module sets these itself]
NixOS removed its hardened profile in 26.05 and `linux_hardened` no longer
exists, so `modules/hardening.nix` sets these directly.
:::

## The clock

chrony sets the clock over NTS (Network Time Security), so the box can verify
which server answered and that nobody changed the answer. It asks five servers
run by different organisations and needs two of them to agree. It never falls
back to plain NTP. A network that blocks TCP port 4460 leaves the box on its
own hardware clock, which drifts slowly.

A box whose clock battery is empty starts with a date in the past, when no
certificate is valid yet. Until the first update chrony skips the
certificates' dates, but still checks their names and signatures.

## mDNS

The box announces `<name>.local` and its services through
systemd-resolved, not Avahi. resolved is already part of the system, runs
as its own user under its upstream sandbox, and gives nothing else on the
box a way to announce services. Its other name protocol, LLMNR, is on only
while the Windows share is (`losos.cloud.windows.enable`), because Windows finds
the box by a bare name and asks for its address with LLMNR.
Avahi ran as root with a less strict sandbox, because it needed netlink to
detect changes to the network interfaces. It is removed, not run beside
resolved, since two responders on one port answer every question twice.

mDNS is on for every physical network interface, with no list of names,
because the name is the only way to reach a box with no screen and no
shell. `nix/tests/hardening.nix` checks that two boxes still find each
other.

## AppArmor

AppArmor is always on; there is no switch for it. It puts every
container on the box's Dockers under a profile of its own;
[Docker per account](docker.md#apparmor) says what the profile refuses. Of
the host's own programs, only the few that nixpkgs has a profile for are
confined. A box installed before this gets AppArmor with its next update and
reboot, even if it had AppArmor switched off.

## Opt-in

Each of these can break something, so each is off by default. Turn them on in
the Security pane of the settings page, or from a terminal with the `losos`
client:

```sh
losos options set hardening.malloc true     # GrapheneOS hardened_malloc
losos options set hardening.nosmt true      # disable SMT; about half the cores
losos options set hardening.usbguard true   # block USB devices not present at boot
```

Each command is one Apply, with its own rebuild.

:::note[What hardened_malloc does not reach]
`hardened_malloc` works by preloading, so it does not reach Docker,
containerd or static Go binaries, nor anything inside a container.
:::

## Left out on purpose

`nix/tests/hardening.nix` checks that these stay off:

| Setting               | Why not                                                         |
| --------------------- | --------------------------------------------------------------- |
| strict `rp_filter`    | Drops mDNS replies (the only way to find the box) and breaks overlay networking. It is `2` (loose). |
| no user namespaces    | Stops rootless Docker and containerd.                           |
| `noexec` on `/tmp`    | Nix builds run there, and the nightly rebuild must work.        |

LosOS also leaves these out:

| Setting                      | Why not                                                  |
| ---------------------------- | -------------------------------------------------------- |
| `hidepid` on `/proc`         | systemd does not support it. Services get `ProtectProc=invisible` instead. |
| strict DNSSEC                | Lookups fail behind routers that do not pass it on.      |
| a random MAC address         | The router could not keep one address for the box.       |
| LUKS integrity               | cryptsetup cannot grow such a volume.                    |
