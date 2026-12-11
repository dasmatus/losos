---
title: No edge gateway found
sidebar_position: 11
slug: /troubleshooting/edge-not-found
---

# No edge gateway found

<div className="losos-symptom">

**What you see:** the Mesh pane says **Searching for edge gateways…** and
when it last looked; the mesh and disk-sharing switches are greyed with
"Needs an edge gateway in reach."; an apply was refused with "no edge gateway
is reachable from this box"; the public name of the box stops answering.

</div>

## What the box looks for

![What the box tries every 20 seconds: the LAN by mDNS; a URL you set is extra; no answer means Searching for edge gateways.](../img/edge-discovery.svg)

Every 20 seconds the box looks for an edge by itself. By default it listens
for an announcement on the local network (`_losos-edge._tcp`), which is how
it finds a [company edge](../types/company-edge) on the same LAN, with no
address to type. If you set `losos.edgeGateway.registrarUrl`, it also asks that
address, which is how it reaches a [LosOS edge](../types/official-edge) or a
company edge elsewhere. There is no default host. An edge counts once its
`/health` answers. The Mesh pane lists every edge gateway the box found,
like a Wi-Fi list: the connected one at the top, then **Available on this
network**. If it found none, the sentence under **Searching for edge
gateways…** says what the box tried:

| The pane says                                                              | Meaning                                                                       |
| -------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| "This box searched its network and asked `<address>`; nothing answered."   | The box tried both. The address is the configured one.                        |
| "This box searched its network and nothing answered."                      | No address is configured, so the box searched only the local network.         |
| "This box could not search its network, and nothing answered elsewhere."   | The box's mDNS service was not running, so it could not find a LAN edge even if one was there. A reboot brings the service back. |

## From the LAN

![The Mesh pane saying Searching for edge gateways, with when it last looked.](../img/mesh-searching.png)

1. **Does the box have the internet?** An edge on the internet needs it, and
   a company edge on the LAN does not. The Overview says whether the box is
   answering, but the box has no "internet" light. Try the edge's address in
   your own browser from the same network. If only the local network works,
   see [Only the local network works](only-the-lan-works).
2. **Is an address set when it needs to be?** Open Settings → Advanced and
   find `losos.edgeGateway.registrarUrl`. Unset, the box searches only the local
   network. Set it only for an edge gateway that is not on that network. A
   company edge gateway on the LAN announces its own, usually `http://<edge>.local:8443`.
3. **Company edge gateway on the LAN: same network segment?** mDNS announcements
   do not cross routers or VLANs. Enter the edge gateway's address as an override
   instead of relying on discovery.
4. **Is the edge announcing itself?** Boxes find a company edge on the LAN
   only when `losos.edgeGateway.lan.advertise` is on. Without it, boxes need the
   edge's address. Whoever runs the edge sets that option.
5. **Is this box enrolled?** An edge only accepts boxes on its allow-list,
   each with a token. Discovery does not need enrolment, but the tunnel
   does. A reinstalled box has a new identity, and whoever runs the edge
   must enrol it again.
6. **Was the edge reinstalled?** The box pins the edge's tunnel key on first
   contact and refuses a rebuilt edge with a new key, on purpose. The
   operator either clears the pinned key on the box or re-enrols the box.
   The pinned key is a file under the box's secrets, and only a rebuild can
   reach it.

## The box reconnects on its own

Once the edge answers again, the next scan finds it within 20 seconds, and
the Mesh pane shows it a few seconds later. The tunnel comes back without a
restart. While the box finds no edge it refuses *turning on*, and
[Sharing is refused](sharing-refused) covers that.

After ten minutes with no edge, a box that shares its storage turns sharing
off by itself and the Mesh pane says **Sharing paused**. A minute after an
edge answers again, the box turns sharing back on, with no action from you.
