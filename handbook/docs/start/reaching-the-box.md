---
title: Reaching the box
sidebar_position: 4
---

# Reaching the box

Everything on a LosOS box is a web page on one address. There are two ways to
write that address, and they are not equally reliable.

## By IP address (always works)

The banner on the box's screen shows `http://192.168.x.y`, the address your
router gave the box. Every page answers on it: the admin pages at `/`, LosOS
Cloud at `/cloud/`, LosOS Repos at `/repos/`, this handbook at
`/handbook/`. The box redraws the banner when the address changes.

![The banner under the salmon on the box's screen, with the address to type into a browser and the box's .local name.](../img/tty1-banner.png)

A television's own browser opens the [TV view](../manual/television) at
this same address: the whole screen, for a remote. The banner on the
box itself does not change.

:::tip[A box without a screen]
If the box has no screen attached, your router's device list shows the box
under the name you gave it, or as `losos` before setup.
:::

## By name (works on most computers)

The box announces `<name>.local` over mDNS. Windows, macOS, iPhones, Android
phones and most Linux desktops resolve it, so `http://<name>.local` opens the
same pages. Two kinds of computer do not:

- The host of a virtual machine on a NAT network, such as libvirt or
  VirtualBox. The host never receives the guest's announcements.
- A computer on a different network, or behind a router that filters
  multicast.

The admin pages' **About** pane shows the address your browser is using right
now, and the `.local` name on its own row, so you can see which one you have.
Links the apps create, such as share links and clone URLs, use the name. The
name stays the same when the router assigns a new address.

![The About pane: the address this browser used, the .local name, storage mode, mesh state and the link to this handbook.](../img/settings-about.png)

## Over HTTPS

The box serves `https://` on port 443 with its own certificate for
`<name>.local`, valid for two years. After you install that certificate, as
in [first run, step 1](first-run#step-1-trust-this-box), `https://<name>.local`
shows no warning. The certificate does not contain the IP address, so
`https://<address>` always warns. Use plain `http://<address>` or the name
instead.

## In the LosOS app

The LosOS app does not need the certificate installed. The first time you
open a box, it shows the certificate's fingerprint for you to compare with
the one under Access in the box's web pages, then keeps it. After that, every
connection the app's window makes to the box goes through a small proxy
inside the app, which lets it through only if the box shows that same
certificate. Another certificate is refused, even one your computer would
trust, such as one from a company's inspecting proxy. On macOS (version 14
or newer) the app asks for your password once per box, to let the keychain
trust the app's own certificate for that box. The phone apps cannot route
their window through such a proxy yet, so they open only boxes whose
certificate a public authority signed. Use the browser on a phone otherwise.

The app also runs inside Telegram, which needs the certificate installed; see
[LosOS in Telegram](../manual/telegram).

## "Find my box"

If you would rather not read a screen and type an address, open
[losos-edge.dasmat.us/find](https://losos-edge.dasmat.us/find) in Chrome 142
or newer and press **Find my box**. Chrome asks once whether the page may look
for devices on your local network. Allow it, and the page finds the box by its
name and links you to it. The lookup runs inside your browser, and nothing
about your network leaves your computer. Firefox and Safari have no such
permission, so there the page shows how to type the address instead.

<img src={require("../img/find-my-box.png").default} alt="The Find my box page after Chrome was allowed to look on the local network: the box found by its name, with a link to open it." width="440" />

## From outside your network

By default, nowhere. A box is reachable from the local network only. The
[official edge](../types/official-edge) setup gives it a public address
through a tunnel. Even then the admin pages stay LAN-only, and only LosOS
Cloud and LosOS Repos go out through the tunnel.

![Settings, Network: the name, Reachable from outside your home, Show under Network on computers nearby, and Tor and I2P.](../img/settings-network.png)
