# Two boxes and an edge on one network

This directory is the reference deployment of the two halves of LosOS on
one network: an **edge gateway** (`modules/edge.nix`, the piece that holds a
mesh together and makes boxes reachable) and **boxes** installed from the
installer ISO beside it. `run.ts` stands the whole thing up on one machine,
as QEMU VMs on a private virtual LAN, and walks through what the boxes do
on their own, in the order of the verification checklist
([CHECKLIST.md](CHECKLIST.md)): **scenario A, no edge anywhere** — both boxes
search their network, find nothing, refuse to turn sharing on and say why,
keep serving their owners, and one of them is rebooted to show the state
holds; **scenario B, the edge is switched on** — both find it over mDNS
within a scan, the Mesh pane says so and sharing is allowed; the edge is
powered off and both notice; it returns and the gate reopens. The same
script is the demo and the rehearsal for a real site.

    nix/demo/edge-lan/run.ts build          # download the latest release images
    nix/demo/edge-lan/run.ts build --tag TAG
                                            # download a specific release tag
    nix/demo/edge-lan/run.ts build --iso PATH --edge-qcow2 PATH
                                            # use local images (either can be set alone)
    nix/demo/edge-lan/run.ts up             # LAN, edge, install both boxes, boot, claim
    nix/demo/edge-lan/run.ts walk           # scenario A (edge off), then B, over the API
    nix/demo/edge-lan/run.ts edge off|on    # take the edge away, bring it back
    nix/demo/edge-lan/run.ts publish        # name the boxes, turn their edge path on, reach them through the edge
    nix/demo/edge-lan/run.ts down           # stop (keeps the disks); `clean` wipes

`build` downloads the release assets `losos-installer-<tag>.iso` and
`losos-edge-gateway-<tag>.qcow2` (with their `.sha256` sidecars when the
release has them) from GitHub Releases into the state directory's `images/`,
then links them as `losos.iso` and `edge-base.qcow2`. It asks
`releases/latest` by default, or
`releases/tags/<encodeURIComponent(tag)>` with `--tag TAG` (or
`LOSOS_RELEASE_TAG`); a 404 from `releases/latest` tells you to pass `--tag`
for a pre-release instead of guessing. `--iso` and `--edge-qcow2` skip the
matching download and use the files you give. `aria2c` is used when it is on
PATH (16 connections, resumable) and cached files are checksum-verified;
without `aria2c` the download falls back to `curl -fSL -C -`, then built-in
`fetch()`.

Open <http://127.0.0.1:8080/mesh> (box 1) and <http://127.0.0.1:8081/mesh>
(box 2) while it runs and sign in with the password `up` printed, to watch
the Mesh panes move. The host needs `bun`; it does not need Nix when system
`qemu-system-x86_64`, `qemu-img`, `swtpm` and OVMF firmware are installed. The
VMs share QEMU's built-in loopback multicast socket LAN
(`socket,id=lan,mcast=230.0.0.1:<port>,localaddr=127.0.0.1`), so no
`vde_switch` is needed; set `LOSOS_LAN_PORT` to change the port (default
`23458`). A missing runtime tool falls back to
`nix shell nixpkgs#<pkg>` only when Nix is present on the host. Nothing runs
as root, and the only host ports are the forwards on 127.0.0.1. With
`/dev/kvm` the whole thing takes minutes; without it, budget about an hour
per box for the install and another for its first boot. `LOSOS_BOXES=1` runs
it with one box. Requirements, knobs and the state directory are listed at
the top of `run.ts`.

## The recording

[`../record-driver.ts`](../record-driver.ts) makes the recording of the same walk from the
boxes' own admin UI, in about twenty minutes without KVM: it builds and runs
`checks.losos-edge-lan-two-boxes` ([`two-boxes.nix`](two-boxes.nix) — two
boxes with the real front nginx and admin SPA, one edge, the checklist's
order as assertions) with `LOSOS_RECORD_DIR` set, so the VM script pauses at
each step while [`record.ts`](record.ts) photographs the Mesh pane of both
boxes; [`compose.ts`](compose.ts) then turns the pictures and captions into a
slideshow video. The boxes there are the appliance's control plane rather
than full installs (the install itself is in the installer recordings), which
is what makes the run fit a laptop; the pictures are of the product. The
videos and pictures are project material, not repository content: they live
in the project's `nix/demo/edge-lan/` folder and are linked from Markdown.

## Pooling storage with no internet

This is the answer to "can storage be expanded on the local network with no
edge gateway reachable": a box's **own** disk grows without any edge
(`losos-ctl grow`, a bigger drive, Local mode are never gated), but
**pooling** storage across boxes is the mesh, and the mesh's control plane
(rke2 server, Longhorn, the registrar) runs on the edge machine, so there is
nothing to pool into without one. For a site with no internet, the edge is
one always-on PC on the LAN running `nixosModules.edge` with
`losos.edgeGateway.lan.advertise = true` (the release gateway image enables
it): the boxes find it over mDNS and pooling works with the WAN cable
unplugged. That is the intended shape; a box acting as its own LAN's edge is
not planned.

## What the pieces are

| In the demo | On a company network |
| --- | --- |
| QEMU's loopback multicast socket LAN (`mcast 230.0.0.1`) | the office switch |
| the release edge gateway QCOW2 (`losos-edge-gateway-<tag>.qcow2`) with `losos.edgeGateway.lan.advertise = true`, booted on the multicast LAN | one always-on machine or VM running `nixosModules.edge` with `lan.advertise` on; the existing router keeps DHCP and DNS if it has them (the module does not need to be the router) |
| the boxes: the stock installer ISO, unattended, twice | the same ISO, written to a USB stick, one per mini-PC |
| `run.ts walk` over `/api/*` | the Mesh pane in a browser on the same LAN, [CHECKLIST.md](CHECKLIST.md) in hand |

Nothing on a box is demo-specific: it is the published `install`
configuration, and finding the edge is what every box does
(`backend/src/edge.rs`, [Mesh — Finding the edge](https://losos.dasmat.us/in-depth/mesh#finding-the-edge)).
The release gateway image is the appliance preset (`modules/edge-gateway.nix`),
booted here with a second NIC on the multicast LAN; the edge-side option it turns on,
`losos.edgeGateway.lan.advertise`, is the one a real site sets
([Edge gateway — Edge on the same LAN](https://losos.dasmat.us/in-depth/master-proxy#edge-on-the-same-lan)).

## What is demo-only

- The tenant tokens are fixtures written by tmpfiles; a site issues real ones
  (see the Edge gateway page).
- The edge's hostname is `edge`, so the advert names `http://edge.local:8443`;
  a site picks its own, and `losos.edgeGateway.lan.url` follows the hostname.
- There is no public DNS and no certificate: ACME fails in the VM and is
  logged, not fatal. A site with a public name gets Let's Encrypt as the
  edge module always did.
- The box's `losos.edgeGateway.registrarUrl` is unset by default. Discovery over
  mDNS both opens the sharing gate and is the path the tunnel enrols at
  (`/run/losos/edge-path.env`). Set the option only for an edge that is not
  on the LAN.
- The demo edge is not an open gateway (`losos.edgeGateway.passport.enable` is
  off), so the box shows it with a warning sign ("Not an official LosOS
  edge"): discovery and sharing work, the market stays off. That is also what
  a company's own edge looks like; only a gateway the box can check (an
  owner's passport, a TPM showing a published image, LosOS's payout
  addresses) is official ([Edge gateway, Official edges](https://losos.dasmat.us/in-depth/master-proxy#official-edges)).
- The VMs talk over slirp to the outside: the edge NATs the LAN to its
  own user-mode network, so a box without the edge really has no internet.
- `publish` names the boxes `boxa` and `boxb` and turns their edge path on
  in one Apply each; the edge enrols them on first contact
  (`lan.openEnrolment`) and Traefik answers for `<box>.losos.cfd` on
  <https://127.0.0.1:9443/>, with its own certificate, since there is no
  public name to get one for. [../box-edge-box/](../box-edge-box/README.md)
  runs `up`, `walk` and `publish` from one curl line.
- The walk stops at the gate. `run.ts join N` performs a box's real join
  (the rebuild into mesh mode); the pooled-storage steps of the checklist
  (B3, B4) need the mesh wiring listed at its end, and cannot be shown
  before it lands.
