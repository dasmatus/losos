---
title: Offline and installing the web app
sidebar_position: 1.6
slug: /manual/offline-and-installing
---

import Tabs from '@theme/Tabs';
import TabItem from '@theme/TabItem';
import {AppStores} from '@/components/get-app';

# Offline and installing the web app

The box's web app can be installed on your computer or phone like an app,
and it keeps its pages in the browser so they still open when the box
cannot be reached.

## Installing it

- **Chrome, Edge and other Chromium browsers.** When the browser can
  install the web app, a banner at the top of the page offers **Install
  LosOS**. Choose **Install**, or use the browser's own install button in
  the address bar.
- **Safari on iPhone and iPad.** Tap **Share**, then **Add to Home
  Screen**. The banner on the page says the same.
- **Firefox** does not install web apps on the desktop. The web app works
  in a tab as before.

That browser saves that you dismissed the banner.

## What works offline

The first time you open the web app while the box is reachable, the
browser saves the app's pages. After that, when the box cannot be reached,
the pages still open, and a banner at the top says **Offline**. The browser
checks whether it can reach the box again, and the banner goes by itself
once it can.

![The Overview page offline, with an Offline banner at the top saying the box cannot be reached and saved pages still open, a Try again button, and an Offline badge at the foot of the sidebar.](../img/offline-banner.png)

Offline, the web app opens for the person who was signed in on this box
last. It stores only who that was, never a password or a key, and deletes it
when they sign out. Someone who has not signed in on this
browser sees the sign-in page, which needs the box.

What the pages show offline is what the browser saved. Anything that asks
the box for new data waits until it is back.

## Offline documents

Documents you have opened are kept in this browser, separately for each box
and person. When the box cannot be reached, a saved copy opens.

Changes made while offline are held in an outbox and sent when the box
answers again. Browsers with Background Sync can send them in the
background; others send them when the connection returns. A small status
badge shows what is waiting, what is being sent, and conflicts.

If someone else changed a document while you were offline, the original is
not overwritten. Your offline version is saved beside it under a new name
like `name (offline copy from <date>).ext`. Nothing already on the box is
deleted.

When you sign out, saved documents and unsent changes are deleted from this
browser.

## The installed web app and the LosOS app

The installed web app and a browser tab are the same web app, with the same
offline pages. The LosOS app is for anyone who also wants sync while working:
it keeps files in sync with the box through `losos`.

## The LosOS app on a computer

On Linux the app is in the **LosOS Flatpak remote**: add the remote once and
the app installs and updates like any other Flatpak app. Each release also
carries the app for Linux, Windows and Mac under **Assets** on the release
page.

<Tabs groupId="computer">
<TabItem value="flatpak" label="Linux · Flatpak remote" default>

<AppStores device="linux" />

Add the remote and install the app:

```sh
flatpak remote-add --if-not-exists --user losos https://losos.dasmat.us/flatpak/losos.flatpakrepo
flatpak install --user losos us.dasmat.losos.companion
```

The remote carries the Freedesktop runtime the app needs, so the install
works without a Flathub remote, and `flatpak update` brings new versions.

As a Flatpak the app can write to your Downloads folder and to `LosOS boxes`
in your home folder, and to no other folder of yours. It keeps the files of
each box in a folder of its own in `LosOS boxes`, and syncs them while it is
open. It does not set up `losos` or your other programs; the AppImage does.

Or download `losos-app-linux-x86_64-<version>.AppImage`, make it executable
(`chmod +x`) and run it. Everything it needs is inside the file, so it starts
on any 64-bit Linux with glibc 2.35 or newer (Ubuntu 22.04, Debian 12 and
later) with nothing else installed. Where FUSE is missing, as in a container,
start it with `--appimage-extract-and-run`.

</TabItem>
<TabItem value="windows" label="Windows">

Download `losos-app-windows-x86_64-<version>.exe` and run it; there is
nothing to install. It is not code-signed yet: if SmartScreen stops it, choose
**More info**, then **Run anyway**.

</TabItem>
<TabItem value="mac" label="Mac">

Open `losos-app-macos-<version>.dmg` and drag LosOS to Applications. It is
not notarised yet: the first time, right-click it, choose **Open**, then
**Open** again.

</TabItem>
</Tabs>

### Set up the computer from the app \{#set-up-from-the-app}

On 64-bit x86 Linux the app, unless it is the Flatpak, also sets up `losos`,
[the terminal client](terminal), and uses it for you. Pick your box, compare
its certificate and sign in at LosOS Login once. The app then has:

1. downloaded `losos` from the latest release into `~/.local/bin`, checked
   against its published checksum, unless a `losos` that can do this is
   already on your `PATH`;
2. signed `losos` in, as `losos auth login` does, with the sign-in kept in
   the desktop's keychain;
3. signed its own window in with the same sign-in.

**Set up this computer** comes next, with a switch each for LosOS Repos,
LosOS Cloud and the AI tools it found. **Set up** runs `losos repos setup`,
`losos cloud setup` and `losos agents install` for the ones left on. They all
use the sign-in you approved, so LosOS Login does not ask again.

**Set up this computer** stays on the Overview in the app, next to **Use the
terminal client**, which opens `losos` in your terminal. In the app, **Your account**,
the devices page of LosOS Cloud and an empty repository in LosOS Repos link to
it too.

If `losos` cannot be downloaded or cannot reach the keychain, the app says
why. **Open without it** opens the box, and LosOS Login asks in the window.
On Windows and Mac the app always opens the box that way, since there is no
`losos` for them yet.

![Set up this computer in the LosOS app: LosOS Repos, LosOS Cloud and the AI tools, each with a switch.](../img/app-set-up.png)

### Keep your files on this device \{#sync-with-the-app}

**Sync files to this device**, at the foot of the sidebar in the app, keeps a
`LosOS` folder in your home folder the same as your files in LosOS Cloud, both
ways. It works on Linux, Windows and Mac, starts again when you sign in to the
computer, and goes on with the app closed. The Flatpak uses `LosOS boxes`
instead and syncs while it is open. The sidebar shows the sync status,
a click on that opens the folder, and **Stop syncing** ends it and leaves the
files where they are.

A file changed on both sides is kept twice: the box's under its own name,
yours under a name such as `notes (laptop 2026-12-22 16.30).md`. A file you
delete in the folder goes to the cloud's bin. If the whole folder is gone, as
with a drive that is not plugged in, syncing stops and deletes nothing.

Another account of the same box gets a folder of its own, such as
`LosOS (jana)`, so the files of one never go to the other.

On Windows the folder has its own **LosOS** entry in File Explorer, and every
file shows whether it is the same on the box. Right-click a file and choose
**Free up space** to keep it only on the box; opening it downloads it again.
**Stop syncing** downloads every such file first.

Each device has one entry under **Devices** in LosOS Cloud, and deleting it
there ends the syncing. [`losos sync`](terminal#keep-a-folder-in-sync) does the
same from a terminal.

![The LosOS app: the window's buttons in its top right corner, and the sync status at the foot of the sidebar.](../img/app-sync.png)

### The app's window \{#the-apps-window}

The app follows your computer's settings.

- **Mac.** The menu bar has the pages of the sidebar under **Go**, search
  under **Edit**, the sidebar and zoom under **View**, and the synced folder
  under **File**. An app such as LosOS Office gets a menu of its own while it
  is open. On macOS 26 or newer the sidebar is Liquid Glass and follows the
  slider in System Settings.
- **Windows and Linux.** The window's buttons are in the top right corner. On
  Linux they follow your desktop: its button layout, its icon theme, and none
  where the desktop draws its own.
- **Size.** The app follows the text size set in Windows, on the Linux desktop
  and on a phone. **Ctrl** with **+**, **-** and **0** (**Cmd** on a Mac) makes
  the page larger or smaller.

## The LosOS app on a phone

On Android the app is in the **LosOS F-Droid repository**, and on iPhone and
iPad in the **LosOS AltStore source**, so each store keeps it up to date.
Each release also carries the app for Android and for iPhone and iPad under
**Assets** on the release page.

<Tabs groupId="phone">
<TabItem value="fdroid" label="Android · F-Droid" default>

<AppStores device="android" />

1. If you do not have F-Droid yet, install it from
   [fdroid.org](https://f-droid.org).
2. On your phone, press **Add to F-Droid** above and confirm. Or in F-Droid,
   open **Settings**, then **Repositories**, then the **+**, and
   enter the address `https://losos.dasmat.us/fdroid/repo` with the
   fingerprint
   `C130ED3DB3560E2EEC370655C3C809B309337AD3AA0C656259556D3DE461D9C8`
   (published at
   [losos.dasmat.us/fdroid/repo/fingerprint.txt](https://losos.dasmat.us/fdroid/repo/fingerprint.txt)).
3. Search for **LosOS** and install it. F-Droid then offers its updates.

Or download `losos-android-<version>.apk` from a release and open it.
Android asks once to allow installs from your browser or file manager, and
updates then are manual.

</TabItem>
<TabItem value="altstore" label="iPhone and iPad · AltStore">

<AppStores device="apple" />

The app is not in the App Store. Install AltStore Classic 2.2 or newer, or
SideStore, then press its button above on your iPhone or iPad. Or add the
source `https://losos.dasmat.us/altstore.json` in the store yourself. Then
install **LosOS** from it. AltStore signs the app on your phone with your own
Apple ID, and keeps it up to date from the same source. With a free Apple ID,
AltStore has to refresh the app every seven days; it does that by itself
while your computer running AltServer is on the same network.

</TabItem>
</Tabs>

The first time the app connects to a box, it shows the fingerprint of the
box's certificate. Compare it with the one under **Access** in the box's web
UI before you choose **Yes, the same**.

**Sync files to this device** is in the sidebar on a phone too.

- **Android.** Your files also appear in the Files app and in every app's
  file picker, under **LosOS**, where they can be opened, changed, added and
  deleted. Android shows a notification while syncing runs.
- **iPhone and iPad.** Your files are in the Files app under **On My iPhone**,
  **LosOS**. With the app closed, iOS decides when it may sync.
