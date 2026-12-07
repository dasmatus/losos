---
title: Edgeless propagation over Tor, I2P and mDNS
sidebar_position: 5
mdx:
  format: md
---

# Edgeless propagation over Tor, I2P and mDNS

This is the contingency path for a mesh that has to work before the edge
does. The ordinary path (`edgeless.md`, `edge-federation.md`) already drops
the edge on the LAN. This note extends it to boxes that are **not** on the
same network, without reinstating a per-feature proxy.

## Node identity and addresses

A box already has two identities, and neither is replaced here:

* **The box UUID** is a one-way hash of the recovery code
  (`backend/src/boxid.rs`). It identifies the box to the market and the
  edge. It is deliberately not used as a network address: it is a stable
  identifier, not a routing key.
* **The mesh Ed25519 key** (`backend/src/cloud/mesh/identity.rs`) is made on
  first start, lives only in `identity.pk8` under the mesh directory, and
  signs every cross-box request. The other box's key is pinned on first
  contact like SSH's `known_hosts`; a different key under a known name is
  refused, regardless of transport.

An edgeless peer is therefore `name=url`: the name after the `@` in a share
address, and the WebSocket base URL where that box answers `/mesh/v1/link`.
There is no new key and no new handshake. The transports are:

| Transport | Name | URL | Reach |
| --- | --- | --- | --- |
| mDNS | `<host>.local` | `https://<host>.local` | same network only; forced on by `losos.edgeless` |
| Tor | 56-character `.onion` | `wss://<name>.onion` | intended: anywhere Tor reaches, via a local SOCKS proxy (dial not implemented yet) |
| I2P | `<destination>.i2p` | `https://<name>.i2p` | intended: anywhere I2P reaches, via a local router (dial not implemented yet) |

The rule is pure and lives in `backend/edge-path/src/edgeless.rs`, so the
daemon and any admin UI can use the same decision. It validates that a peer
name is a DNS form, that a `.onion` host is 56 base32 characters, that the URL
names exactly that host and uses the right scheme, and that the transport is
enabled. A URL that points at a different name, a mixed-case `.ONION` that is
really a LAN name, or a disabled overlay is refused — there is no silent
fallback to LAN. `backend/src/edgeless_peers.rs` reads the opt-in environment
and turns the accepted entries into the dialer's URL map.

## How a node announces

Announcing is intentionally *not* a new protocol built here:

* **mDNS** already publishes `<hostName>.local` and `_losos._tcp`, and
  `modules/edgeless.nix` forces it on. This is the only transport that
  discovers peers automatically.
* **Tor**: publishing a hidden service is an operator action. A local Tor
  daemon (not installed or started by this repo's Nix modules) publishes the
  box's onion service for `/mesh/v1/link` and gives the owner the `.onion`
  name to put in `losos.cloud.mesh.peers`. The six relays a connection
  already traverses are the reason no edge proxy is added in front of it.
* **I2P**: likewise, a local router publishes the destination and the owner
  adds its `.i2p` name to the peer table.

The peer table is per box and explicit; there is no DHT, no floodfill and no
gossip of peer addresses. That is a deliberate limit: propagating addresses
through untrusted peers would let anyone steer a box's traffic. A name the
owner did not write down is never dialled.

**Implemented:** the WebSocket dialer opens a SOCKS5 connection for `.onion`
hostnames (resolved remotely by the proxy to avoid DNS leak) and an HTTP CONNECT
connection for `.i2p` hostnames. A hidden service for `/mesh/v1/link` can be
published by configuring the local Tor daemon with `HiddenServicePort` in
`torrc`, and the resulting `.onion` address entered into `mesh.peers`. An I2P
destination/tunnel similarly enters `.i2p` addresses via the peer table; the
dialler routes through the local I2P HTTP proxy.

The pure validation layer and opt-in switch remain; enabling overlay addresses
does not install daemons or publish services — those are separate operator tasks.
The documentation below explains how to complete the setup.

## How features are exposed without a per-feature proxy

Every feature that needs another box already speaks the one WebSocket link
at `/mesh/v1/link`, authenticated by the signed, pinned box key. Sharing
files, accepting an offer and co-editing a document all ride that link
(`backend/src/cloud/mesh/`). So the only thing an edgeless remote peer needs
is its address and the callback path to it — the same configuration applies
to every feature, instead of a proxy per feature.

The gate is unchanged: `losos.edgeless` is off by default; when on, it forces
off everything that only an edge serves (tunnel, registrar, mesh cluster,
Longhorn, inference lending) and refuses turning them back on. The peer
overlays are separate, stricter opt-ins (`losos.edgelessOverlays.tor`,
`losos.edgelessOverlays.i2p`), even on an edgeless box, because running a hidden
service is a different decision from not having an edge. Turning on a peer
transport does not turn on any edge-only feature.

## Honest tradeoffs

* **P2P replication is slower.** Files and document updates travel peer to
  peer over high-latency overlay circuits rather than through a local,
  well-connected edge. There is no advantage point for fan-out; each peer is
  contacted separately and retries on its own timer.
* **Less trustworthy.** The overlay hides who runs a box, and certificate
  checks are off on self-signed links. Identity still rests on the Ed25519
  key pinned on first contact, which protects against impersonation *after*
  the first contact; the first contact is a leap of faith. There is no
  marketplace passport, gateway vetting or ban list on this path.
* **NAT-dependent.** Tor and I2P need an outbound connection to their local
  daemon and often a reachable service on the other side. A box behind a
  restrictive NAT, or one whose router is down, will simply be unreachable —
  the dial fails with `Unreachable`, and the existing retry handles it. mDNS
  is confined to one broadcast domain; it cannot cross a router.
* **No volume replication.** The maturita docs are explicit: real
  cross-node volume replication is not implemented. This path does not add
  it. `nix/tests/mesh-storage.nix` proves only the prerequisites Longhorn
  needs (same cluster, disk labels, a reachable path), not a replicated
  volume.
* **Not an anonymity guarantee for the box.** Only the traffic carried by
  the overlay is hidden. Nothing here configures or hardens the Tor or I2P
  daemon, and a misconfigured proxy can leak DNS or the box's address.

## What is and is not enabled

Off by default. `losos.edgeless` keeps its current meaning; the two overlay
flags are additional opt-ins. Enabling them only lets the peer parser accept
addresses of that kind — it does not install a daemon, publish a service or
open a public port. The actual hidden service or destination must be set up
by the operator, and the address they obtain entered in `mesh.peers`.
