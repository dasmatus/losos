---
title: When something goes wrong
sidebar_position: 0
sidebar_label: Start here
slug: /troubleshooting
---

# When something goes wrong

This chapter assumes the worst case you can still work with. **You are on
the same local network as the box, and that is all you have.** No internet,
no edge, no shell. Each page is organised by what you see, and each starts
with the steps that work from the LAN alone.

:::note[When only the outside connection is missing]
If the box's own pages open and only the outside connection is missing, the
fault is not in the box. [Only the local network
works](./only-the-lan-works.md) lists the causes, such as the provider's line,
the router's uplink or the edge. It also says what still works, what waits, and
why you have nothing to reconfigure afterwards.
:::

## The first five minutes

Do these in order. One of them solves most problems.

1. **Look at the box's screen.** A banner with `LosOS <version> is ready` and an
   `http://` address means the box has booted and has a network. Under the
   address it lists the parts of LosOS it runs, with a tick for each one that
   is running. A part that is not running is marked with a cross, and the
   headline turns into a warning. `LosOS <version> cannot start its admin pages` means
   the address opens a page that cannot load until they start. No banner,
   a text login prompt or a passphrase prompt means a different problem.
   See [Stuck at a passphrase prompt](./stuck-at-passphrase.md), or
   [Cannot reach the box](./cannot-reach-the-box.md) for a black screen.
2. **Use the IP address, not the name.** Type the `http://192.168.…` from
   the banner into a browser on the same network. Half of all "the box is
   down" reports come from a computer that does not resolve `.local`. See
   [The name does not resolve](./name-does-not-resolve.md).
3. **Try plain `http://`.** An `https://` address with a certificate
   warning is not an outage. See [Certificate warning](./certificate-warning.md).
4. **Check whether the box answers.** Open `http://<address>/api/health`.
   The answer `{"ok":true}` means the control daemon is up. Open
   `http://<address>/setup/state.json` for the name and address the box
   reports.
5. **Wait for the next restart, or cause one.** The box restarts itself at
   00:07 and builds its whole system disk again when it does. Pulling the
   power and plugging it back in does the same thing now. A restart does not
   change your files, which are on the encrypted volume.

## What the box can tell you from the LAN

![The Overview when the box does not answer its health check: the status under the name turns from Answering to not answering.](../img/overview-not-answering.png)

| Where                                   | What                                                                                         |
| --------------------------------------- | -------------------------------------------------------------------------------------------- |
| The screen (tty1)                       | The IP address, the `.local` name and which parts of LosOS are running. Redraws when they change. |
| `http://<address>/api/health`           | Whether the control daemon answers.                                                           |
| `http://<address>/setup/state.json`     | Name, address, whether HTTPS is on, the certificate's fingerprint.                            |
| Overview page                           | Answering or not, uptime, apps up or down, the **Changes** widget with every rebuild's outcome. |
| About pane                              | Name, address, storage mode, mesh state, the two timers.                                      |
| Storage pane                            | How full the disk is.                                                                         |
| Mesh pane                               | Whether an edge was found, and which kind.                                                    |

## What it cannot tell you

There is no log viewer and no terminal, because there is no shell. If none
of these explain a problem, one of two things is true. Either the nightly
restart repairs it on its own, or it needs a reinstall.
[Getting help](./getting-help.md) says what to collect before asking.

## The pages

- [Only the local network works](./only-the-lan-works.md)
- [Cannot reach the box](./cannot-reach-the-box.md)
- [The name does not resolve](./name-does-not-resolve.md)
- [Certificate warning](./certificate-warning.md)
- [Forgot the password](./forgot-password.md)
- [Stuck at a passphrase prompt](./stuck-at-passphrase.md)
- [The wizard keeps waiting](./wizard-waits.md)
- [An app tile gives 404](./app-tile-404.md)
- [Apply fails](./apply-fails.md)
- [Out of room](./out-of-room.md)
- [The box stood still](./stood-still.md)
- [No edge found](./edge-not-found.md)
- [Sharing is refused](./sharing-refused.md)
- [Getting help](./getting-help.md)
