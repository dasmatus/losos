# Edgeless mesh presenter demo

Run two complete edgeless LosOS appliances on one private LAN with one line:

```console
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/edgeless/bootstrap.sh | bash -s --
```

The script downloads pre-built images from the GitHub release, and the demo
disk, too large for a release asset, from the project's registry on ghcr.io. It
checks them against their `.sha256` sidecars. It never evaluates or builds any
LosOS Nix flake. Options go after `--`, for example `| bash -s -- --host-mdns`
or `| bash -s -- --iso`.

## Options

    --iso              install both boxes from the installer ISO with swtpm
    --tag TAG          fetch this release instead of the newest one
    --edge URL|none    the official edge the boxes know (see below)
    --host-mdns        accepted for cleanup; tap bridging is inactive
    --write-only       write stage two and stop
    --dir DIR          where stage two, images and VMs live
    -h, --help         show help

Stage one lists the releases on GitHub and takes the newest tagged one that has
the images it needs, pre-releases included. `--tag TAG` names one instead. `LOSOS_DEMO_EDGE`, `LOSOS_DEMO_DIR`,
`LOSOS_RELEASE_TAG`, `LOSOS_DEMO_HOST_MDNS=1`, `LOSOS_DEMO_SU` and
`LOSOS_NIX_ARGS` are the matching environment variables.

## The two stages

[`bootstrap.sh`](bootstrap.sh) is stage one. It surveys the machine (Linux on
x86_64, KVM, processors, memory, free disk, optional Nix, runtime tools, OVMF
and mDNS), picks the box memory, and resolves the release's assets:

- default mode needs `losos-demo-<tag>.qcow2`;
- `--iso` needs `losos-installer-<tag>.iso`.

It writes stage two to `~/.local/share/losos-edgeless-demo/stage2.sh` with the
machine survey and resolved asset list in `config.json`, then runs it. Stage
two can be run again on its own:

    bash stage2.sh                download missing images and boot the demo
    bash stage2.sh download       download only (build is an alias)
    bash stage2.sh demo           same as run
    bash stage2.sh down           stop the VMs; keep disks/images
    bash stage2.sh host-mdns-off  remove the host network device
    bash stage2.sh clean          stop everything and delete the demo folder

Images are downloaded into `<dir>/images` with `aria2c` over 16 connections,
the most it opens to one server. Where `aria2c` is missing, the Bash script
first fetches a standalone one into `<dir>/bin` with `curl` or `wget` and
checks its SHA-256. If that fails, `curl` or `wget` downloads the images.
A cached image is reused when
its SHA-256 sidecar or expected size matches; downloads are verified against
the sidecar when one exists.

Without KVM the VMs run in emulation, where a box takes several minutes to
answer. They are given 15 minutes, not systemd's 90 seconds, to find their disk.

Stage two starts no edge gateway VM. The two boxes share a virtual LAN over
QEMU's built-in loopback multicast socket
(`socket,id=lan,mcast=230.0.0.1:<port>,localaddr=127.0.0.1`), so no
`vde_switch` is needed and the boxes discover each other by mDNS. Stage two runs
[`lan-dhcp.py`](../lan-dhcp.py) beside them, which gives them their addresses. Set
`LOSOS_LAN_PORT` to change the port (default `23457`). In default mode it boots
two edgeless boxes, `boxa` and `boxb`, from CoW QCOW2 overlays of
`losos-demo-<tag>.qcow2` with OVMF so the downloaded image stays unchanged. In
`--iso` mode it creates a disk per box, boots the installer unattended with a
virtual TPM (`swtpm`), waits for the install to finish, then boots the
installed box. Each box gets its own HTTPS forward on the host:

- Box A: `https://127.0.0.1:18081/`
- Box B: `https://127.0.0.1:18082/`

The certificates are the appliances' own self-signed certificates.

## Requirements

The system provides `qemu-system-x86_64`, `qemu-img`, `swtpm` (`--iso` only)
and OVMF firmware. Missing runtime tools are looked up in the standard system
paths, and if Nix is installed only that missing tool is fetched from
`nixpkgs#...`; without Nix the script stops with the package list (`qemu`,
`swtpm`, `edk2-ovmf`/`ovmf`). Nix is otherwise optional and no LosOS package
is built. Nothing runs as root except `--host-mdns`, which uses `sudo`,
`doas`, `run0` or `LOSOS_DEMO_SU`.

KVM is strongly recommended. The two full appliances need about 10 GiB of free
memory, and the demo folder should have 20 GB free (about 100 GB for `--iso`).

## Presenting it

`--host-mdns` tap bridging is not active with the built-in QEMU multicast
socket LAN. VM-to-VM mDNS works automatically; use the forwards
`https://127.0.0.1:18081/` and `https://127.0.0.1:18082/` instead. This is the
only operation that asks for root. An existing tap is never removed unless this
demo created it. `bash stage2.sh host-mdns-off`, `down` and `clean` remove a
leftover `vde-tap77` device from an older run.

`clean` stops the VMs and removes the demo folder, including the generated
`stage2.sh`, images and disks. Run `down` instead to keep disks and images.

The demo's boxes discover each other only through mDNS on their private LAN.

## The official edge

The demo starts no edge, but its boxes have the address of a public one,
`https://losos-edge.onrender.com` ([what it is](../official-edge/README.md)).
For a run with no edge at all, add `--edge none`.
