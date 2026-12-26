---
title: Virtual machines
sidebar_position: 4.5
mdx:
  format: md
---

# Virtual machines

![The Mesh pane on a box with no edge; Machines sits under Mesh.](../img/mesh-none.png)

A box that shares its disk with the mesh can rent virtual machines on the
mesh, and can host other boxes' machines. The market sells a machine by the
**replica**. Each replica is one copy of the machine with its own disk,
running for a month on the box that hosts it. Payment goes through the
[market](market.md), and every sale is split **half and half** between the
owner of the hosting box and LosOS.

Each replica is one Docker Swarm service on the hosting box: a container that
runs QEMU with the box's KVM and holds nothing else. Its disk is a Docker
volume on that box. The edge's `losos-registrar` sells the replicas and
creates the services; the admin UI's **Machines** page (under **Mesh** in the
sidebar, at `/machines`) is where an owner does all of it.

The same page has the machine a box runs for its own owner, for the agents of
[T3 Code](t3-code.md).

## Who can use it

Only a box that shares its disk (`losos.sharingMyStorage`) is offered
machines, to rent or to host. lososd checks it on every request. A box that
does not share gets `{available: false, reason: "notSharing"}` from
`GET /api/vms`, every action is refused with 409, and the page shows one
greyed sentence instead of the form.

The disk-sharing switch is on the Market pane (see [Market](market.md)). Turn
it on there, and the Machines page offers the form once the change is
applied.

Two more reasons the page can give:

| Reason           | Meaning                                                     |
| ---------------- | ----------------------------------------------------------- |
| `noOfficialEdge` | No edge in reach is one LosOS runs, so nothing can be sold. |
| `notOffered`     | The edge does not sell machines (`losos.edgeGateway.vms.enable`).  |

## What you can start

| Source            | What it is                                                      |
| ----------------- | --------------------------------------------------------------- |
| LosOS             | The LosOS demo disk, pulled as a container image and run as a Swarm service |
| Cloud images      | Systems Quickemu supports that publish a ready-to-boot cloud disk |
| Your own QCOW2    | An image you upload from the Machines page or pick from your files in LosOS Cloud |

The catalogue is `edge/registrar/vm-images.json`, built into the
registrar; an operator can replace it with `--vm-catalogue`. It lists Ubuntu
Server 26.04 and 24.04, Debian 13 and 12, Fedora 43 Cloud, AlmaLinux 10, Rocky
Linux 10, CentOS Stream 10, Arch Linux, openSUSE Tumbleweed, Alpine Linux and
FreeBSD, each from its project's own download address.

:::note[Not the installed appliance]
**The LosOS image is the demo disk, not the appliance.** It is the same
`losos-disk-qcow2` the release publishes, with no disk encryption and no
stateless root (see `nix/disk-images.nix`). It boots with UEFI and asks for
4 GiB of memory, since it runs the box's services and LosOS Cloud. The release job
pushes it as a container image and moves its `stable` tag, which the catalogue
names.
:::

**Most of Quickemu's list is not offered.** Those systems ship installer ISOs
only, and installing one needs a console in the browser, which the page does
not have yet. The page lists them under "systems not offered yet", together
with the few left out for another reason (macOS, whose licence allows only
Apple hardware; Windows, which needs a licence and a console; and a few whose
cloud images have no stable address or come in an archive the importer cannot read).

A cloud image reads **cloud-init**, so the order form takes an optional
`#cloud-config` document or script (up to 16 KiB) that the machine runs on its
first start, for example to install an SSH key. The form suggests cloud-init's
keys [while you write](../reference/code-editors.md). The registrar never sends it
back, since it may hold a password.

### Your own QCOW2

The Machines page uploads a QCOW2 file straight to the edge, with a progress
bar. lososd streams it through without buffering it and without holding its
lock, and the edge checks it as it arrives:

- it must start with the QCOW2 header, or the edge answers 415;
- it must fit the edge's limit (`losos.edgeGateway.vms.uploadMaxGiB`, 32 GiB by
  default), or 413, and its virtual disk may be at most 512 GiB;
- data must keep arriving: after a minute without a byte the upload is
  cancelled.

A box may keep three images. Each is stored on the edge under
`/var/lib/losos-registrar/vm-images/`, mode 0600, and each replica that starts
from it imports it from a single-purpose address that only the buyer's own
machines are given. A replica of an image gets a disk at least as large as the
image's virtual size. Tick **Boots with UEFI** for an image that needs UEFI
firmware; Secure Boot is off either way.

### An image from LosOS Cloud

**From LosOS Cloud** on the Machines page picks a QCOW2 file out of your own
files there. The page says who will be able to read the image, and once you
agree the box sends a copy to the edge, where the checks above apply to it.
The box copies one image at a time and does so by itself, so you can close the
page. **Stop** cancels the copy, and the edge deletes the part it had
received. When the copy is complete, the image is listed with your other
images. The file in LosOS Cloud stays as it was, and later changes to it do
not reach the copy. A restart of the box or a rebuild, such as the nightly
update, ends a copy: start it again afterwards.

## Replicas and the price

A hosting box lists machines priced **per replica-month**, with the number of
replicas it offers (at most 16). A buyer picks a system, a name, a host's offer
and a number of replicas (at most 10, and no more than the host has free), and
pays the USDC invoice from the wallet on the Market pane.

Every replica on one edge has the same size: `losos.edgeGateway.vms.cpu` vCPU,
`memoryMiB` of memory and `diskGiB` of disk (1, 2048 and 20 by default), or
more where an image asks for more.

**The split is fixed at 50%.** The machine checkout is held like every
other market sale until the buyer's month ends, with a fee of exactly half
of the total; if the host goes offline for too long, the buyer gets back
the share not delivered (see
[Paid periods and refunds](market.md#paid-periods-and-refunds)). The operator's `losos.edgeGateway.market.feeBps` does not apply to
machines, and the edge makes no machine invoice with any other fee.
At 6.00 USD per replica-month, three replicas cost 18.00 USD; the hosting
box's owner receives 9.00 and LosOS keeps 9.00.

## After payment

Once the edge has confirmed the payment on chain, the registrar's reconciler:

1. picks a place for each replica: a port on the hosting box and one on the
   edge;
2. stores the buyer's cloud-init as a Docker Swarm secret, if there is one;
3. creates one Swarm service per replica, named `vm-<order>-0`, `-1` and so on,
   pinned to the hosting box by the node label `losos.appliance`. The edge
   writes that label itself, on the node whose id the box sent with its own
   token, so no other box can take its name and its machines.

On its first start the service downloads the image into its volume, checks
it, makes the machine's disk from it and starts the guest. A machine that
stops is started again.

The machine takes its whole disk on the box right away, so a guest that fills
it later never takes more. It first checks that the image and the disk leave
8 GiB of the box free. If they do not, the machine never starts and the buyer
is paid back.

With `losos.edgeGateway.vms.domain` set, the edge's Traefik serves port 80 of the
machines at `https://vm-<order>.<domain>`, spread over the replicas, with a
certificate from Let's Encrypt. The requests go through the hosting box's
own tunnel to the edge, so the box opens no port for them. Without a domain
the machines have no address.

The Machines page shows each machine with the state of every replica
(running, getting ready, stopped or failed) and its address, and asks again
every 15 seconds while a replica is still starting.

**When the month runs out** the edge scales every replica to zero
(which sends the guest a power-button signal and waits 80 seconds). Once the
guest is off, its place goes back to the host's listing. The disks stay. They
hold the buyer's data, and removing them is the operator's decision, as it is
for a storage order's volume.

## Hosting machines

A box hosts machines while it is enrolled in the mesh, shares its disk, and
has `losos.vms.host` on (the default). It then joins with `--host-vms true`,
and the edge lets it list machines. Such a box loads the image that runs
machines from its own store, and the replicas' disks are volumes of the
mesh's own Docker daemon (`docker-mesh`, under `/var/lib/losos-docker/mesh`),
on the encrypted data partition and outside every account's files.

Turning either switch off stops new rentals only. Machines that are already
rented keep running and stay reachable until their rental ends.

:::warning[Machines ignore the compute window]
Machines run 24 hours a day. Their services do not require the compute
window's node label, because a machine bought for a month cannot stop each
morning. Offer only as many replicas as the box can run next to its own work:
Swarm refuses one that the box has no memory left for.
:::

### Nested virtualisation

The machines need `/dev/kvm` on the hosting box. On a real mini-PC that is the
processor's VT-x or AMD-V. A box that is itself a virtual machine needs
**nested virtualisation** from its host (`kvm_intel nested=1` or
`kvm_amd nested=1`, and `-cpu host` in QEMU). Without it the operator can set
`losos.edgeGateway.vms.useEmulation`, which runs the replicas in software. They boot,
but slowly, and it is meant for trying the feature out, not for selling it.

## Operator setup

On the edge:

```nix
losos.edge = {
  market.enable = true;   # machines are sold on the market
  cluster.enable = true;  # and run on the mesh
  vms = {
    enable = true;
    domain = "vms.example.net"; # optional: https://vm-<order>.vms.example.net
    # cpu = 1; memoryMiB = 2048; diskGiB = 20; uploadMaxGiB = 32;
    # useEmulation = true;      # only without /dev/kvm on the hosts
  };
};
```

The edge itself runs no machine. The registrar connects to the edge's own
`docker-mesh` daemon, the Swarm's manager, over its Unix socket.

For `domain`, point a wildcard DNS record (`*.vms.example.net`) at the edge.
While machines are on, the edge raises Traefik's read timeout on the public
entry point to six hours, so a large upload is not cut off.

## API

On the box, these are fields of [its API](../reference/api.md):

| Field                              | Does                                           |
| ---------------------------------- | ---------------------------------------------- |
| `vms`                              | Catalogue, offers, account, machine states     |
| `vmOrder(input: …)`                | `{listing_id, quantity, image, name, user_data?}` |
| `vmListingCreate(input: …)`        | `{unit_price, capacity}`, per replica-month    |
| `vmListingClose(input: …)`         | `{listing_id}`                                 |
| `vmImageRemove(input: …)`          | `{upload_id}`                                  |
| `vmImageCopyStart(input: …)`       | `{path, name, efi?}`, copy one of the caller's files in LosOS Cloud |
| `vmImageCopy`                      | How far the box's copy is                      |
| `vmImageCopyStop(id: …)`           | Stop that copy, or dismiss it once it ended    |

A QCOW2 is uploaded with `PUT /api/vms/images?name=&efi=1`, whose body is the
file. It takes the same token as the API.

On the edge, beside the rest of `/market/*`: `GET /market/vm-images` (public,
like the list of offers), `POST /market/vms/status`, `POST
/market/vm-images/ticket`, `POST /market/vm-images/remove`, and the two
transfer routes `PUT /market/vm-images/upload/<ticket>` and `GET
/market/vm-images/fetch/<token>`, which take capabilities rather than a tenant
token and are limited to four transfers at a time.

## Safety properties

- A box that does not share its disk can neither rent nor host; lososd
  refuses before the edge is asked.
- The edge accepts machine listings only from a box enrolled in the mesh that
  says it hosts machines.
- The fee on a machine sale is half, written into the escrow invoice.
- An uploaded image is reachable only through a 64-character capability that
  is written only into the buyer's own disks; the upload ticket is single-use
  and lapses after an hour.
- The edge keeps an image unencrypted. Its operator can read it, and so can the
  owner of any box that runs a machine made from it.
- Everyone who may use the Machines page on a box sees the names of its images
  and can start them.
- An image from LosOS Cloud comes only out of the files of the person who asks
  for it. An edge that manages the box cannot ask for one. While it is copied,
  everyone who may use the Machines page sees its name and can stop the copy.
- An image goes only to the edge that proved itself to the box: the box checks
  the edge's TLS key again on every upload.
- The upload ticket is passed to curl in a temporary file, not on its command
  line.
- Nothing the registrar does deletes a buyer's disk.
- The guest is isolated twice: by KVM, and by a container with a read-only
  root, where QEMU has no capability, its own system call filter and a user no
  other process has.
- A guest reaches the internet and not the hosting box, its home network or
  another machine. A firewall in the daemon's network namespace refuses every
  private address to that user; only DNS to the box's name servers passes. If
  the firewall does not load, the daemon does not start.
- The hosting box's firewall drops the machine's port from the local network.
  Only the box's own tunnel reaches it.
- The buyer's cloud-init reaches the hosting box as a Swarm secret, kept in
  memory. This does not hide it from the box's owner, who controls the machine's
  disk and memory: put nothing in a rented machine that its host must not see.

## Not covered

- No console in the browser, so no installer ISOs and no way to log in except
  what cloud-init sets up.
- No live migration: a replica runs on the box it was sold on.
- No snapshots, no resizing a running machine, no choice of size per order.
- No way for two replicas of one order to connect to each other.
