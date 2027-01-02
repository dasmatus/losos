# Box, edge, box

Two LosOS boxes and an edge gateway between them, as VMs on one private
network, set up and taken through the demo's steps by one line:

    curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s -- 

The script downloads pre-built images from the GitHub release, and the demo
disk, too large for a release asset, from the project's registry on ghcr.io. It
checks them against their `.sha256` sidecars. It never evaluates or builds any
LosOS Nix code. Options go after `--`, for example
`| bash -s -- --light --host-mdns`.

## Options

    --full | --light   install from the ISO, or use the demo disk (the default)
    --tag TAG          fetch this release instead of the newest one
    --edge URL|none    the official edge the boxes know (see below)
    --host-mdns        accepted for cleanup; tap bridging is inactive
    --write-only       write stage two and stop
    --dir DIR          where stage two, images and VMs live
    -h, --help         show help

Stage one lists the releases on GitHub and takes the newest tagged one that has
the images it needs, pre-releases included. `--tag TAG` names one instead. `LOSOS_DEMO_MODE`, `LOSOS_DEMO_EDGE`,
`LOSOS_DEMO_DIR`, `LOSOS_RELEASE_TAG`, `LOSOS_DEMO_HOST_MDNS=1`,
`LOSOS_NIX_ARGS` and `LOSOS_DEMO_SU` are the matching environment variables.
`--pull` is accepted for older scripts and ignored.

## The two stages

[`bootstrap.sh`](bootstrap.sh) is stage one. It surveys the machine (Linux on
x86_64, KVM, processors, memory, free disk, optional Nix, runtime tools, OVMF
and mDNS) and resolves the release's assets:

- both modes need `losos-edge-gateway-<tag>.qcow2`;
- light, the default, needs `losos-demo-<tag>.qcow2`;
- full (`--full`) needs `losos-installer-<tag>.iso`.

It writes stage two to `~/.local/share/losos-demo/stage2.sh` with the machine
survey and resolved asset list in `config.json`, then runs it. Stage two can be run
again on its own:

    bash stage2.sh                download missing images and run the demo
    bash stage2.sh download       download only (build is an alias)
    bash stage2.sh demo           same as run
    bash stage2.sh pc [1-9]       plug a new, empty PC into the running full demo
    bash stage2.sh down           stop the VMs; keep disks/images
    bash stage2.sh host-mdns-off  remove the host network device
    bash stage2.sh clean          stop everything and delete the demo folder

Images are downloaded into `<dir>/images` with `aria2c` over 16 connections,
the most it opens to one server. Where `aria2c` is missing, the Bash script
first fetches a standalone one into `<dir>/bin` with `curl` or `wget` and
checks its SHA-256. If that fails, `curl` or `wget` downloads the images.
A cached image is reused when its
SHA-256 sidecar or expected size matches; downloads are verified against the
sidecar when one exists. The edge gateway and the boxes run from CoW QCOW2
overlays so the downloaded images stay unchanged.

Without KVM the VMs run in emulation, where a box takes several minutes to
answer. They are given 15 minutes, not systemd's 90 seconds, to find their disk.

The VMs share a virtual LAN over QEMU's built-in loopback multicast socket
(`socket,id=lan,mcast=230.0.0.1:<port>,localaddr=127.0.0.1`), so no
`vde_switch` is needed and automatic mDNS edge discovery works between VMs.
Stage two runs [`lan-dhcp.py`](../lan-dhcp.py) beside them, which gives the VMs
their addresses on it.
Set `LOSOS_LAN_PORT` to change the port (default `23456`).

## Requirements

The system provides `qemu-system-x86_64`, `qemu-img`, `swtpm` (full mode) and
OVMF firmware. Missing runtime tools are looked up in the standard system
paths, and if Nix is installed only that missing tool is fetched from
`nixpkgs#...`; without Nix the script stops with the package list (`qemu`,
`swtpm`, `edk2-ovmf`/`ovmf`). Nix is otherwise optional and no LosOS package
is built. Nothing runs as root except `--host-mdns`, which uses `sudo`,
`doas`, `run0` or `LOSOS_DEMO_SU`.

| | full | light |
| --- | --- | --- |
| Used when | `--full` is given; wants KVM, 14 GiB of memory and 60 GB of disk | by default; needs 6 GiB and 15 GB |
| The boxes | installed unattended from the installer ISO, with swtpm | CoW overlays of the demo disk |
| The edge | the edge gateway image | the edge gateway image |
| What to expect | two full boxes, with encrypted disks | two boxes already installed, with LosOS Cloud but no disk encryption; they cannot rebuild themselves |

Full mode boots each box from the installer ISO on a 40 GB disk with a virtual
TPM, waits for the unattended install to finish writing the disk, then boots
the installed box. Light mode boots both boxes directly from overlays of the
demo image. The two keep separate box disks, so either can be run after the
other; run `bash stage2.sh down` in between.

## What the demo shows

1. No edge anywhere: each box finds the other by mDNS, by its `.local` name and
   its `_losos._tcp` advert, over the network only. Each looks for an edge,
   finds none, and refuses to share its disk. The other box cannot reach it by
   its public name.
2. The edge is switched on: both boxes discover it on the network by mDNS.
3. The edge enrols each box at its first request and publishes it, through one
   tunnel per box.
4. Box A reaches box B by B's public name through the edge, and back. The admin
   pages answer 403 through the edge. They are served only on the LAN.
5. Both owners let the edge manage their box, and the edge's page lists both
   (light demo).
6. With an edge in reach both boxes accept sharing their disk.
7. The edge is switched off: both detect it, stop their tunnels and refuse
   sharing again, and keep serving their own network.

The edge gateway is discovered through mDNS. The public names resolve to the
edge through the tunnel path.

## A PC that installs itself

In the full demo, an empty PC can join the network and install itself:

1. Open box 1 on `https://127.0.0.1:18081/` and, on its Mesh page, turn on
   sharing with this network's edge gateways.
2. Open the link that `up` printed for the edge gateway. It holds the setup
   code, which the gateway shows on a screen this VM does not have. Make an
   administrator and save the manage key. Then go to **New PCs** and switch on **Install LosOS on new PCs**. Wait until a box shows **Image
   ready**. The first image takes as long as building a system on that box.
3. Run `bash stage2.sh pc`. The VM boots from the network before its disk, like
   a PC somebody plugs in. It finds its disk empty and installs with the box's
   settings. Nothing has to be pressed.

This needs images of a release that has New PCs. The light demo's boxes cannot
build the image. The check [`netboot.nix`](netboot.nix) does the same with an
image made in advance, and adds a PC with a system on its disk, which waits for
**Accept** and is not written to before that.

## The official edge

Besides the gateway VM, the boxes have the address of a public edge,
`https://losos-edge.onrender.com` ([what it is](../official-edge/README.md)).
The gateway on their own network comes first. With the public one in reach the
boxes do not refuse to share in steps 1 and 7; add `--edge none` to see that.

## What differs from a real site

- The edge's certificate: a network with no public DNS cannot get one, so
  Traefik presents its own and the demo accepts it (`curl -k`). A site with a
  public name gets Let's Encrypt.
- The public names point at the edge by `curl --resolve`, where a site's DNS
  would point them.
- The edge has no identity, so it is a company edge: sharing works through it,
  the market does not.
- In the check ([`demo.nix`](demo.nix)) LosOS Cloud does not run. A one-file server answers in its
  place, on the cloud's loopback port, behind the box's real front nginx.
- Boxes in the check send a heartbeat every 5 seconds instead of 30, so
  the demo does not have to wait 30 seconds for each one.
- The VMs' `.local` names exist only on their own multicast LAN, and VM-to-VM
  mDNS works automatically. `--host-mdns` tap bridging is not active with this
  LAN; use the forwards `http://127.0.0.1:18081/`, `http://127.0.0.1:18082/`
  and `http://127.0.0.1:18443/` instead. `bash stage2.sh host-mdns-off` still
  removes a leftover `vde-tap77` device from an older run.
