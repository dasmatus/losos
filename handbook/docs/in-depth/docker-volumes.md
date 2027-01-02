---
title: Docker volumes on several boxes
sidebar_position: 12
mdx:
  format: md
---

# Docker volumes on several boxes

An ordinary Docker volume stays on the box that made it. When Swarm moves a
service to another box, the service starts there with an empty volume. The
volume driver `losos` keeps a volume in several copies, on boxes that are
paired over [Hivemind](hivemind.md) or [behind the same edge
gateway](#same-gateway), so the data is there wherever the service starts.
Every box in the mesh has the driver.

## Asking for one

In a Compose file:

```yaml
services:
  db:
    image: postgres:17
    volumes:
      - db:/var/lib/postgresql/data
volumes:
  db:
    driver: losos
    driver_opts:
      size: 20G
      copies: "3"
```

For a single service, the same as a mount:
`--mount type=volume,src=db,dst=/data,volume-driver=losos,volume-opt=size=20G,volume-opt=copies=3`.

| Option | Meaning | Without it |
| --- | --- | --- |
| `size` | The volume's size, from `64M` to `4T`. It stays as it was made. | `10G` |
| `copies` | On how many boxes it is kept, from 1 to 5. | `3` |

A name means the same volume on every box, for the same Docker account. The
owner's apps and the mesh's services can both have a volume called `db`, and
neither can use the other's. The first copy goes on the box that makes the
volume, the others on the paired boxes that share their storage and have the
most free space. Each of them must be paired with all the others. If there are
too few such boxes, Docker shows the reason and no volume is made. The space
is taken as data is written, not at the start.

When a paired box is off, it may hold a volume of the name you ask for, and an
empty new one must not replace it. So a new volume needs more `copies` than
there are paired boxes that do not answer. Otherwise Docker names those boxes:
switch them on, unpair them, or ask for more copies.

## Boxes behind one edge gateway {#same-gateway}

Boxes that share with the same edge gateway keep copies for each other, and
nobody has to pair them. Turn on **Share with this network's edge gateways**
on each box. Within about two minutes they know each other, and the Mesh page
lists them as **Same gateway**.

Such a box is trusted with less than a paired one:

- It is given only volumes that the box they belong to encrypts first. A
  volume that is not encrypted stays on paired boxes.
- It keeps its copies apart from its own volumes, under the name of the box
  they belong to. It can neither find nor open that box's other volumes.
- A volume made on it is its own, even under a name another box uses.
- It takes copies only while at least a tenth of its disk stays free.

Paired boxes come first when a new volume chooses its boxes. If you pair two
boxes that share a gateway, they are paired from then on, and a gateway cannot
undo that.

Who is on the list is the gateway's decision. With
`losos.edgeGateway.lan.openEnrolment`, which the
[gateway image](edge-federation.md) has on, any device on its network can join
and be given copies. It sees encrypted data, how large it is, and the names of
the volumes and of the boxes they belong to. It can also delete its copies or
stop answering, as a broken disk would, and a gateway that lies can list only
such boxes. Keep [backups](../manual/backup-and-erase.md) of data you cannot lose.

A gateway lists up to 64 boxes, and drops one it has not heard from for 30
days. Gateways of one [cluster](edge-federation.md) do not share their lists.
When you turn sharing off, the box leaves the list, and the copies it holds
stay on its disk until it shares again.

## What happens when a box is off

A write that an app has flushed to disk (`fsync`) is on a majority of the
copies before the app goes on.

| Copies | Boxes that may be off |
| --- | --- |
| 1 or 2 | none |
| 3 or 4 | one |
| 5 | two |

One box at a time mounts a volume. Several containers on that box may share
it. When that box loses power, Swarm starts the service elsewhere, and the new
box takes the volume over once the old one has not answered for about 30
seconds. Everything flushed before is there. What an app wrote and never
flushed may be lost.

While too few copies are in reach, a flush waits, and the app with it. It goes
on by itself when enough boxes are back. A box that was off copies the blocks
it missed while the service keeps running. A box that comes back with the
volume still mounted can change nothing: the other copies refuse its writes.

`docker volume inspect` shows the size, the boxes and, on the box that has
it mounted, a state: `ready` when every copy has every write, `degraded`
when a majority has, `stalled` when writes are waiting.

## Seeing the storage {#combined-storage}

The **Storage** page shows administrators **Combined storage** once a box in
the mesh is paired with another or shares a gateway with one. There is nothing
to set up. It adds up the storage of this box and those boxes, asks each of them again
every 15 seconds, and lists what every box adds and every volume with its
copies. A volume with copies on boxes this one is not paired with is listed
only if this box has a copy too.

![Combined storage on the Storage page: the total of three boxes as one bar, room for new data in 3 copies, a row for each box, and a volume with 3 of 3 copies.](../img/mesh-storage.png)

**Room for new data** is smaller than the free space of all boxes together,
because every piece of data is kept on several boxes. With three copies on
three boxes, the free space of the box with the least of it is the limit. If
one of the three does not answer, there is no room until it is back: a new
volume could not have its three copies. Volumes that already have three copies
go on working. Of two boxes that are not paired with each other, only the one
with more free space adds room, because one volume cannot be on both. A new
volume always has a copy on the box it is made on, even if that box does not
share its storage.

A volume shows how many of its copies have everything that was saved. An
administrator can read the same figures from the field `hiveStorage` of
[the box's API](../reference/api.md).
Each box counts the boxes it is paired with, so all of them give the same
answer when each is paired with all the others and shares its storage.

## The files of your apps {#apps}

Your apps and the Store's services that run as you keep their files in such
volumes by themselves. Each app gets one volume in three copies. It needs at
least three boxes that share their storage, all paired with each other or
[behind the same edge gateway](#same-gateway), and 10 GB of room for new data.
With fewer boxes or less room, the files stay on this box. The setting is `losos.apps.pool`, on by default.

- **An app you install** starts in the pool.
- **An app you had before** moves there by itself. It runs during the first
  copy and stops for a second, short one. If it does not work from the pool, it
  goes back to its folder and stays there until its next version.
- **The app runs on your box only.** The other boxes keep copies and start
  nothing. The app's folder has the same path as before.
- **With one of the three boxes away** the app goes on. With two away, its
  writes wait until one is back. If two are gone for good, the app's files
  cannot be opened any more. The box's own backups do not hold them, so export
  from the app what you cannot lose.
- **When you turn sharing off**, the box first copies the files back. If they
  do not fit, or two of the three boxes are away, sharing stays on, Apply fails
  and nothing is lost.
- **An app you remove** leaves its files in the pool, as it leaves its folder on
  a box without one.

At most 12 apps use the pool at once.

## Updating a service

An update of a service with such a volume must stop the old task before it
starts the new one (`order: stop-first`, Swarm's own default).

## Deleting one

`docker volume rm` deletes every copy. It refuses while a box has the volume
mounted, and when a majority of its boxes cannot be asked. A box that was
off deletes its copy by itself within a few minutes of coming back.

## Who can read it

The copies are sent over Hivemind's sealed links and stored on each box's
encrypted disk. The rest depends on whose Docker made the volume.

- **The mesh's own services** can start on any of the boxes, so their volumes
  are not sealed against the boxes that hold them: a paired box that shares its
  storage can read the ones it keeps, and a paired box can ask for any
  volume's blocks. Pair only boxes whose owners you trust with the services'
  data.
- **Everything else**, your apps included, is encrypted on your box before it
  is sent. The key is made from the box's
  [recovery code](../reference/credentials.md), so the other boxes hold blocks
  they cannot read. They can see how big a volume is and which parts of it
  change.

On one box, a mounted volume is in a folder that only its own account's Docker
may open.

## How it works

`losos-hivemind` holds the copies, each a database file under
`/var/lib/losos-hivemind/volumes`. It answers for them to paired boxes on
the same LAN port and links as the rest of Hivemind.

`losos-volumes`, a service that runs as root, is Docker's volume plugin. For a
mounted volume it serves a disk to the box's own kernel over a Unix socket
(NBD), with an ext4 filesystem on it. When the filesystem flushes, all blocks
written since the last flush go to every copy as one update from one version
to the next. A copy applies the whole update or none of it, and only if it has
the version before.

To mount a volume, a box asks the copies to refuse every older writer from
then on, and needs a majority of them to confirm. Any two majorities share a
box, so one of those copies has the last flushed write. The new writer updates
a majority to that version before the volume opens.

`nix/tests/swarm-volumes.nix` boots three boxes and runs a service that keeps
a counter on such a volume. The box it runs on loses power, and the service
goes on from the same number on another box. The first box comes back and
copies the blocks it missed, then the second one loses power, and the service
continues on the first.

To see it happen, run `nix run github:dasmatus/losos#losos-demo` on a Linux
computer with Nix. It boots three boxes, saves files through one of them and
cuts the power of the box that serves them, while a page in your browser shows
what a laptop on the same network still gets back. [The demo's
README](https://github.com/dasmatus/losos/tree/main/nix/demo/shared-storage)
says how to run it without a network.

## Copies made by an older version

The first start of this version moves each copy into a new file, because the
database engine it uses, Turso, cannot write to the old ones. The new file is
read back and compared before it takes the old one's place. A power cut on
the way loses nothing: the next start goes on.

- While a box moves a copy, that copy is out of reach. Update one box at a
  time, so that a majority stays.
- The box needs as much free space as the copy takes. Without it the old file
  stays as it is, the copy stays out of reach, and the log of
  `losos-hivemind` says how much must be free. The box tries again every ten
  minutes.
- The old file is kept beside the new one, as `<id>.before-turso`, until the
  volume is deleted.

## Limits

- The boxes and the size are chosen when the volume is made. A copy is not
  moved when a box leaves permanently.
- An app's flush waits for the network. A database on such a volume is
  slower than on the box's own disk.
- All the copies are on boxes that reach each other on one LAN.
- Each account can have 16 of these volumes mounted on a box at a time.
