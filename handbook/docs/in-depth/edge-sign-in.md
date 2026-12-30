---
title: One sign-in address for all boxes
sidebar_position: 6.6
mdx:
  format: md
---

# One sign-in address for all boxes

An edge that serves several boxes can have one address where people start. A
person types their name there, and the edge takes them to a box that has their
account. They type their password on the box's own page, so no password reaches
the edge.

The LosOS app uses the same address. When it finds an edge that has one, it
shows a single question, **I am** and your name, in place of the edge's boxes.
Boxes that belong to no such edge are still listed in the app.

## Turning it on

Set `losos.edgeGateway.signIn.enable` on the edge. An
[edge gateway machine](edge-federation.md) has it on already. The boxes need
no setting: they name their accounts to the edge once it asks.

The address is `/sign-in` at the edge's address on the local network, for
example `http://<edge>.local:8443/sign-in`, and on the names in
`losos.edgeGateway.landing.hosts`. On the local network it leads to the box's
`.local` name. From the internet it leads to LosOS Cloud at the box's public
name, because the admin pages are closed to the internet.

On an edge that also serves other people's boxes, list the ones that belong
together in `losos.edgeGateway.signIn.boxes`.

## Which box you get

- If one box has your account, you get that box.
- If several have it, you get the same one each time. While that box is busy
  you get the least busy of the others.
- A box that stops answering is left out, so you get another box that has your
  account.
- `anna@den` takes `anna` to the box named `den`.
- A name that no box has leads to a box too, so the page does not say which
  names exist.

Boxes do not copy accounts to each other. A person whose account is on one box
only has nowhere to go while that box is off. People added on the
[People page of the edge gateway](./edge-web-ui.md#people) have an account on
every box that joined it.

## What the edge learns

Each box sends its accounts with its heartbeat, as an HMAC-SHA256 of each name
keyed with the box's own tunnel token. Accounts that are turned off are left
out. Someone who reads the traffic learns no names. The edge knows the token,
so whoever runs the edge can check whether a guessed name has an account. The
edge also sees the name a person types into the page.

Turn this on only for boxes that belong to one household or company. Any of
them can claim to have an account, and a person who types that name may be
taken to it and asked for a password there.
