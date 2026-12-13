---
title: A box with the LosOS edge gateway
sidebar_position: 2
---

# A box with the LosOS edge gateway

An **edge gateway** is a server on the internet that a box keeps a tunnel
open to. Through it, the box gets a public address without opening a port
at home, and joins the mesh of other boxes. The box can trade on the edge
gateway's market too. The project runs the **LosOS edge gateway**, and only
that edge gateway's market pays out.

## What the edge gateway does for a box \{#what-the-edge-does-for-a-box}

| Feature                | How                                                                                                        |
| ---------------------- | ---------------------------------------------------------------------------------------------------------- |
| **Remote access**      | `https://<your-name>.<edge domain>` reaches LosOS Cloud and LosOS Repos through an encrypted tunnel the box opens outwards. The box never publishes the admin pages; they stay LAN-only, even through the tunnel. |
| **The mesh**           | The box joins a Kubernetes cluster the edge runs. Its spare disk becomes part of a shared, replicated pool; its spare CPU runs other people's work inside the hours you allow, only while the box is idle. |
| **The market**         | You get paid for the disk and CPU you share, and you can buy some from others. Buyers pay in USDC, Bitcoin or Monero, or by card through Stripe where the edge takes cards, and the edge keeps a 4 % fee. An edge can take coins only, without card payments, so no business account with a card processor is needed to run the market. The Market pane is under Mesh in the sidebar. |
| **Find my box**        | The edge hosts the page that finds a box on your LAN from a browser.                                        |

![The Market pane: what this box has bought, storage and compute to buy from other boxes, and payouts through Stripe.](../img/market-open.png)

## How a box finds its edge gateway \{#how-a-box-finds-its-edge}

Every 20 seconds the box looks for an edge gateway by itself. By default it
listens on the local network; an address is only an opt-in extra.

![How a box finds an edge gateway: it looks on the LAN by mDNS every 20 seconds, challenges each edge gateway that answers, and four checks decide whether the edge gateway is official; no answer means sharing stays refused.](../img/edge-discovery.svg)

- **On the local network**, by DNS-SD, with nothing to type. An edge set up
  to announce itself publishes `_losos-edge._tcp` over mDNS with the address
  of its API. The box finds it the same way it finds its own `.local` name.
  This is the default.
- **At an address you set**. `losos.edgeGateway.registrarUrl` is unset unless the
  owner sets it under Settings → Advanced. Set it only for an edge that is
  not on the LAN. The box asks it whether or not **Reachable from
  outside your home** is on.

An edge gateway counts as found once its `/health` answers. Several can be in reach
at once, for example a company's edge gateway on the LAN and the LosOS edge gateway over the
internet. The Mesh pane lists them like Wi-Fi: the connected edge gateway
at the top with a checkmark, then **Available on this network**, marked
**On this network** or **Over the internet**, with a sign saying whether
the edge is official. The next section explains that sign. If nothing
answers, the pane shows **Searching for edge gateways…** and what the box
tried: "This box searched its network and asked `<address>`; nothing
answered."

![The Mesh pane with the official LosOS edge found over the internet, marked with a check.](../img/mesh-official.png)

While nothing answers, the box refuses to turn network-dependent sharing
on. Switching storage to mesh mode, **Join the mesh** and **Share this
box's disk with the mesh** are greyed with "Needs an edge gateway in reach.",
and the box refuses any apply that turns one of them on anyway, with the same
reason. A box whose edge went away can still change everything else and can
always turn sharing *off*. After ten minutes with no edge it pauses sharing
by itself, and turns it back on a minute after an edge answers. Your own files and apps never depend on the edge.
The tunnel switch is not gated either. It reconnects when the edge answers
again.

## Official or not

Any edge that answers opens sharing. Only an edge that passes the gateway
checks may run the market, so a box has to tell it apart from any other
edge. Finding an edge and trusting it with money are separate questions.
Anyone may run such an edge. It proves itself on every scan: its owner's
signed passport names it, its TPM shows that a published LosOS edge gateway image
booted untouched, and its settings pay LosOS's share to the addresses every
box ships. The box checks all of it, and the edge counts as official only if
everything passes.

The Mesh pane shows the result as a sign beside each edge's name. A checked
gateway gets a check, with its owner and image in the tooltip. Any other edge
gets a warning, with a tooltip listing what that edge cannot do for this box:
buy on the market, or sell this box's spare storage and compute. An edge the
box caught tampered with gets a stop sign, and the box no longer uses it for
anything. An edge that shows no passport is treated as a
[company edge](company-edge). Discovery, remote access and sharing work,
trading does not, and the Market pane says "The edge gateway this box found did
not pass the edge gateway checks."

![The warning sign beside an edge that is not official, with its tooltip listing what that edge cannot do for this box.](../img/mesh-warning-tooltip.png)

:::note[Until the image and the addresses are published]
Every box ships with an empty list of gateway images and an empty list of
LosOS's payout addresses until the project publishes them. Until then no edge
passes, every edge wears the warning sign and the market is off on every box.
That is the safe direction to fail in.
:::

No LosOS key makes an edge official. What a box trusts is the image
the edge runs, which its TPM vouches for, and the passport its owner signed.

Enrolment at the edge, which decides which box may tunnel through it, is a
separate matter. The edge keeps an allow-list of boxes, each with a token,
and whoever runs the edge adds a box to it.

## Your own domain

A box behind the LosOS edge can also answer on a domain its owner already
has, such as `cloud.novak-family.eu`. The edge does the work that needs the
internet. It runs a small DNS server for its own zone, gives the box a name
there, checks the owner's records, and gets the certificate.

Only an official edge hands out domains, and only to a box whose Stripe
account Stripe has fully checked. That is the account the market pays out to.
It ties the box to a person Stripe has verified, and a stranger cannot borrow
the edge's certificates without one. Until the box has such an account, the
section on the Network pane says what is missing and offers nothing to fill
in.

![The Your own domain section of the Network pane: the box's name on the edge, one domain live, one waiting for its CNAME with the two records to publish, and the field for adding another.](../img/custom-domain.png)

Once the account is ready, the Network pane shows **This box's name on the
edge**, something like `3f9a1c0e7b2d4a55.boxes.losos.dasmat.us`. The name is
made from the box's identity but does not reveal it. To add a domain:

1. Type the domain under **Add a domain you own** and press **Add**.
2. At the company you bought the domain from, add the two records the pane
   shows under it. One is a **CNAME** from your domain to the box's name on
   the edge. The other is a **TXT** record at
   `_losos-challenge.<your domain>` with the value shown. That value proves
   the domain is yours. It is made from the domain, the box's identity and
   its Stripe account, and gives away none of them.
3. Wait. The edge looks the records up itself every half minute and marks
   each one **✓ seen** as it finds it. When both are right the domain turns
   **Live**, the edge fetches a certificate for it, and LosOS Cloud answers at
   `https://<your domain>/cloud/`.

:::note[Domains with nothing in front of them]
A domain with nothing in front of it, such as `novak-family.eu` itself,
cannot carry a CNAME. Use the A and AAAA addresses the pane lists instead.
:::

A box can have up to five domains, and a domain belongs to one box at a time.
Removing it in the pane stops the edge serving it at the next pass. The edge
rechecks a live domain every hour. If the records disappear, it stops serving
the domain after three failed checks in a row, so one DNS hiccup does not
take a site down. If the Stripe account stops being ready, it stops at once.
Either way the pane says why.

If your box sits behind your own edge at home, your domains still work, as
long as the box has joined the mesh. The LosOS edge sends the traffic to
your edge and your edge passes it to the box. Your box tells the LosOS edge
which home edge it is behind, so nobody else's edge can claim your domain.
There is nothing to set up for this.

## Paid by name

A box that has a name on the LosOS edge can take payments at that name.
Someone with MetaMask, Rainbow or any wallet that sends to ENS names types
`mattbox.boxes.losos.dasmat.us` where an address would go, and the money
lands in the box's wallet. The name gives one address, the box's wallet,
which is the same on Ethereum, Base, Arbitrum and OP.

The section **Paid by name** on the Network pane lists the box's names on
the edge. **Bind wallet** asks the wallet to sign one short message. The
wallet made on this box asks for its password, and otherwise the browser's
wallet extension asks. The edge checks the signature and then publishes the
wallet's address at each name. It publishes only an address whose wallet
signed for this box, and only the box can ask, for an administrator signed in
to it. The edge holds the zone, so the name is as trustworthy as the edge
itself. **Unbind** takes the address off again.

The address is public once it is bound, like any address you hand out. The
edge signs its zone with DNSSEC, which is what lets ENS trust the record.

Beside each name the pane says whether wallets find it yet. A wallet asks
ENS, and ENS asks public DNS, which trusts the edge's zone only once the
domain above it points to the edge and vouches for its signatures. Until
then the name reads **Wallets do not find this name yet** or **Wallets do
not trust this name yet**. That is the edge operator's to set up, not
something the box can change. Once it reads **Wallets find this name**,
payments arrive.

The wallet on the Market pane pays names the same way: under **Send USDC**,
type a box's name, or any name a wallet would take, as the **Address or ENS
name**.

A domain of your own can carry the same record. Under each domain the pane
shows a **TXT** record that starts with `ENS1`; add it at the domain itself.
Two conditions apply. Your DNS provider has to sign the domain with DNSSEC,
and the name cannot be a CNAME, because a CNAME carries no other record. A
domain with A and AAAA records, such as `novak-family.eu` itself, works.
The pane says which of these the edge found.

## Settings that matter

| Pane     | Setting                                | What it does                                                            |
| -------- | -------------------------------------- | ----------------------------------------------------------------------- |
| Network  | Reachable from outside your home       | opens the tunnel to the edge                                            |
| Network  | Your own domain                        | adds a domain you own; needs an official edge and a Stripe account Stripe has checked |
| Advanced | `losos.edgeGateway.registrarUrl`             | opt-in edge address, besides mDNS on the local network; unset by default |
| Mesh     | Join the mesh                          | enrols this box in the edge's cluster; needs an edge in reach, the tunnel on and a name of its own |
| Mesh     | Lend this box while I sleep            | lends CPU inside the hours below, while idle; needs the mesh joined     |
| Mesh     | Hours                                  | the daily window, in this box's own time zone                           |
| Market   | Share this box's disk with the mesh    | lends spare room to the pool; needs an edge in reach                    |

## What the edge sees

The edge sees the box's name, its heartbeat, which features it has on, and
the traffic it tunnels. That traffic is encrypted end to end with a key the
box pins on first contact. The edge does not see the admin pages, the owner's password or the disk key. The
[security model](../reference/security-model) lists the trust boundaries.

:::note[The demo edge]
For presentations, the edge's control plane also runs on Vercel at
`losos-edge.dasmat.us`, with its registry in a small database. That host can
register boxes and show them on a status page, but it cannot carry a tunnel,
run the mesh or take payments; those need the real edge server.
:::
