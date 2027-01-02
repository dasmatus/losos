---
title: Hivemind
sidebar_position: 10
mdx:
  format: md
---

# Hivemind

Hivemind is how one box serves the people of another box that is too
busy, and how pooled storage is replicated between boxes. Its core,
the format and the sync rules, is in `backend/hivemind`; the service that
keeps hives on a box and connects to paired boxes, `losos-hivemind`, is in
`backend/hivemind-server`. The edge's failover uses it (below); so do [Docker
volumes with copies on several boxes](docker-volumes.md).

## Objects

A person's files are kept as objects of three kinds:

- a **chunk**: 1 to 16 KiB of a file, cut where a rolling hash of the
  content says, so an edit in the middle of a file changes one or two
  chunks and not the rest;
- a **file**: its size and the list of its chunks;
- a **folder**: its entries, each with a name, a version vector and the box
  that wrote it. A deleted entry stays, marked as deleted (a tombstone).

An object's id is BLAKE3 keyed with a key of that person's, over the
object's plaintext. A box that holds the objects but not the key sees only ids.
It cannot derive the content from them, and cannot check whether a known file
is among them.

## Sealing

Each object is sealed with AES-256-GCM under a key derived from the
person's key and the object's id. Every content has its own key, so the
same object always seals to the same bytes and sending it twice changes
nothing. A box that receives an object opens it and checks that it hashes
to the id it asked for, so a changed or swapped object is refused.

## Syncing

A box sends only its **head**: the id of the person's root folder and the
version vector, under 100 bytes. Equal heads end the exchange.

- **Lazy fetch.** A box serving a visitor asks for the folders on the path
  the visitor opens and, for a file, its chunks. Nothing else is transferred.
- **Push.** The box that has everything lists what the other lacks. A box
  that keeps whole subtrees is asked about each folder once. If it holds the
  folder, it is not asked about anything inside. A lazy box is asked about each
  id.

A ten-byte edit in the middle of a 200 KB file transfers four objects, about
10 KB: the new root, the folder, the file's chunk list and one chunk.

## Merging

Writes made on two boxes at once merge without losing either:

- a write that came after the other wins;
- an edit wins over a concurrent delete;
- a delete made after an edit stays deleted;
- two concurrent edits of one file keep both, the other as
  `name (from box).ext`, or `name (from box) 2.ext` when that name is
  taken;
- two folders changed at once are merged entry by entry.

The result is the same whichever box merges, and in whatever order the versions
are merged.

## Pairing

Two boxes trust each other only once their owner pairs them. One box shows
a 20-character code; the owner types it on the other. Each side proves it
knows the code over its own name, link address and public key, so a box in
the middle without the code can put neither its key nor its address in
place of either side's. A box writes under an id derived from its key, not its
name, so two boxes with the same name never overwrite each other's edits. A code works once, right or
wrong, and for ten minutes. The pairing path answers only while a code is
showing.

## The link

Paired boxes connect over a WebSocket on the LAN port 2334. The link opens
with a handshake in which both boxes sign every message sent so far with
their keys, ECDSA P-521 and ML-DSA-87 together, and the dialling box sends
a key made for that link alone, P-521 and ML-KEM-1024 together. Every
frame after the handshake is sealed with AES-256-GCM under keys from that
exchange, one per direction, and numbered, so a box in the middle can
neither read a frame nor replay, reorder or reflect one. A box that is not
paired is refused at the handshake, apart from one [behind the same edge
gateway](docker-volumes.md#same-gateway), which the gateway names with its key.
That box reaches encrypted copies of volumes and nothing else here.

A box whose people use LosOS Chat also tells its paired boxes who is on it:
each person's sign-in name and the name they chose. It says so every half
minute, and nothing is kept on a disk. LosOS Repos offers those people when
someone [shares a repository](../manual/losos-repos.md#choose-who-works-on-it).

## Candidates

A person's hive is stored on their home box, the first box the edge sent them
to. While the home box is busy, it sends their head to the paired boxes
the edge suggests, and the box they sign in on fetches only what they open.
The other candidates delete their copy at once; the one they used deletes
it when the session ends. Only a box that shares its storage accepts other
people's data, and it holds only sealed objects it has no key for.

## Failover

Each heartbeat tells the edge how busy the box is and, from hivemind, its
key, whether it shares its storage and which boxes it is paired with. When
a box has been busier than 1.5 per core for a minute, or its heartbeat is a
minute late, the edge sends its names to one paired box that shares its
storage, both sides having paired each other, and goes back once the home box
has not been busy for five minutes. The edge still only passes TLS
through: before that, the home box has sent its own certificates over the
paired link, and the standby answers at the home's names with them. While
busy, the heartbeat's answer names the candidates, and the home box sends them
its people's heads as above. The edge holds no key and reads nothing.

## Shared folders

A shared folder belongs to no person and has no home box: every paired box
that holds it keeps its own copy and writes into it. A box gathers the
folder by asking each paired box for its head, fetching only the objects it
does not hold and merging, so writes made on different boxes all stay. The
mesh's configuration ([Autoprovision](autoprovision.md)) is one: each box
writes only its own place in it, signed, and the box that reads it decides
by the signatures what to take.

## In the admin pages

Hivemind runs while the box shares something: with this network, with the mesh,
or the mesh's configuration ([Autoprovision](autoprovision.md)). A box that
shares nothing keeps the copies it has and serves none of them.

**Mesh** has a **Hive** section. It lists the boxes this one is paired
with and the address each one's link answers on, and it marks the box the
edge has this box's people on while it is busy. It also says whether this
box stands in for others, which it does only while it shares its storage.
Under the list, **Show a code** shows this box's pairing code, and the
form beside it pairs with a box that shows one: type that box's name, such
as `other-box.local`, and its code. Only administrators see the section.
On a network with no edge gateway, paired boxes that share also form one
[Docker Swarm](docker.md#sharing-switch), so pair only boxes you trust with
each other's services.

![The Hive section on the Mesh page showing this box marked Can stand in, paired boxes attic.local and garage.local with garage.local marked Serving this box's people, Show a code, and the pairing form.](../img/mesh-hive.png)
