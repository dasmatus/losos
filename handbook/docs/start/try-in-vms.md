---
title: Try it in VMs
sidebar_position: 6
---

# Try it in VMs

![The Overview of a box running in a virtual machine.](../img/overview.png)

One line on a Linux computer sets up two LosOS boxes with an edge between
them, as virtual machines on a private network, and shows step by step what
they do together:

```sh
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s --
```

Nothing has to be installed first. If the runtime tools (QEMU, swtpm,
OVMF) are missing and Nix is not installed to fetch them, the script says
so and stops. Nothing needs root (except `--host-mdns`, below), nothing is
installed outside `/nix` and the demo folder (`~/.local/share/losos-demo`),
and only this computer can reach the VMs.

## What the script does

It checks the computer first: Linux on x86_64, KVM, processors, memory,
free disk and Nix. Then it writes a second script, `stage2.sh` in the demo
folder, with what it found at the top, and runs it. The second script
builds or fetches everything and starts the VMs. You can run it again later
on its own.

There are two sizes of demo, and the script picks the bigger one the computer
can run:

| | Full | Light |
| --- | --- | --- |
| Needs | KVM, 14 GiB of memory, 60 GB of free disk | 6 GiB of memory, 15 GB of free disk |
| The boxes | installed from the installer ISO, with LosOS Cloud | the admin pages and the parts that connect to the edge |
| The edge | an edge VM that is also the network's router | the [edge gateway](../in-depth/edge-federation.md) |
| Takes | about half an hour with KVM | about 15 minutes, KVM or not, after the first build |

`--full` or `--light` at the end of the one-liner picks the size yourself,
for example `... | bash -s -- --light`.

## What you see

1. Two boxes and no edge. Each finds the other on the network by its
   `.local` name, over mDNS, with nothing set up. Each looks for an edge and
   finds none. Asked to share its disk, each refuses, because there is no
   edge to share through.
2. The edge is switched on. Both boxes find it on the network by themselves.
3. The edge publishes both boxes at their public names, one tunnel each.
4. Box A opens box B by its public name through the edge, and box B opens
   box A. The admin pages are refused through the edge. They stay on the local
   network.
5. Both owners let the edge manage their box, and the edge's own page lists
   both.
6. With the edge there, both boxes accept sharing their disk.
7. The edge is switched off. Both boxes detect it, close their tunnels and
   refuse sharing again, and each keeps serving its own network.

To show it to someone step by step, add `--pause`. The light demo then waits
at each step and prints where to open each box's Mesh page and the edge's
page in a browser.

## Add a new PC

With the full demo running, plug an empty PC into its network and watch it
install itself ([Autoprovision](../in-depth/autoprovision.md)):

1. On box 1's Mesh page, turn on sharing with this network's edge gateways.
2. On the edge's page, open **New PCs** and switch on **Install LosOS on new
   PCs**. Wait until a box shows **Image ready**.
3. Start the PC:

   ```sh
   bash ~/.local/share/losos-demo/stage2.sh pc
   ```

The images contain this from the first release after 0.9.1.

## The official edge

The boxes have the address of one more edge than the one in the demo:
`https://losos-edge.onrender.com`, a public edge that runs only for demos. A
box uses it to answer "is there an edge I could share through", so with the
computer online the refusals in steps 1 and 7 do not appear. Add `--edge none`
to see them:

```sh
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s -- --edge none
```

`--edge` also takes the address of another edge. The public one publishes no
box: it has no tunnel, no mesh and no market, and the edge on the boxes' own
network is always used first. The public edge stops when nobody uses it and
starts again on demand, so the boxes may need a minute to find it. The images
contain the address from the first release after 0.8.0. Older ones ignore it.

To install a real box that has this edge's address, build the demo installer:

```sh
nix build .#nixosConfigurations.iso-demo.config.system.build.isoImage
```

## Open the boxes by name

The VMs answer for `boxa.local`, `boxb.local` and `edge.local` over mDNS,
but only on their own network. The script checks whether this computer has
an mDNS responder (Avahi, or systemd-resolved with mDNS on) and whether
programs ask it for `.local` names (nss-mdns or nss-resolve). If both are
there, add `--host-mdns`:

```sh
curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.sh | bash -s -- --host-mdns
```

It makes one network device, `vde-tap77`, which puts this computer on the
VMs' network. That is the one step that needs root, through `sudo`, `doas`
or `run0`, whichever the computer has. The responder here then receives the
VMs' announcements, and a browser opens `http://boxa.local/` like a box on a
real network. `bash ~/.local/share/losos-demo/stage2.sh host-mdns-off` removes
the device. If a name does not resolve, the firewall may be dropping UDP port
5353 on that device.

## How it differs from a real setup

- The edge has no certificate, because a private network has no public name
  to prove. A real edge with a public name gets one from Let's Encrypt.
- The demo points the boxes' public names at the edge. On a real network,
  DNS does that.
- The edge is a company edge, not an official one, so the market stays off.
- In the light demo LosOS Cloud is not running. A small placeholder answers
  in its place, behind the box's real web server.
