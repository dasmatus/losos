---
title: Hivemind
sidebar_position: 10
mdx:
  format: md
---

# Hivemind

Hivemind is how one box will serve the people of another box that is too
busy, and how pooled storage will be replicated between boxes. Its core,
the format and the sync rules, is in `backend/hivemind`. The box-to-box
link, the edge's failover and replicated volumes are built on top of it in
later releases.

## Objects

A person's files are kept as objects of three kinds:

- a **chunk**: 1 to 16 KiB of a file, cut where a rolling hash of the
  content says, so an edit in the middle of a file changes one or two
  chunks and not the rest;
- a **file**: its size and the list of its chunks;
- a **folder**: its entries, each with a name, a version vector and the box
  that wrote it. A deleted entry stays as a tombstone.

An object's id is BLAKE3 keyed with a key of that person's, over the
object's plaintext. A box that holds the objects but not the key sees ids
that tell it nothing, and cannot check whether a known file is among them.

## Sealing

Each object is sealed with AES-256-GCM under a key derived from the
person's key and the object's id. Every content has its own key, so the
same object always seals to the same bytes and sending it twice is
harmless. A box that receives an object opens it and checks that it hashes
to the id it asked for, so a changed or swapped object is refused.

## Syncing

A box sends only its **head**: the id of the person's root folder and the
version vector, under 100 bytes. Equal heads end the exchange.

- **Lazy fetch.** A box serving a visitor asks for the folders on the path
  the visitor opens and, for a file, its chunks. Nothing else moves.
- **Push.** The box that has everything lists what the other lacks. A box
  that keeps whole subtrees is asked about each folder once and never
  walked into; a lazy box is asked about each id.

A ten-byte edit in the middle of a 200 KB file moves four objects, about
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

The result is the same whichever box merges, and in whatever order the
versions meet.
