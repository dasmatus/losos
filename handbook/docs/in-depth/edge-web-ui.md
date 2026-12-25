---
title: Edge web page
sidebar_position: 6.5
mdx:
  format: md
---

# Edge web page

A company edge has a web page at `/manage/` for the people who run it. It
lists the boxes the edge routes, and for each box whose owner allows it, it
changes the box's LosOS Cloud and LosOS Repos settings and its AI switches, and
installs or removes apps. The official LosOS edges do not serve this page, and a box refuses to
be managed by one.

The page is the company's tool, not the owner's. An owner still has the box's
own admin pages for everything else, and decides on the box whether the edge
may manage it at all.

## Turning it on

Set `losos.edgeGateway.manage.enable` on the edge. An
[edge gateway machine](edge-federation.md) has it on already.

On its first start the edge makes a manage key: 64 characters, `0` to `9`
and `a` to `f`, kept in `/var/lib/losos-registrar/manage-key`. Anyone with the
key can use the page, so keep it with the company's other admin passwords. An
edge gateway machine shows the key and the page's address on its screen; it
has no console login. To change the key on a plain edge, delete the file and
restart the registrar; the edge makes a new one, and the old key stops
working.

The page answers at the edge's address on the local network, the one boxes
find it by, for example `http://<edge>.local:8443/manage/`.

Scripts can read the list of boxes, the statistics and the edge's own settings
with GraphQL at `POST /manage/api/graphql`, with the manage key as a Bearer
token. They can also set the uplink and the cluster, forget a box and draft the
settings there. Changes inside a box and the signed settings file still go
through the JSON routes that the page itself calls.

## Signing in

The page asks for the manage key and checks it with the edge before it goes
on. It keeps the key in the browser tab only, so closing the tab signs out.
**Sign out** in the sidebar does the same at once.

If the edge says it does not know the key, the key was mistyped or changed.
If it says the edge does not manage boxes, `losos.edgeGateway.manage.enable` is off.

## The list of boxes

![The edge's list of boxes: two managed here, one whose owner has not switched it on.](../img/edge-manage-boxes.png)

**Boxes** lists every box the edge routes, by its name, with the time of its
last heartbeat. The list refreshes every 10 seconds.

- **Managed here** means the box's owner turned on **Let the company edge
  manage this box** on the box's Mesh page. **Manage** opens the box.
- **Not switched on** means the owner has not. The edge can route the box but
  not change it. Ask the owner if the company needs to.

A box says on each heartbeat whether its owner allows it, so a change on the
box shows here within one heartbeat. A box that stops sending heartbeats is
removed from the list.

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

![A box's page: LosOS Cloud and LosOS Repos settings, the installed apps and the app search.](../img/edge-manage-box.png)

A box's page has four parts, the same as on the box's own Store and AI panes:

- **LosOS Cloud and LosOS Repos settings.** Default language, phone region, how
  long deleted files and old versions are kept, the default quota, public
  links and their password and expiry, and LosOS Repos's sign-in, privacy
  and push settings. LosOS Cloud's federation with other boxes is here too.
  A setting the box fixed in its own configuration does not show.
- **AI.** The switches of the box's [AI pane](/manual/ai.md): the one that
  turns all AI off, and one for each feature. Which model the box runs is not
  among them.
- **Installed apps.** What runs on the box, with a button to remove each.
- **App search.** The app store search, with an install button per result.

Changed settings collect in a bar at the bottom. **Apply** sends them to the
box, which checks them, saves them in its configuration history and rebuilds,
exactly as when the owner applies a change on the box. The bar shows the
rebuild until it finishes.

## What the edge cannot do

Each call from the page goes through the box's own tunnel to the box, and
the box decides. It answers only when the call contains the box's tunnel token
and the owner's switch names this edge. Then it lets the edge reach the apps
settings and the AI switches, and read what any signed-in page reads, nothing
else.

So the edge cannot:

- open anyone's files, in LosOS Cloud, LosOS Repos or anywhere else;
- add, change or remove people, or reset passwords;
- change storage, backups, the network, sharing or updates;
- lend the box's memory to AI models, or choose the model the box runs;
- turn the switch on, or keep it on after the owner turns it off.

A changed page on the edge gets no more access, because the box checks every
call itself. The switch belongs to the edge the box used when the owner turned
it on. If the box later moves to another edge, the switch does not apply to
that edge. When the owner turns the switch off, the edge's next call is
refused, and the box shows as **Not switched on** after its next heartbeat. A
box's page that is open at that moment says the box refused the edge.
