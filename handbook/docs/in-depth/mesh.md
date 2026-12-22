---
title: Mesh
sidebar_position: 3
mdx:
  format: md
---

# Mesh

![The Mesh pane on a box with no edge gateway in reach.](../img/mesh-none.png)

A box can lend spare disk and CPU to other LosOS boxes. Joining is off by
default. The Mesh pane has two switches: join the mesh, and share compute. The
third switch, sharing this box's disk, sits on the [Market](market.md) pane,
because lending disk and being paid for it are one decision. The switch works
whether or not the edge offers the market to this box.

## Docker Swarm mesh {#docker-swarm-mesh}

Each box runs rootless Docker per account (`notshared`, `shared`,
`kindashared`) and uses **Docker Swarm** as its sole mesh and container
orchestration layer, replacing Kubernetes, k3s, rke2, kubectl, Helm and
KubeVirt. The box's own apps run on its local rootless daemons; the mesh is
the Swarm layer boxes join to share storage and compute.

Docker Swarm brings the mesh's plumbing itself, with no separate Kubernetes
control plane:

|                     | Docker Swarm mesh                                         |
| ------------------- | --------------------------------------------------------- |
| Routing             | built-in routing mesh on the ingress overlay network      |
| Discovery & balance | built-in load balancer and internal DNS service discovery |
| Transport           | encrypted attachable overlay network `losos-mesh`        |
| Storage             | Hivemind pools storage over `losos-mesh`                  |
| Ports               | 2377/tcp (manager), 7946/tcp+udp (gossip), 4790/udp (overlays), 4790/tcp (public key) |

:::warning[Keep your own services off the mesh]
Your own apps run on the box's own rootless Docker daemons, not in the mesh.
The box reboots every night at 00:07, and a mesh outage must never take your
own services offline. Keep them separate.
:::

A box can start or join a Swarm on its LAN without an edge gateway, from
**Settings → Mesh → Docker Swarm** or lososd's `/api/swarm` routes
(`GET /api/swarm`, `POST /api/swarm/init`, `/api/swarm/join` and
`/api/swarm/leave`). An edge-connected box instead fetches its worker join
token from the edge registrar and joins the manager at
`losos.cluster.serverAddr` through `losos-mesh-join`.

## Sharing compute

The box takes mesh work only when both are true:

1. The current time is inside the window you set
   (`losos.cluster.computeWindow`).
2. The box is idle (`losos.cluster.idleLoadThreshold`).

Idleness can close the window early. It cannot open it outside the window.

:::note[Unknown counts as busy]
Anything unknown counts as busy: no idleness report, a stale report, or an
edge that just restarted. The edge evaluates the window in the appliance's
time zone.
:::

## Finding the edge gateway {#finding-the-edge}

Edge-routed sharing needs an edge in reach. The Docker Swarm mesh on the LAN
works without one (see above), but a box with no edge in reach cannot use the
edge's registrar or market, whatever its switches say, so `lososd` looks for
one every 20 seconds:

- **on the local network**, by DNS-SD, with nothing configured. An edge
  with `losos.edgeGateway.lan.advertise = true` publishes `_losos-edge._tcp` over
  mDNS with a `url=` record naming its registrar API, and the box finds it
  through systemd-resolved. This is the default.
- **at an address you set**, `losos.edgeGateway.registrarUrl`, only as an opt-in
  override when the edge is not on that LAN. Unset by default; there is no
  baked-in host. The box probes it whether or not the tunnel is
  switched on.

A candidate counts only once its `/health` answers. Several can be in reach
at once, say a company's edge on the LAN and the public one over the
internet. `GET /api/edge` lists them all, LAN first, and the Mesh pane shows
them like a Wi-Fi list: the connected edge gateway at the top with a
checkmark, then **Available on this network** for the rest, or
"Searching for edge gateways…" with when it last looked. The list updates
as gateways appear or vanish. Sharing is allowed while any of them answers.
Growing a box's own disk needs no edge at all, and a LAN Swarm does not either.
An edge is still needed for the internet tunnel and edge-routed sharing. On a
LAN with no internet, that edge is one always-on PC running the edge module,
see [Edge gateway, Edge on the same
LAN](master-proxy.md#edge-on-the-same-lan).

![The Mesh pane searching for edge gateways.](../img/mesh-searching.png)

![The Mesh pane listing a connected edge gateway and others available on this network.](../img/mesh-list.png)

When no edge answers, the box still starts or joins a Docker Swarm on its LAN.
Only `losos.sharingMyStorage` is answered 409 with the reason, and that switch
is greyed with the same sentence. Turning sharing off is always allowed, and
the box can change anything else during an outage. Your own files and apps
never depend on the edge.

A box that shares its storage and then finds no edge for ten minutes turns
sharing off by itself, the way its switch would, and the Mesh pane says
**Sharing paused**. Once an edge has answered for a minute, the box turns
sharing back on. It undoes only its own pause: if you switch sharing on or
off in the meantime, your choice stays. `losos.edgeGateway.pauseSharingAfter` sets
the wait in seconds, and `0` turns the pause off.

Finding an edge and trusting it with money are two different questions. Any
edge that answers opens sharing. Trading on the market is allowed only
through an **official** edge, a gateway that passes the box's checks: its
owner's signed passport, a TPM that shows a published LosOS edge gateway image
booted untouched, and LosOS's fee addresses. The box checks this on every
scan. Each edge's row carries a sign beside its name, a check for a checked
gateway and a warning for any other. The warning's tooltip lists what
that edge cannot do for this box: buying on the market, and selling this
box's spare storage and compute. A company's own edge wears the warning, and
that is not a fault. See [Edge gateway, Official
edges](master-proxy.md#official-edges).

:::note[Try it on virtual machines]
`nix/demo/edge-lan/run.ts` boots two boxes and an edge on one virtual network and
walks through exactly this in the order of the verification checklist
(`nix/demo/edge-lan/CHECKLIST.md`). First with no edge anywhere: nothing found,
sharing refused, local use intact, a reboot changes nothing. Then with the
edge on: found on both boxes within a scan, allowed, edge gone, refused,
back. `bun nix/demo/edge-lan/record-driver.ts` records the same walk from the boxes' admin
UI.
:::

## Sharing storage

Contributed storage lives in the `shared` user's home under an fscrypt
policy. The key is sealed to the TPM. When sharing is off, the key is not
loaded and the directory is unreadable, even to root on the running box. LUKS
protects the box while it is off; fscrypt protects this directory while it is
on.

Contributed files are namespaced per machine.

Hivemind pools storage across the boxes on the mesh, routed over Docker
Swarm's encrypted overlay network `losos-mesh`. It replaces Longhorn: there is
no Kubernetes storage class and no chart on the edge. Every box that joins the
mesh contributes its `shared` data domain, and the market's storage volumes
are replicated between the contributing boxes over the Swarm overlay. The
fscrypt key protects the lender's disk, but it lives on the lender's box, so a
lender can read what lands in its share. A buyer's backups on such a volume are
therefore encrypted on the buyer's box first, with restic and the buyer's
recovery code ([Market](/in-depth/market.md)).

## Selling

Storage and compute can also be sold to other boxes through the optional
market, under Mesh, Market in the sidebar. Buyers pay in USDC, Bitcoin or Monero,
or by card where the edge takes cards. A box shows the market only when an
official LosOS edge is in reach. See [Market](market.md).

## Persistence

Docker Swarm keeps its node state in the daemon's state directory under
`/var/lib/losos-docker/notshared`, and the worker join token lives at
`/var/secrets/losos-mesh-token`. `/var` is in the persistence list, so the box
stays a Swarm member across reboots; without it, the next reboot would drop
the box out of the mesh.
