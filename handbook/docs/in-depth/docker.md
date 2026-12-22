---
title: Docker per account
sidebar_position: 11
mdx:
  format: md
---

# Docker per account

Each account on a box that runs containers has a Docker daemon of its own.
The daemon runs rootless, as a system user made only for it:

| Account | Daemon user | Runs while |
| --- | --- | --- |
| `notshared` | `docker-notshared` | always |
| `shared` | `docker-shared` | the box shares its storage in a mesh |
| `kindashared` | `docker-kindashared` | the box shares with its local gateways |

## Why a separate user

The daemon user is not the account. It has no home folder, no password and
no login shell, and it owns nothing but its image store under
`/var/lib/losos-docker/<account>`. A container runs as that user, or as one of
its sub-ids (from 500000, 600000 and 700000), never as root. A process that
breaks out of a container lands in a user that cannot read the account's files.

## Only lososd talks to it

The socket is `/run/losos-docker/<account>/docker.sock`, in a folder of
mode 700 that belongs to the daemon user. Only that user and root can open
it. lososd runs as root, so it is the one way in. No app, group or TCP port
reaches a daemon, and the account itself cannot reach it either. The
[app format](app-format.md) refuses any Compose file that names a container
engine's socket or address, so an app cannot ask for one.

## Network

A service runs on the host network, as the app format already asks, or on an
overlay network of a Swarm. rootlesskit gives the daemon a network namespace
of its own through pasta, and a port that a container opens there is opened
on the box too. Rootless Docker has no default bridge on a box. Once the
daemon joins a Swarm, Swarm adds the attachable overlay network `losos-mesh`
for traffic between boxes, and a Swarm can have more overlays beside it. How
those work without root is under [Swarm](#swarm-networking-without-root).

## Store services

A service from the Store runs on the Docker of the account it runs as.
The store's sync worker writes one unit per service,
`losos-store-service-<id>`, which runs the container as `docker-<account>`
on the host network, with no capabilities and no new privileges. The
service's values reach it as the unit's credential, never in the unit's
text. Its `/data` is its own folder in the account's data domain. The
account's home stays closed to its group and to others: an access list lets
`docker-<account>` pass through it to that folder, but not list it, and
leaves what the container writes readable by the account. Add-ons still run on Podman as `notshared`.
`nix/tests/store-docker.nix` runs a service this way.

![Store showing System services with Jellyfin installed alongside Home Assistant, Paperless-ngx and Immich ready to install.](../img/store-services.png)

## KVM

Where the box has `/dev/kvm`, a daemon starts its containers in KVM by
default: crun, called as `krun`, boots each container as a small virtual
machine of its own (libkrun) with the container's processes inside. A
process that breaks out of the container lands in that machine's own kernel,
not the box's. The machine's sockets are carried out to the daemon's network
namespace, so a service on the host network still answers on the box's
addresses. A store service's machine gets one virtual CPU and at most
512 MiB of memory, and the box gives it a page only once the machine
touches it.

A box without `/dev/kvm` (an old processor, or a virtual machine without
nested virtualisation) runs its containers with runc as before, and so does
a box inside an emulator such as QEMU without KVM, whose `/dev/kvm` cannot
run libkrun's machine. The processor's KVM module can load a little after
the daemon starts; the daemon waits for it and restarts once to take it.
`losos.docker.kvm = false` keeps runc everywhere. `docker info` shows which
runtime a daemon picked.

The VMM that libkrun runs is the container's own process. It keeps the
container's namespaces, runs as `docker-<account>` with no capabilities and
no new privileges, under Docker's seccomp filter, and sees only the
container's files and its `/data`. Nested virtualisation stays off. Around
the whole daemon, its unit allows only `/dev/kvm` and `/dev/net/tun` as
devices, keeps `/usr`, `/boot` and `/etc` read-only, closes kernel modules,
the kernel log and the clock, and allows only Unix, IP and netlink sockets.

## Swarm

Docker Swarm is the box's mesh and its only container orchestration layer,
replacing Kubernetes, k3s, rke2, kubectl and Helm. The same daemon can be a
Swarm manager or worker; the role is picked at run time, so every box boots
the same image. Swarm listens on every address inside the namespace and
advertises the box's LAN address, so port 2377 reaches a manager the same way
any container port does.

Swarm brings its own plumbing:

- a **built-in routing mesh** on the ingress overlay network, so a service's
  published port answers on every box of the Swarm;
- a **built-in load balancer** (a virtual IP and internal DNS service
  discovery) that spreads requests over a service's healthy replicas;
- service replication, placement constraints, secrets and configs;
- an **encrypted, attachable overlay network**, `losos-mesh`, created at
  `docker swarm init`. Hivemind pools storage over it
  ([Hivemind](hivemind.md)).

Swarm uses ports 2377/tcp (manager) and 7946/tcp and 7946/udp (gossip).
Overlay traffic between boxes uses 4790/udp, and boxes show each other their
public key on 4790/tcp. The box's firewall still decides which published
ports the LAN reaches.

A box can start or join a Swarm on its LAN without an edge gateway, from
**Settings → Mesh → Docker Swarm** or lososd's `/api/swarm` routes:
`GET /api/swarm` reports the status and nodes, and `POST /api/swarm/init`,
`/api/swarm/join` and `/api/swarm/leave` start, join or leave a Swarm. An
edge-connected box instead fetches its worker join token from the edge
registrar and joins the manager named by `losos.cluster.serverAddr` through
`losos-mesh-join`.

`nix/tests/docker-accounts.nix` boots two boxes. It checks which daemons
run, who owns them and who can open their sockets. It also forms a Swarm of
the two `notshared` daemons and runs a service that answers on both boxes.

### Swarm networking without root

The kernel refuses a rootless Docker two things a Swarm needs. lososd's
`swarmnet` plugin and two small units on the box do them instead.

**Load balancing.** Docker spreads requests with IPVS, which only the box's
own root may set up. Every three seconds the plugin asks each daemon which
tasks stand behind each service and writes the same rules for nftables.
`losos-swarm-net@<account>` applies them. It runs as `docker-<account>`
inside the daemon's own namespaces, so it is root there and nobody on the
box. A request to a service's address, or to its published port on any box of
the Swarm, goes to the tasks in turn. When tasks come or go, the rules
follow within about five seconds.

**The path between boxes.** Each box makes a WireGuard key and keeps it with
its other [credentials](../reference/credentials.md). `losos-swarm-link` makes the device
on the box and moves it into the namespace of the daemon that is in the mesh,
and every overlay's traffic goes through it, encrypted. A box's address there
is the start of its public key's SHA-256. Swarm tells its members each
other's addresses, so a key from anyone else fits none of them and is
refused. A network made with `--opt encrypted` works too, and
WireGuard is what encrypts it.

Names need nothing more: `web` is a service's address and `tasks.web` are the
addresses of its tasks, on every box with a container on that network.

`GET /api/swarm/net` shows what the plugin sees: each daemon's overlay
networks, the tasks behind every service, the boxes the encrypted path
reaches and any it still waits for.

`nix/tests/swarm-net.nix` boots three boxes and checks all of this from a box
that runs no task of the service: the names, both tasks answering in turn on
the published port of every box, nothing readable on the wire, a daemon
restarted and a box switched off.

An [edge](../types/official-edge.md) that manages a Swarm runs no lososd, so
overlays and published ports work on the boxes, not on the edge itself.

### Joining over hivemind

A box in the mesh (`losos.cluster.enable`) also forms its Swarm by itself
with the boxes it is paired with over [Hivemind](hivemind.md), with no edge
and no token typed. Every 20 seconds lososd writes the box's offer into a
hivemind folder of its own: the Swarm it is in, its managers and, on a
manager, the join tokens. The offer is signed with the box's mesh key, the
same key that signs the mesh configuration, and a box takes only offers
signed by a key it trusts (`losos.autoprovision.trustedKeys`) and signed in
the last three minutes. A box in no Swarm joins the lowest-named box's
Swarm, as a manager until there are three managers that are ready and as a
worker after that. When no Swarm is offered, the lowest-named box starts
one. Boxes that each started a Swarm before they heard each other end in
one: a box alone in a Swarm with no services leaves it and joins the bigger
Swarm, or the lowest-named box's when they are the same size. A Swarm with
a second box or a service never moves. Managers also clear the dead entry a
box leaves behind when its join fails half way, so it never counts against
the managers' quorum.

`nix/tests/swarm-hivemind.nix` boots three boxes that pair over hivemind
and form one Swarm with three managers by themselves. A service then runs
on all three, and one box is switched off while the Swarm moves its task to
a living box. The service is stateless: a volume stays on the box that
wrote it.

## Limits

The daemon has no systemd user manager to ask for scopes, so it places
containers with the `cgroupfs` driver inside the unit's own cgroup.
Per-container memory and CPU limits are not applied yet. The unit's limits
cover all of the account's containers together.
