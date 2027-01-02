---
title: A company with its own edge gateway
sidebar_position: 3
---

# A company with its own edge gateway

A company runs several boxes on one network and an edge server of its own,
either on that network or on a server it rents. Everything stays inside the
company. The boxes find the edge on the LAN, share disk and CPU among
themselves, and answer under the company's domain through the company's
edge. On a network with no internet at all, this is how you pool storage.
One always-on machine on the LAN runs the edge, and the boxes find it on
their own.

## What is the same as the LosOS edge

- Remote access under the edge's domain, with no ports opened on the boxes.
- The mesh, with a shared, replicated disk pool and spare compute across the
  company's boxes, scheduled inside each box's own hours.
- Discovery on the LAN. A box on the same network finds the edge within one
  20-second scan without being told its address, and the Mesh pane shows it
  as **On this network**.
- The admin pages of every box stay LAN-only.

![The Mesh pane on a company network: the office edge found On this network, with the warning sign because it is not official.](../img/mesh-company.png)

## What is different

- **No market, unless it is a checked edge gateway.** A company's edge usually
  shows no edge gateway passport, so every box treats it as unofficial;
  [official or not](official-edge#official-or-not) explains the check. Its
  row on the Mesh pane shows the warning sign, and the Market pane says "The
  edge gateway this box found did not pass the edge gateway checks. Sharing
  storage through it works; trading needs a checked LosOS edge gateway in
  reach." The company's own boxes share storage and compute among themselves
  for free, which is the purpose of this setup. A company that wants the market
  through its own edge runs the published gateway image on a machine with a TPM
  and signs a passport for it; it then pays LosOS's share like any other
  gateway.
- **The company holds the keys.** The tunnel key pair, the cluster token and
  the allow-list of boxes are stored on the company's edge. None of the
  company's data or traffic goes to the LosOS project.
- **Updates still come from the project.** A company can point its boxes at
  a fork instead, because the upgrade source is a setting.

## Setting it up

### On a spare PC \{#on-a-spare-pc}

Every release has an installer for a ready-made edge gateway,
`losos-edge-gateway-installer-<version>.iso`. It is for an edge on your own
network, on a PC that does nothing else.

1. Write the file to a USB stick, as you would
   [the box's installer](../start/install#steps).
2. Plug the PC into the network by cable and start it from the stick.
   **Every disk in that PC is erased** after a ten-second countdown. Any key
   stops it.
3. When the screen says the edge gateway is installed, remove the stick and
   press any key.
4. After the restart the screen shows an address and a key. Open the address
   in a browser on the same network and sign in with the key. Boxes on that
   network find the gateway on their own.

The installer needs no internet. The gateway does not update itself: a newer
version means installing again, which erases its settings.

![The end of the install: the LosOS edge gateway is installed, remove the stick and press any key to restart.](../img/edge-installer-done.png)

### On a server with NixOS \{#on-a-server-with-nixos}

The edge is also a NixOS module that ships with LosOS, `nixosModules.edge`. You
install the edge server the same way a box is configured, with a short Nix
file. It names the public domain, the boxes allowed to connect, whether to
run the mesh control plane, and whether to announce itself on the LAN. The
operator's guide is in [Edge gateway](/in-depth/master-proxy.md) and
[Mesh](/in-depth/mesh.md). The repository also contains a demonstration of
exactly this setup under `nix/demo/edge-lan/`: two boxes and an edge on one
virtual network. `run.ts` boots it, and `CHECKLIST.md` lists its steps in
order.

![The screen of an edge gateway machine from the demonstration: it announces itself on the network, and the boxes on that network find it on their own.](../img/edge-gateway-tty1.png)

In short:

1. Install NixOS on the edge server and import the module.
2. Set `losos.edgeGateway.publicDomain`, list each box under `losos.edgeGateway.tenants`
   with a token file, and turn `losos.edgeGateway.cluster.enable` on for the mesh.
3. For an edge on the company's own network, set `losos.edgeGateway.lan.advertise`
   to `true`. The edge then announces itself over mDNS, by default as
   `http://<edge>.local:8443`, and opens its API to the LAN. Every box on
   that network finds it with no configuration.
4. On each box, give the box a name of its own and turn **Reachable from
   outside your home** on, both under Network, then turn **Join the mesh**
   on. The box signs in to the edge with its tunnel key, and every box
   starts with the same name, which the edge accepts only once. Boxes on
   the same network find the edge gateway over mDNS with nothing configured. If the
   edge is *not* on the same network, enter its address under Settings →
   Advanced, in `losos.edgeGateway.registrarUrl`. mDNS announcements do not cross
   routers. An address on the internet must start with `https://`; `http://`
   works only on a private network.

## Managing the boxes from the edge

The company's edge gateway manages every box that joined it. The people who run
it change the options of all boxes once, on one page of the gateway, and every
box takes them, also one that was off or joins later.

1. On the edge, set `losos.edgeGateway.manage.enable` (an edge gateway machine
   has it on). Its screen shows the address of its page and a setup code.
2. Open that address, for example `http://<edge>.local:8443/manage/`, and follow
   the [first-time setup](../in-depth/edge-web-ui.md#first-time-setup): type the
   code, make your administrator account and save the manage key.
3. On each box, open Settings, then Mesh, and connect it to the gateway. From
   then on its option pages are under **Managed by the edge** in the sidebar and
   only show the values.

   ![The Mesh page of a box that joined the office's edge gateway, with the button to leave it.](../img/mesh-manage.png)

4. Back on the edge's page, **Settings** holds the values for all boxes.
   **Boxes** shows how far each box is, and leads to the values and apps of one box alone.
5. Under **Administrators**, add each person who runs the gateway. They then
   sign in with their own name, password and authenticator app, and each box
   records who changed what.
6. Under **People**, add the people who use the boxes, or put an account that one
   box has on every box. Their name, password and access are then the same on all
   boxes, and so are the sign-in rules you set there.

![The settings an edge gateway keeps for its boxes, in groups named after the box's own pages.](../img/edge-manage-settings.png)

There is no switch that keeps a joined box out of this. A box that should not be
managed leaves the gateway on its Mesh page, and keeps the values it has.

The edge cannot open anyone's files, read a password, a second factor or a
recovery key, or erase a box. It keeps the hashes of the passwords of the people
you add there. The box checks each call on its own, so a changed
page on the edge cannot do more than this. Only an edge gateway on the box's own
network can manage it, and never an official LosOS edge.

[Edge web page](../in-depth/edge-web-ui.md) goes through the page in full.

## LosOS Desktop computers \{#losos-desktop-computers}

The company's people can log in to its LosOS Desktop computers with their
LosOS Login name and password. One box behind the company's edge gateway stores
the people's accounts, and an administrator of that box joins each computer to
it once, from the computer:

```sh
losos-login-bridge fingerprint <box>.local
losos-login-bridge join <box>.local <fingerprint> <your name>
```

Compare the fingerprint with the one the box shows in its setup pages before
you join. Joining asks for your LosOS Login password and only works for
someone in `losos-admins`. The box must also go through the company's edge
on its own network. A box that reaches the LosOS edge directly is refused.

Each person's first login on the computer makes their account there, with an
encrypted home. Later logins update their name, e-mail and administrator rights
to match the box, and a laptop away from the office logs in with the password
the box last accepted. The joined computer also reads the people list from the
box every few minutes, while it is on the office network, and locks the
accounts of people you remove or disable here. It reads names, e-mail
addresses, groups and who is disabled, never a password.

To take a computer out, remove it from the box with the mutation
`joinedComputerRemove(id: "…")` of [the box's API](../reference/api.md). The
query `joinedComputers` lists the computers with their ids. The accounts already
on the computer stay and keep logging in offline. [Company
accounts](https://losos-project.github.io/desktop/company) in the LosOS Desktop
documentation describes the computer's side.

## Who this is for

Small companies that want the "one box per team, one pool for all" setup with
no data leaving the company. They need someone who can run one NixOS server.
LosOS is meant to be sold in this form.
