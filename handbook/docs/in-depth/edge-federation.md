---
title: Edge federation
sidebar_position: 6
mdx:
  format: md
---

# Edge federation

Anyone may run an edge beside their boxes ([Edge gateway, Edge on the same
LAN](master-proxy.md#edge-on-the-same-lan)). This page is how such a **local
edge** connects to the **official edges** so that a box behind it is reachable
from anywhere, how a box chooses which edge to use, and how a local edge is
delivered without a second installer ISO.

## The structure {#the-shape}

Hub and spoke. An official edge is a **hub**. A user-hosted edge is a
**spoke**. It keeps everything it already has (the registrar, the tunnel
endpoint, the LAN advert, optionally the mesh control plane) and adds one
**uplink** to a hub. Two sites, each behind its own spoke, reach each other
through the hub; a box never connects to another site's spoke directly.

![Site A: a box connects to spoke A over QUIC and announces itself; spoke A connects to the hub on the internet over a QUIC uplink and relays the box with POST /relay; site B is set up the same way. Each spoke runs Traefik on the LAN; the hub runs Traefik with public TLS, routing Host(<box>.<zone>).](/img/diagrams/edge-federation-en.svg)

Three planes, and only two of them federate:

| Plane   | What                                             | Federated?                                                                 |
| ------- | ------------------------------------------------ | -------------------------------------------------------------------------- |
| control | registrar API: register, heartbeat, join, market | the spoke relays its boxes to the hub (`POST /relay`); the market does not |
| data    | QUIC tunnels + Traefik                           | one more hop: hub → spoke → box                                            |
| mesh    | Docker Swarm + Hivemind                          | **no**: each edge is its own Swarm mesh, see "What stays local"            |

## Three tiers

Every link an edge or a box holds has a tier, and the box, the gateway and
the hub all report it:

| Tier      | Link                                                   | Cluster                     |
| --------- | ------------------------------------------------------ | --------------------------- |
| primary   | edge to edge: a gateway's uplink to an official edge   | the **main cluster**        |
| secondary | box to a local edge gateway of its own cluster              | a **secondary cluster**     |
| tertiary  | box straight to an official edge                       | none: the fallback          |

A box never holds a primary link itself. It sees its own link as
`path.tier` in `GET /api/edge` and on the Mesh page, the gateway shows its
hub and clusters on its manage page, and the hub keeps the gateways of the
main cluster, every one on a primary link, in `main-cluster.json` beside its
registry (a gateway's manage page lists its own site's under **Main
cluster**).

### Secondary clusters

One gateway on a network can fail. A **secondary cluster** is one or more
gateways on the same network that serve the same boxes, so a box stays
reachable when one of them stops answering. It is runtime state, made on the
gateways' manage pages: **Start a cluster** on the first gateway, which then
shows the cluster's name, its secret and its address; **Join a cluster** on
each other gateway, with those three. The page calls
`PUT /manage/api/gateway/cluster` (a name alone starts a cluster; a name, the
secret and another member's address join it) and **Leave** calls `DELETE` on
the same path.

The cluster file (`losos.edgeGateway.secondary.file`, by default
`/var/lib/losos-edge/cluster.json`, mode 0600) holds the name, this
gateway's member name, the shared secret and the gateways it was joined
through. The registrar re-reads it on every pass, so starting, joining and
leaving need no restart. The members sync every
`losos.edgeGateway.secondary.interval` over `POST /cluster/secondary/sync`, each
message signed with an HMAC of the secret. Every member receives the list of
boxes the others enrolled, so a box's token works on all of them, and the time
of each box's last heartbeat at each member. Only the member with a box's most
recent heartbeat relays it to the hub, so only one member at a time sets the
box's route on the hub. `GET /manage/api/gateway` lists the members that
answer.

`GET /cluster/secondary` is what a box reads from every edge it finds: the
edge's role, the tier of the links it serves, its cluster and member name,
the members that answer, and on an official edge its official cluster and
peers. A gateway without a cluster file counts as a cluster of its own,
named by its host.

### Official clusters and load balancing

The official edges behind one load balancer form an **official cluster**.
Each names it and lists the official edges boxes may use:

```nix
losos.edgeGateway.official = {
  cluster = "eu";
  peers = [
    { cluster = "eu"; url = "https://eu-1.losos.cfd"; tunnel = "eu-1.losos.cfd:2333"; }
    { cluster = "eu"; url = "https://eu-2.losos.cfd"; tunnel = "eu-2.losos.cfd:2333"; }
  ];
};
```

A box adds the listed peers that answer to the edges it found. On a
tertiary link it stays on the official edge it uses while that edge
answers. Otherwise it takes the one to which a rendezvous hash of its
appliance id gives the highest weight, which spreads boxes evenly across the
cluster and moves only the boxes of an edge that stopped answering.

### Bans

A ban names single edges, whole official clusters, or both:

```json
{ "edges": ["https://eu-1.losos.cfd"], "clusters": ["us"] }
```

A box reads it from `losos.edgeGateway.bansFile` on every scan, and an edge from
`losos.edgeGateway.registrar.bansFile` on every uplink pass. A missing or unreadable file
bans nothing. A banned edge is never chosen. A box on one moves on its own
to another edge of the same tier, and `GET /api/edge` names the edge it
left as `leftBanned`. A gateway whose hub, or the hub's official cluster, is
banned rewrites its uplink to an official peer outside the ban and drops the
old hub's pinned key.

### Custom domains hold a box

A box with a live custom domain stays on the edge that serves the domain.
It keeps trying to connect to that edge while it does not answer and fails
over to no other gateway or tier, because a move would break the domain.
`GET /api/edge` shows the edge as `held`, and moving the box to another cluster
(`POST /api/edge/cluster`) answers 409 with `heldByDomain`. A ban is the one
exception: a ban on the held edge, or on its official cluster, moves the box
like any other, and the box is then held on the new edge. An edge this box
disabled because it was tampered with counts as banned.

## Hub side: a tenant that may relay

A spoke is an ordinary tenant of the hub with one extra attribute, the zone
it may relay under:

```nix
# on the hub (an official edge)
losos.edgeGateway.tenants.acme = {
  hostname = "acme.losos.cfd";           # the spoke's own name, as any tenant
  tokenFile = "/var/secrets/tenant-acme";
  relayZone = "acme.losos.cfd";          # it may relay <label>.acme.losos.cfd
};
```

The spoke periodically sends `POST /relay {appliance_id: "acme", token,
tenants: [{id, hostname}, …]}` using the same authentication, constant-time
check and body cap as `/register`. The hub accepts a relayed box only if
its id is a valid DNS label and its hostname is **exactly one label under
the zone** (`mattbox.acme.losos.cfd`). The relayed set always matches the
latest list: an unlisted box is removed on the next reconcile, and a spoke
that stops sending loses all of its boxes once the heartbeat TTL expires.

Relayed entries are stored in the hub's registry as `<spoke>.<box>` with
`via: <spoke>`. Each gets a port from the tunnel range, a Traefik router
`Host(<hostname>)` and a tunnel service authenticated with the **spoke's**
token; the hub never holds a box's token. The hub operator controls the
zone, the spoke chooses labels inside it, and any invalid box entry is
refused by the hub and logged by the spoke.

:::note[Why boxes do not register with the hub]
Why not let a spoke's boxes register with the hub directly? Because then the
hub operator would have to list every box of every site. With a local gateway,
the official edge needs only one tenant row per site.
:::

## Spoke side: the uplink

```nix
# on the local edge
losos.edge = {
  enable = true;
  lan.advertise = true;                     # boxes find it by DNS-SD
  lan.openEnrolment = true;                 # boxes on the LAN enrol themselves
  uplink = {
    enable = true;
    registrarUrl = "https://register.losos.cfd";   # the hub's API
    tunnelEndpoint = "edge.losos.cfd:2333";        # the hub's tunnel port
    id = "acme";                                   # the tenant row above
    tokenFile = "/var/secrets/losos-uplink-token";
  };
};
```

After computing its own Traefik routes and writing its tunnel file, the
registrar's reconciler relays its **live** tenants (registered, whitelisted
or enrolled, and heartbeating) to the hub. It also renders
`/etc/losos-tunnel/uplink.json`, a tunnel *client* file with one service
per relayed box (`local = 127.0.0.1:<that box's port on this spoke>`, using
the uplink token). A path unit starts `losos-tunnel-uplink` as soon as that
file exists and reconnects whenever it changes. The registrar pins the
hub's tunnel certificate on first contact (`GET /tunnel-pin`, saved to
`uplink.pinFile`), just as a box pins its edge's certificate.

A request for `https://mattbox.acme.losos.cfd/` reaches the hub, which routes
it by TLS SNI into the `acme.mattbox` tunnel service. From there it crosses
the uplink to the spoke's local port for `mattbox` and then the box's own
tunnel, where the box terminates TLS with its own certificate
([passthrough](master-proxy.md#the-edge-cannot-read-the-traffic)), so
neither the hub nor the spoke can read the traffic. Until the box obtains
that certificate, the hub terminates TLS and forwards plain HTTP. The box
itself needs no changes.

**Open enrolment** lets a stock box use a gateway nobody provisioned tokens
for. With `lan.openEnrolment`, the gateway enrols an unknown appliance id
that `/register`s, trust-on-first-use. It keeps the token and hostname
under `/var/lib/losos-registrar/enrolled/`, and every later request
for that id must match. It grants proxy membership only (never `cluster` or
`market`), it is refused on an edge that does not advertise on a LAN (a VPS
must never set it), and the advert says so (`enrol=open`). `losos-registrar
enrol list|forget --dir /var/lib/losos-registrar/enrolled` (on a gateway,
**Enrolled on first contact** on its manage page) shows and drops enrolled
boxes; a box that is still heartbeating re-enrols with the token it holds,
so use `forget` for a box that no longer uses this gateway. The hub keeps
closed enrolment.

A hostname belongs to one box. A box cannot enrol under, or rename itself
to, a name the whitelist lists or another box holds (409), and a name two
boxes still claim is routed to neither, so no box on the LAN can take
another's traffic.

## The box: which edge, and when none

`lososd` already finds every edge in reach (LAN by DNS-SD, the configured
official one by URL) and refuses to turn sharing on when there is none. It
picks one path by this rule:

1. **banned edges are dropped** first ([Bans](#bans));
2. **a custom domain's edge**, while the box has one and the edge is not
   banned ([Custom domains hold a box](#custom-domains-hold-a-box));
3. **a gateway of its own secondary cluster** (secondary): the one in use
   while it answers, else the first by member name. A box in no cluster yet
   joins the cluster in reach with the most gateways (ties by name) and
   keeps it, so it moves between clusters only when its owner chooses that on
   the Mesh page (`POST /api/edge/cluster`). A gateway that names no cluster
   is used but never saved;
4. **an official edge** (tertiary), by [load balancing](#official-clusters-and-load-balancing),
   or the configured edge (`losos.edgeGateway.registrarUrl` and
   `losos.edgeGateway.tunnelEndpoint`) when none is proved official;
5. **none**. Every edge-dependent feature is off. lososd stops the tunnel and
   announce units and refuses to turn sharing on, and the market relay refuses
   requests.

`GET /api/edge` reports the chosen route as `path` (`{name, url, tunnel,
source, tier}`, plus `cluster` and `member` on a secondary link or
`officialCluster` on a tertiary one, or `null`), alongside every edge's
`tunnel` endpoint, reachable clusters and the box's own `cluster`. While
`losos.edgeGateway.tunnel.enable` is on, or an administrator connected the box
to the gateway it uses, `lososd` writes the active path to
`/run/losos/edge-path.env` (`LOSOS_EDGE_PATH_URL`, `_TUNNEL`, `_SOURCE`,
`_TIER`, `_CLUSTER`, `_OFFICIAL_CLUSTER`, `_TUNNEL_PIN`). Path changes
restart `losos-tunnel-client` and `losos-registrar-announce`, and moving to
another cluster also restarts `losos-mesh-join` and Docker Swarm
membership. When no path is available, lososd writes `/run/losos/edge-none`
and stops both units; `ConditionPathExists=!/run/losos/edge-none` keeps
them stopped until an edge answers again. Because both files are under `/run`,
the units connect to the configured edge until the first scan after boot.

The client's `ExecStartPre` pins each edge's tunnel certificate in its own
file: `losos.edgeGateway.tunnelPinFile` for the configured edge, and
`/var/secrets/losos-edge-pins/<host>_<port>.pin` for any LAN gateway or
official peer, so a second edge is never checked against the first's
certificate. The box reuses the same token everywhere (whitelisted on the hub,
saved by a gateway on first contact and created by `lososd` on first start if
missing) and the same public name: `losos.edgeGateway.hostname` must be one
label under the site's zone (`mattbox.acme.losos.cfd`) for the relay to accept
it, and falling back to the official edge keeps that name via its direct
tenant row. The market relay needs no extra switch; it already waits for an
*official* edge to answer, and with none in reach it says `available: false`.

`nix/tests/edge-federation.nix` runs the three machines (hub, gateway, box) and
tests exactly this: LAN path, enrolment, uplink, fall back, off, back.
`nix/tests/edge-clusters.nix` runs two official edges of one official
cluster, two gateways of one secondary cluster and a box: the cluster sync,
the primary links, failover between the gateways, the tertiary fallback, a
ban on an edge for the box and for a gateway, and the custom domain's hold.

## What stays local

- **The mesh.** Hivemind replication and mesh compute run inside one Docker
  Swarm mesh on the encrypted `losos-mesh` overlay, and that mesh is the edge
  the box joined. A gateway manages the Swarm of its own site
  (`losos.edgeGateway.cluster.enable`, on in the image), and the boxes there
  [join it by themselves](docker.md#sharing-switch) once they share with their
  network. The hub does not bridge two sites' Swarm meshes, and
  nothing here forwards Swarm's 2377/7946 ports over the uplink. Cross-site
  pooling is a follow-up with its own design.
- **The market.** The box refuses trading unless an *official* edge is
  in reach ([Official edges](master-proxy.md#official-edges)); a spoke is
  official only if it passes the edge gateway checks itself, and a relayed box is not a hub tenant, so no `/market/*` call
  can be made on its behalf. The relay makes the box reachable over HTTP and
  does nothing else.
- **The passport.** A spoke does not forward the hub's `/passport`; a box
  checks every edge it reaches for itself, and one that uses the market
  through the hub reaches the hub itself, over its own internet.

## Custom domains behind a local edge

[Custom domains](master-proxy.md#custom-domains) work for a box behind a local
edge too, under one rule. Only the official edge routes a domain. The local
edge never serves a zone, never checks a record and never requests a
certificate from Let's Encrypt. It carries the official edge's traffic to the
box on the same relayed service that already carries the box's own hostname.

The hard part is trust. A local edge is somebody's machine, and its `/relay`
list says "my box `mattbox`". If the official edge accepted that and routed
`mattbox`'s domains there, anyone running a gateway could name their box
after someone else's, take their domain and get a valid certificate for it.
So the box has to say which local edge it is behind, and the local edge
cannot say it for the box.

The box does that with a **relay pass**:

1. The box asks the official edge for its domains view, as it already does
   every two minutes, over its own internet and with its own token. The
   answer now contains `relay_pass`, `v1.<hour>.<64 hex>`. The hex is an
   HMAC-SHA256 over the box id and the hour, under
   `/var/lib/losos-registrar/relay-pass.key`. That key never leaves the
   official edge, and the registrar makes it on first start.
2. lososd writes the pass to `/run/losos/relay-pass` (root only) and drops
   it from what the admin page gets.
3. `losos-registrar announce` reads the file on every register and
   heartbeat and sends the pass to whichever edge the box uses. A local
   edge keeps it in memory, only if it has the right format.
4. The local edge's uplink sends each box's pass with the box in
   `POST /relay`. The official edge checks it. A valid pass binds the box to
   that local edge.

A pass is valid for the hour it was issued in and the two after. A local
edge the box has left can replay what it last saw for at most that long,
and never over a newer pass from another local edge, because a binding only
moves to a pass at least as new. The local edge can relay its own boxes
without one. They just get no domains.

On top of the binding, the box has to be **in the mesh**. It must have
joined this official edge's cluster with `/cluster/join`, which records its
compute window under its own id. A box with only a tunnel gets its hostname
and nothing more. And if the box is also registered with the official edge
directly, the direct path is used and the local edge is not.

### The route table

The registrar keeps the table itself, the same way it keeps its registry.
There is no database to run. Each reconciler pass works out which routes
should exist and builds the Traefik routers from that. When the table
changes, the registrar rewrites `/var/lib/losos-registrar/relay-routes.json`
beside `registry.json` and logs each route it adds or removes:

```json
{
  "bindings": {
    "mattbox": { "spoke": "acme", "epoch": 493281 }
  },
  "routes": [
    { "domain": "cloud.example.org", "tenant": "mattbox", "spoke": "acme", "service": "acme.mattbox" }
  ]
}
```

`bindings` records which local edge each box sent its pass through, and the
hour of that pass. The registrar reads that part when it restarts, so the
routes exist again on its first reconciler pass instead of waiting for every
local edge to call `/relay` again. A binding whose pass has expired is
ignored. `routes` is the table those bindings produced, written for you to
read. The registrar plans it again from the bindings and never loads it. The
box's name in the edge's zone, `<label>.<zone>`, goes the same way as its
domains, so the CNAME target reaches it too.

:::note[The gateway's copy is for reading]
The local edge gets its own rows back in the `/relay` answer. The gateway
writes them to `/var/lib/losos-registrar/hub-routes.json` and logs each
change. That file only tells you what the official edge routes to your gateway.
Nothing on the local edge routes by it.
:::

### Turning it on

On the official edge:

```nix
losos.edgeGateway.dns = {
  enable = true;                 # the zone and custom domains
  relayRoutes.enable = true;     # and the route table
};
```

Nothing else runs for it. Both the table file and the pass key are stored
in the registrar's state directory. Nothing changes on the local edge or the box.
Both use the pass once they run a build with this change.

`edge/registrar/tests/domains.rs` runs the whole path against real
registrars. A box behind a gateway gets its domain, a box outside the mesh
gets nothing, and three forged passes get nothing. `nix/tests/edge-dns.nix`
boots machines with the NixOS configuration. It checks the key file, `/relay`
with a pass, the binding being written to `relay-routes.json`, and the binding
still being there after the registrar restarts.

## Delivery: the gateway on a machine of its own

The gateway runs in 512 MB of memory, and so does its installer. It keeps
one Docker, the mesh's, where a box has several, and compresses the memory
nothing is using (`modules/edge-memory.nix`). `nix/tests/edge-memory.nix`
holds it to that with a box attached, fifty people on its page and eight
large downloads. Virtual machines, AI models, Tor and I2P need more on top.

Three forms, one configuration:

1. **A VM image**, `nix build .#losos-disk-edge-qcow2` (`nix run
   .#losos-disk-edge-qcow2-run` boots it in QEMU), attached to every tagged
   release as `losos-edge-gateway-<tag>.qcow2`. It is
   `nixosConfigurations.edge-gateway`: the edge module with
   `losos.edgeGateway.appliance.enable` (`modules/edge-gateway.nix`), which sets
   `lan.advertise` and `lan.openEnrolment`, reads the uplink at runtime from
   `/var/lib/losos-edge/uplink.json` so one image serves every site, and
   makes its own tunnel certificate on first boot. Like a box it has no
   shell: no console login, no SSH, no root password. Its screen shows the
   manage page's address and the key that signs in there. Boot it on
   Proxmox, libvirt or VirtualBox with a NIC on the LAN; boxes installed from
   the stock ISO find it within a minute. Then open the manage page and,
   under **Hub**, enter the tenant row the hub operator gave you: the tenant
   id, the registrar URL (for example `https://register.losos.cfd`), the
   tunnel endpoint (`edge.losos.cfd:2333`) and the token. **Stop relaying**
   clears it. The page calls `PUT` and `DELETE /manage/api/gateway/uplink`.
2. **An installer ISO**, `nix build .#losos-edge-iso`, attached to every
   release as `losos-edge-gateway-installer-<tag>.iso`. It puts the same
   gateway on a PC. The medium and its screens are the box installer's, but it
   carries the finished system (`losos.installer.carriedSystem`,
   `nix/edge-installer/`), so the install copies it and needs no network. It
   erases every disk in the PC after a ten-second countdown that any key
   cancels. The gateway's whole root is one encrypted volume over those disks.
   A TPM 2.0 chip opens it. Without a chip the key is on the boot partition,
   as on a box. The gateway does not update itself. To update it, install a
   newer release, which erases its settings and its list of boxes.
3. **An existing NixOS machine**: import `nixosModules.edge` and either set
   `losos.edgeGateway.appliance.enable = true` (the image's configuration) or
   write the options above by hand, as the two-VM demo and
   `nix/tests/edge-lan.nix` do.

The hub side for the official edges is one tenant row per site. The Vercel
host has the same `/relay` route and so can *accept* a spoke for a demo,
but with no tunnel on it the data path, as before, needs the VPS.
