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
| the mesh | `docker-mesh` | the box is in a mesh |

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
reaches a daemon, and the account itself cannot reach it either. The one
exception is the box's own [ports plugin](#published-ports), which runs inside
the daemon. The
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

## Published ports

The box's firewall opens a port for the LAN while a container or a Swarm
service publishes it (`docker run --network front -p
8080:80`, `docker service create --publish 8080:80`), and closes it when the port is gone. Nothing has to be
set for a port. Three kinds stay shut:

- a port published on `127.0.0.1`, which is meant for that Docker alone;
- a port a container on the host network listens on without publishing it;
- every port of the mesh's Swarm on a box that uses an edge, since whoever runs
  the edge can decide what is published there. They stay shut when the tunnel is
  turned off later.

Rootless Docker may not change the box's firewall, so two parts share the work.
Each daemon runs a
[managed Docker plugin](https://docs.docker.com/engine/extend/),
`losos/ports`. It reads the daemon's list of published ports and reports it
every two seconds. It has no capabilities and an AppArmor profile of its own.
On the box, the service `losos-docker-ports` takes the report and opens a port
only if that account's daemon, and no other program, listens on it. A container
can therefore never open a port of the box itself, even if it took over the
daemon. When the plugin or its daemon stops, its ports close.

Only private addresses get through (`10.0.0.0/8`, `172.16.0.0/12` and
`192.168.0.0/16`), and only over IPv4. Your router is not touched, so nothing
becomes reachable from the internet. `losos.docker.openPorts = false` turns this
off, and an edge itself has it off. **Settings → Logs**, with **The whole
journal** as the service, shows each port as it opens and closes.

`nix/tests/docker-ports.nix` checks this from a laptop on the LAN of two boxes.

## Store services

A service from the Store runs on the Docker of the account it runs as.
The store's sync worker makes each one a stack of its own, `store-<id>`, which
runs the container under `docker-<account>` on the host network, with no
capabilities and no new privileges. Its `/data` is its own folder in the
account's data domain. The
account's home stays closed to its group and to others: an access list lets
`docker-<account>` pass through it to that folder, but not list it, and
leaves what the container writes readable by the account. Add-ons still run on Podman as `notshared`.

PostgreSQL, Redis, MariaDB and MySQL from Docker Hub run as the database user
of their own image. The box checks that they answer before it calls them
running, and hands them their password as a Swarm secret. For any other
image the box uses the health check the image brings, if it has one, and the
values you typed are settings of the service. An image that must start as
root with extra rights, such as `nginx`, does not run here.
`nix/tests/store-docker.nix` runs a service and a database this way.

![Store showing System services with Jellyfin installed alongside Home Assistant, Paperless-ngx and Immich ready to install.](../img/store-services.png)

## Stacks

Apps ([App format](app-format.md)) and store services are stacks: each
account's Docker is a Swarm of one box, on loopback ports 2471 to 2473, and
`losos-stack` sends it one stack per app. Swarm then starts it after every
reboot, replaces a service that dies, and keeps its secrets and configs. An
update that does not work is rolled back to the version before it.
`losos-stack` fetches the images first and waits until every service has run
steadily, so an install that fails says why.

`127.0.0.1` inside an app is its account's Docker, not the box: apps of one
account reach each other there, but not the box's own services.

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

## AppArmor

Every container runs under an AppArmor profile that the kernel enforces, on top
of the namespaces and Docker's seccomp filter. A container cannot opt out, and
a privileged one is held to the same profile. The profile refuses:

- mounting anything, and making user namespaces of its own;
- writing to the kernel's switches in `/proc` and `/sys`, and reading its keys
  and symbols;
- raw memory and whole disks;
- the socket of a container engine;
- packet sockets, so a container cannot listen in on the network it shares;
- every capability outside Docker's default set, and signals or tracing
  towards a process outside a container.

A container's own files and programs, TCP, UDP and Unix sockets are left alone.

Rootless Docker cannot do this by itself, as it may not load a profile into the
kernel. The box loads the profiles at boot, as root, and a small front before
the container runtime names the profile in each new container's configuration.
If the profile is missing, the container does not start.

There are two profiles. `losos-container` is for a container under runc.
`losos-container-vm` is for the monitor of a container in KVM: the container's
programs run inside the machine, so the monitor may not start any program on
the box at all.

AppArmor is always on; no setting switches it off.
`nix/tests/docker-apparmor.nix` checks plain, privileged and Swarm containers.

## Swarm

Docker Swarm is the box's mesh and its only container orchestration layer,
replacing Kubernetes, k3s, rke2, kubectl and Helm. It runs in a daemon of
its own, `docker-mesh`, apart from the owner's `docker-notshared`, so the
mesh's tasks never run in the owner's account. The same daemon can be a
Swarm manager or worker; the role is picked at run time, so every box boots
the same image. Swarm listens on every address inside the namespace and
advertises the box's LAN address, so port 2377 reaches a manager the same way
any container port does.

Older versions ran the mesh's Swarm on `docker-notshared`. An upgraded box
moves it to `docker-mesh` once: the box stays joined, and an edge keeps its
services and its join tokens. Images are pulled again.
A box that has left the mesh sets the old state aside, so the owner's apps get
a Swarm of their own.

Swarm brings its own plumbing:

- a **built-in routing mesh** on the ingress overlay network, so a service's
  published port answers on every box of the Swarm;
- a **built-in load balancer** (a virtual IP and internal DNS service
  discovery) that spreads requests over a service's healthy replicas;
- service replication, placement constraints, secrets and configs;
- an **encrypted, attachable overlay network**, `losos-mesh`, created at
  `docker swarm init`. Copies of [volumes](docker-volumes.md) travel over
  [Hivemind](hivemind.md)'s own links instead.

Swarm uses ports 2377/tcp (manager) and 7946/tcp and 7946/udp (gossip).
Overlay traffic between boxes uses 4790/udp, and boxes show each other their
public key on 4790/tcp. A box outside the mesh starts `docker-mesh`, and opens
these ports, only once it starts or joins a Swarm. The box's firewall
opens the ports a service publishes ([Published ports](#published-ports)).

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

The kernel lets a rootless Docker do less than a Swarm needs. Two things get
it there.

**Load balancing.** Docker usually spreads requests with IPVS, which only the
box's own root may set up. The daemons here use Docker's nftables backend
(`--firewall-backend=nftables`) instead, which works inside their own
namespaces. A request to a service's address, or to its published port on any
box of the Swarm, goes to one of its tasks at random. When tasks come or go,
Docker changes the rules at once.

**The path between boxes.** Each box makes a WireGuard key and keeps it with
its other [credentials](../reference/credentials.md). `losos-swarm-link` makes the device
on the box and moves it into the namespace of the daemon that is in the mesh,
and every overlay's traffic goes through it, encrypted. lososd's `swarmnet`
plugin finds the other boxes' keys, and `losos-swarm-net@mesh` hands them to the
device from inside the daemon's namespaces. A box's address there
is the start of its public key's SHA-256. Swarm tells its members each
other's addresses, so a key from anyone else fits none of them and is
refused. A network made with `--opt encrypted` works too, and
WireGuard is what encrypts it. Docker still drops a packet for such a network
that did not come through the device.

Names need nothing more: `web` is a service's address and `tasks.web` are the
addresses of its tasks, on every box with a container on that network.

`GET /api/swarm/net` shows what the plugin sees: each daemon's overlay
networks, the boxes on each, the boxes the encrypted path reaches and any it
still waits for.

`nix/tests/swarm-net.nix` boots three boxes and checks all of this from a box
that runs no task of the service: the names, both tasks answering on
the published port of every box, nothing readable on the wire, a daemon
restarted and a box switched off.

An [edge](../types/official-edge.md) that manages a Swarm runs no lososd and so
has no encrypted path: overlays reach from box to box, not to the edge itself.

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
the managers' quorum. When fewer than three managers are left, their leader
promotes the lowest-named worker that has offered its node, so the Swarm gets
back to three. A manager that is only switched off still counts as one.

`nix/tests/swarm-hivemind.nix` boots three boxes that pair over hivemind
and form one Swarm with three managers by themselves. A service then runs
on all three, and one box is switched off while the Swarm moves its task to
a living box. That service keeps no data. One that does
can put it on [a volume with copies on several boxes](docker-volumes.md).

A [job](../manual/jobs) is a service that runs once on one box. lososd starts it,
reads its output and removes it.

### Labels, draining and the compute window

A box's offer also names its Swarm node and three labels: `losos.box` (its
name), `losos.kvm` (whether its containers start in a KVM guest) and
`losos.sharing` (whether it shares its storage). Only a manager can change
a node, so every manager sets each box's labels from its offer, and a
stack can place a service with a constraint such as
`node.labels.losos.sharing == true`. A box's offer counts only for the node
whose own Docker carries that box's name, so no box can drain or relabel
another. Every other label is left as it is.

Before a box goes down, for its nightly reboot or an erase, it is drained.
The unit `losos-swarm-drain` waits on shutdown: it asks lososd to mark the
box's offer as draining, a manager sets the node to `drain`, and the Swarm
moves its tasks to other boxes. Once no task runs on the box any more,
lososd says so and the shutdown goes on, after two minutes at most. When the
box is back, its offer asks for `active` again.

On an edge with the mesh on, `losos-mesh-window` keeps the compute window
each box set: every minute it reads the windows the boxes sent and labels
each box's node `losos.window=open` inside its window, while its owner
shares compute and is away, and `losos.window=closed` otherwise. Work that
keeps to the window is placed with `node.labels.losos.window == open`, and
Swarm stops it when the label turns `closed`. A service paid around the
clock, such as a rented machine, has no such constraint and keeps running.
The window is read in the box's own time zone, and a window that cannot be
read means `closed`. The edge finds a box's node by the engine label
`losos.node`, which `docker-mesh` carries with the box's mesh node name.
lososd keeps every label it does not set, so a box never undoes the edge's.
A box in an edge's Swarm is not drained: only a manager can drain it, and
that is the edge.

`nix/tests/swarm-hivemind.nix` checks the labels and the drain on its three
boxes.

### Locked at rest

A Swarm manager keeps the whole Swarm on its disk: every service, every
secret and the authority that signs the nodes' certificates. The mesh's Swarm
uses Docker's autolock, so that copy is encrypted, and a daemon that starts
again stays `locked` until it is given the key.

Docker makes the key. lososd turns autolock on in any Swarm this box manages,
seals the key as the credential `swarm-unlock-key`
([Credentials](../reference/credentials.md)), to the TPM where the box has
one, and gives it to the daemon after a reboot, a crash or an update, within
a few seconds. If the key cannot be sealed, autolock goes off again, so a
Swarm is never locked with a key that is nowhere. All managers of a Swarm
share one key, and each seals its own copy. A worker holds no copy of the
Swarm and has nothing to lock. An edge that manages a Swarm does the same
without lososd, in `losos-mesh-swarm`.

A worker that is promoted becomes a manager only once the others reach its
port 2377. When they do not, Docker stops its Swarm, and a locked one does not
start again by itself, so lososd restarts the daemon until it gets in. It
tries again at once, then waits longer each time, up to ten minutes.

If the key is lost, for instance because the TPM was cleared, nothing can
open that box's copy again. The same goes for a power cut in the moment
between Docker making the key and lososd sealing it, the first time a Swarm
is locked. When a paired box offers a Swarm, the box gives
its locked copy up and joins again as a new node. A box on its own stays
locked, and **Settings → Mesh → Docker Swarm** says so and lets you leave the
Swarm and start another; the services of the old one are gone. An edge in
that state also needs its operator to start a new Swarm.

The Swarms of one box that run the apps and the store's services
([Stacks](#stacks)) are not locked this way. They are on the box's encrypted
volume like everything else.

`nix/tests/swarm-lock.nix` checks that the key is in no file on the disk, that
the daemon stays locked without lososd, and that the Swarm and its service come
back after a restart, a crash and a reboot.

## Limits

Each daemon user has a systemd user manager from boot, and Docker asks it for
a scope per container (the `systemd` cgroup driver). The scope carries the
container's own memory, CPU and process limits, so
`docker service create --limit-memory 64m --limit-cpu 0.25 --limit-pids 40`
holds each task to them: one that goes over its memory is killed, and one
that wants a whole core gets a quarter of it. A container with no limits can
use what the box has. `cpuset` limits (pinning to cores) are not available.

The user manager runs under the same device policy and sandbox as the daemon.
When a daemon is killed, its containers are ended with it.

`nix/tests/docker-limits.nix` runs Swarm tasks that try to go over each limit.
