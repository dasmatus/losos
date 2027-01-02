---
title: The binary cache
sidebar_position: 8.7
mdx:
  format: md
---

# The binary cache

Nix can build every LosOS package from source, but on a mini-PC that takes
hours. So CI builds each package once, signs it and publishes it, and Nix
downloads the result. This page explains where those files are, what the
LosOS cache at `proxy.losos.dasmat.us` does, and what it stores where.

![GHCR sends package information to the LosOS cache on Render, and files straight to Nix. The cache exchanges data both ways with Nix, a totals database on Neon every hour, a paths database on Neon, object storage on Neon and a KV cache on Render. The KV cache is copied to the object storage every minute and can be filled again from there.](/img/diagrams/binary-cache-en.svg)

An arrow with two heads means that data is written and read back. The dashed
arrow is a download that does not pass through the cache.

## Where the files are

The packages are in GitHub's container registry, GHCR, at
`ghcr.io/dasmatus/losos/nix-cache`. Each Nix store path is one artifact there,
named by its hash, with two parts: a short description, the narinfo, and the
compressed package, the NAR. CI signs every path before it is published. Nix
checks the signature against a key it already has, so no server on the way can
change a package without Nix refusing it.

Some programs are needed only once you turn a setting on, such as the storage
programs behind **Join the mesh**. CI publishes those too: it builds LosOS with
every switch on, then asks the cache for each program. A version with a program
missing does not go out to the weekly channel or any other, so turning a switch
on is a download.

## What happens when Nix asks

1. Nix asks `cache.nixos.org` first. It asks the LosOS cache only for what is
   missing there.
2. The LosOS cache looks the path up in its memory. If it is not there, it
   asks GHCR. A path GHCR does not have is a 404, and Nix builds it.
3. The cache sends Nix the narinfo and, in the meantime, asks GHCR for a link
   to the file. The link is signed and is valid for a few minutes.
4. Nix asks for the file, and the cache answers with that link. Nix downloads
   straight from GHCR's storage. If no link is ready and the object storage has
   the file, the cache sends Nix there instead.

When GHCR does not answer, the cache answers 503 and Nix tries again later.

## What is stored where

The cache runs on Render and writes nothing to its own disk. What has to
survive a restart is in four other places:

| Place | What is in it | When it is written |
| --- | --- | --- |
| KV cache on Render | The totals, the last hour's chart, how often each file was downloaded, and how much the object storage has sent this month | Every minute |
| Object storage on Neon | Copies of the small files asked for most, and a copy of what the cache has in the KV cache | Files every ten minutes, the copy every minute |
| Paths database on Neon | The paths each release installs, and the paths the cache had to ask GHCR for | On a release, and at most once a minute |
| Totals database on Neon | A second copy of the totals | Every hour |

**The KV cache** keeps its data in memory only. If it loses the data while the
cache is running, the cache writes its totals back. If the cache starts and
finds the KV cache empty, it fills it from the copy in the object storage.

**The object storage** holds files of up to 1 MB that were asked for more than
once. The cache sends at most 4,000 MB from it in a month, because the free
plan ends at 5 GB. After that, every file comes from GHCR again.

**The paths database** saves the first question to GHCR. The cache reads it
when it starts and every six hours, and answers from memory in between. Nix
never waits for this database.

**The totals database** is read only when the cache starts and has no totals
from the KV cache.

The cache also works when any of the four is not available. Lookups then take
longer, or the totals are less recent.

## On a box

A box does not use the hosted cache. It runs the same program itself, on
`127.0.0.1:8787`, and that program reads GHCR directly, with no database and no
object storage. In front of it, on `127.0.0.1:8790`, the box keeps a copy of
everything Nix downloads, up to `losos.cache.local.maxSize` (8 GB). The nightly
clean-up deletes build tools that the next rebuild needs again, and they then
come from this copy instead of the internet.

The hosted cache is for CI and for people who build LosOS on their own
computer. [LosOS Desktop](https://github.com/losos-project/desktop) runs the
same program as a separate service for its own packages.

## Checking it

- `https://proxy.losos.dasmat.us/stats` shows how many paths were found and
  how many were missing.
- `https://proxy.losos.dasmat.us/nix-cache-info` answers with a few lines of
  text when the cache is running.

The program is `losos-ghcr-cache` in
[losos-project/common](https://github.com/losos-project/common/tree/main/crates/ghcr-cache).
Its README lists every setting. The box's side is `modules/cache.nix`.
