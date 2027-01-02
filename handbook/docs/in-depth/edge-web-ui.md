---
title: Edge web page
sidebar_position: 6.5
mdx:
  format: md
---

# Edge web page

A local edge gateway has a web page at `/manage/` for the people who run it.
It holds one set of settings and one list of people for all boxes that joined the
gateway, shows how far each box is with them, and installs or removes apps on a box. The official
LosOS edges do not serve this page, and a box refuses to be managed by one.

A box joins when an administrator connects it to the gateway on the box's Mesh
page. From then on the gateway manages it. There is no separate switch for
this: a box that should not be managed leaves the gateway.

Joining needs no other switch either. The box opens a connection to the gateway,
and only the gateway's own calls come through it. **Reachable from outside your
home** is what publishes the box's names, and it stays as you set it. Until the
gateway has taken the box, the box keeps its own settings and its Mesh page says
what it waits for.

## Turning it on

Set `losos.edgeGateway.manage.enable` on the edge. It is on by itself on a
gateway that enrols the boxes of its own network
(`losos.edgeGateway.lan.openEnrolment`), an
[edge gateway machine](edge-federation.md) among them. A gateway that is an
official LosOS edge (`losos.edgeGateway.official.cluster`) cannot turn it on:
the configuration does not build.

The page answers at the edge's address on the local network, the one boxes
find it by, for example `http://<edge>.local:8443/manage/`.

## First-time setup

![The first step of the setup, which asks for the code on the gateway's screen.](../img/edge-setup.png)

A gateway with no administrator opens its setup instead of the sign-in form. It
has five steps:

1. **The code on the gateway's screen.** Eight characters, shown with the
   page's address. An edge without a screen keeps the code in
   `/var/lib/losos-registrar/setup-code`.
2. **The first administrator**, a name and a password.
3. **An authenticator app.** Scan the QR code and type the six digits. Every
   later sign-in asks for them too.
4. **The manage key.** The page hands it to the browser like a new password,
   so the browser or a password manager offers to save it, under the name
   `manage-key`. You can also copy or print it.
5. **Your boxes**, and how they connect.

Only someone who can read the gateway's screen can set it up. Being the first
on the network is not enough. The code stops working as soon as there is an
administrator, and after thirty wrong codes within two minutes the gateway takes
none for five minutes. From then on the screen says who set the gateway up and
when. If that was nobody you know, sign in with the manage key from the screen
and remove that administrator.

The page is plain `http`, so the code, the password and the key cross the local
network unencrypted. Set the gateway up on a network you trust.

If you close the page after step 2, sign in with the new name. The gateway shows
the QR code again until a code from the app has worked once.

### The manage key

The edge makes the manage key on its first start: 64 characters, `0` to `9` and
`a` to `f`, kept in `/var/lib/losos-registrar/manage-key`. Anyone with the key
can use the page, so keep it with your other admin passwords. An edge gateway
machine shows it on its screen once it is set up; the machine has no console
login. To change the key on a plain edge, delete the file and restart the
registrar. The edge makes a new one, and the old key stops working.

Scripts can do the same with GraphQL at `POST /manage/api/graphql`, with the
manage key or a session as a Bearer token: read the boxes, the statistics and the settings,
change the settings for all boxes (`fleetSet`) or for one (`fleetBoxSet`), read
and change the people and the sign-in rules (`people`, `personAdd`), set
the uplink and the cluster, and forget a box. Apps on a box and the signed
settings file go through the JSON routes that the page itself calls.

## Signing in

An administrator of the gateway signs in with a name, a password and the
six-digit code of an authenticator app. The first sign-in shows a QR code for
the app. A session ends after two hours without use, after twelve hours in any
case, when the gateway restarts, and with **Sign out** in the sidebar. The page
keeps the session in the browser tab only, so closing the tab signs out too.

After thirty wrong passwords or codes within two minutes, the gateway refuses
that name for five minutes.

**Use the manage key** opens the page without a name, for when nobody has the
password or the phone any more. If the last administrator is removed, the page
opens the first-time setup again, with a new code.

If the edge says it does not know the key, the key was mistyped or changed.
If it says the edge does not manage boxes, `losos.edgeGateway.manage.enable` is off.

## Administrators

**Administrators** lists who may sign in by name.

- **Add administrator** takes a name and a password. Give both to the person;
  they set up the app themselves at the first sign-in.
- **New password** also signs the person out. Tick **Set up the authenticator
  app again** when they lost the phone with the app.
- **Remove** signs the person out and takes their name off the list.

There is one kind of administrator. Each of them can change every setting and
every other administrator. The list is in `/var/lib/losos-registrar/admins.json`
on the gateway, with the passwords as argon2id hashes. It belongs to this
gateway alone: the [people of the boxes](#people) are a separate list.

### Sign in with the passkey you have on a box \{#passkey}

The gateway's page is plain http on your network, and browsers offer passkeys on
https only. A box has https and may have your passkey already, so the gateway lets
the box say who you are.

1. Sign in to the gateway with your name, password and code.
2. Under **Administrators**, press **Use** with the name of a box you have an
   account on. Your account there needs a passkey or an authenticator app.
3. The box's own sign-in opens. Use your passkey, then press **Continue**.

After that the sign-in form has the button **Use your passkey on** with the name
of that box. Your password and code keep working too, for when the box is
switched off. **Stop using it** ends the link, and so does a new password with
**Set up the authenticator app again**.

The gateway learns your account's name on the box and nothing else. The box
answers only the gateway it joined, and each answer works once, within ten
minutes. It signs the answer with the secret it enrolled with, so a box that is
enrolled again has to be linked again. An administrator of a box can sign in
there as anyone on it, so link only a box whose administrators may also run the
gateway.

Your browser must be on the same network as the box, which it opens by its
`.local` name.

## Settings for all boxes

![The settings an edge gateway keeps for its boxes, in groups named after the box's own pages.](../img/edge-manage-settings.png)

**Settings** holds one value of each option for every box. The options are in
groups named after the pages that show them on a box: Network, Security, Mesh,
Market, Store, AI, Features, Hardware, History and Advanced.

- **Not set here** means the gateway does not decide the option. Each box keeps
  the value it has, and the row shows it.
- **Differs between boxes** means the same, and the boxes have different values.
- Once you change an option and press **Apply**, the gateway decides it. Every
  box takes the value, also one that is off now or joins later.
- **Stop setting** gives an option back. Each box keeps the value it has.
- **Set per box** marks an option that has to be different on each box, such as
  its name or how much of its disk it uses. The button leads to the boxes.

An option marked **Careful** can make a box unreachable, so **Apply** asks once
more. The gateway checks each value before it saves it, and the box checks it
again.

The gateway sends a box only the options whose values are different there. The
box saves them in its configuration history and rebuilds, as after a change on
the box itself.

Some options stay with the box, and the page does not show them: where updates
come from, encryption and the files of its keys, its sign-in service, its own
connection to the gateway, addresses of outside services, and folders on its
disk.

While the boxes are not in a mesh, **Boxes** and **Settings** offer to join it
with all of them at once. **Not now** hides the offer until another box connects.
A box that still has the name all boxes start with gets its own name first.

## People

**People** holds the people who may sign in to the boxes, and the rules for
signing in. Each change goes to every box at once, also to one that is off now
or joins later.

- **Add a person** takes a name, a password and a role, as on a box.
- **Access**, **New password** and **Remove** work as on a box, on all boxes.
- **Suspend** stops a person from signing in anywhere until you end it.
- **Reset two-factor** makes a person set up their authenticator app and
  passkeys again on every box.
- Custom roles, the two-factor rule, how long a password lasts and the rules for
  new passwords are the same on every box. Until you save them here, each box
  keeps its own.

A box that joins keeps the accounts it has. They are listed under **On one box
only**. **Put on every box** makes such an account one of the gateway's: the
person signs in everywhere with the password they have now. If another box has an
account with the same name, it becomes the same account and takes the same
password, so check first that both belong to the same person. To remove an account
that one box has, put it on every box and then remove it.

Four things stay with each box:

- The person who claimed a box keeps their account there, whatever changes at the
  gateway.
- A person's name, picture and profile page are set on each box.
- Authenticator apps and passkeys are set up on each box.
- A moderator of a box can still mute or suspend someone on that box.

A person can change their password on any box. The box gives the gateway the
argon2id hash of the new password, and the gateway sends it to the other boxes.
So the boxes of one gateway trust each other with sign-in: an administrator who
controls one box can set a password that works on all of them. Join only boxes of
one household or one company to a gateway.

The list is in `/var/lib/losos-registrar/people.json` on the gateway, readable by
the registrar only. The gateway's administrators are a separate list and cannot
sign in to a box with that account.

## The list of boxes

![The gateway's list of boxes: one up to date, one that is offline and one that has not joined.](../img/edge-manage-boxes.png)

**Boxes** lists every box the edge routes and every box it keeps settings for.
The list refreshes every 10 seconds.

- **Up to date**: the box has the gateway's settings.
- **Taking the settings**: the box is rebuilding, or the gateway has not
  reached it yet.
- **Could not take the settings**: the box refused a value or its rebuild
  failed. Its message is in the row. The gateway tries again later.
- **Offline, takes the settings when it is back**: the box does not answer.
- **Not joined**: the edge routes the box, but no administrator connected it to
  this gateway. The gateway cannot change it.

**This box only** opens the box.

## Edge settings

On an [edge gateway](edge-federation.md), **Edge settings** holds the settings
of the edge itself. Until the gateway is claimed, claim it with an
owner-signed settings file first.

Every field may be left empty; an empty field keeps the published image's
value. Fields already set in the current owner-signed settings are filled
in, and each field shows the image's default.

- **Drop a silent box after (seconds)** is how long a box may send no
  heartbeat before its routes are removed.
- **Re-check routes every (seconds)** is how often the edge re-checks its
  routes.
- **Market** applies where the published image runs the market: market fee
  in basis points, coin fee limit, refund an offline buyer after, currency,
  return address after checkout, and pay sellers directly. Pay sellers
  directly can keep the image default, or be switched on or off.

**Draft the settings** returns a complete `settings.json`. The passport and
fees are unchanged; only the edge settings are replaced. Save it, sign it on
your own computer with your current owner OpenPGP key as a detached signature
(for example `gpg --detach-sign --armor settings.json`, producing
`settings.json.asc`), then choose **Change the settings** above, provide
`settings.json` and `settings.json.asc`, and save. Signing settings for an
unclaimed gateway makes the signer its owner; afterwards, changes need a
signature from the same owner.

Nothing changes on the running edge. A change is a new owner-signed settings
file and a restart, not an in-place edit: the edge writes the file, reboots,
and measures it into PCR 15. The published image itself stays unchanged;
fields left unset keep the image's values. The Nix image values, such as
`losos.edgeGateway.heartbeatTtl`, `losos.edgeGateway.reconcileInterval` and
`losos.edgeGateway.market.feeBps`, are the defaults this page can override.

## Statistics

The **Statistics** card above the list counts the requests the edge's
Traefik answered in the last hour, the share that were server errors and
what was sent, with a bar per minute. **Open** goes to the Statistics page,
`/manage/statistics`: the same hour in more detail, the answers by class
(2xx, 3xx, 4xx, 5xx), and one row per box and name the edge routes, with
its requests, errors, bytes sent and the 95th percentile answer time.

The registrar reads Traefik's Prometheus counters every 15 seconds on a
loopback port (`losos.edgeGateway.traefikMetricsPort`, 8091), which nothing off the
machine can reach, and keeps the last 60 minutes in memory. A restart of
the registrar starts the hour again; the route rows count since Traefik
started, as the page says under them, and take their answer time from the
last hour.

## A box's page

![A box's page: its installed apps, and the values set for this box alone.](../img/edge-manage-box.png)

A box's page starts with the apps on the box, with a button to remove each, and
the app search, with an install button per result.

Below them are the same options as **Settings**, with the values this box
has. A change here holds for this box only, in place of the value for all
boxes. **Use the shared value** takes it back.

## On a box that joined

An administrator of the box finds the pages whose options the gateway sets under
**Managed by the edge** in the sidebar, Users among them. They show the current values and cannot
change them. A line above each names the gateway and leads to its page. Every locked
option says that it is set on the gateway, and that line is a link to the same
option there, already open and marked. A change sent past the page is refused
with status 409.

Joining does not depend on the gateway being in reach. While it is off, the box
keeps its values and they stay locked.

To leave, open Settings, then Mesh, and press **Leave** beside the gateway's
name. The box keeps the values it has, and its administrators can change them
again. It does not join another gateway of the same cluster by itself.

## What the edge cannot do

Each call from the page goes through the box's own tunnel to the box, and the
box decides. It answers only when the call contains the box's tunnel token and
comes from the gateway the box joined.

A gateway manages a box only if all of this is true, and the box checks it:

- an administrator of the box connected it to the gateway;
- the gateway is on the box's own network;
- the gateway is not an official LosOS edge.

The gateway cannot:

- open anyone's files, in LosOS Cloud, LosOS Repos or anywhere else;
- read a second factor or the recovery key, or a password: it gets the argon2id
  hash of the passwords of the people it keeps, never the password;
- change or remove the account of the person who claimed the box;
- erase the box, or change its backups;
- keep a box that leaves.

A changed page on the edge gets no more access, because the box checks every
call itself. The box writes each change the gateway makes into its audit log.

## Who changed what

The Mesh page of a box lists the last 500 changes from its gateway under
**Changed by the edge gateway**: each option with its new value, each call that
installs or removes an app, the time, and the name of the gateway's administrator
who did it. A change made with the manage key says so. The list stays after the
box leaves the gateway.

The box keeps the list itself, in `/var/lib/losos/gateway-log.json`, and gives
the gateway no way to read or edit it. The name in an entry is the one the
gateway sent, so the list is as reliable as the gateway is.
