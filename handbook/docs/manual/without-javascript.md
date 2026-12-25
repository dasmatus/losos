---
title: Without JavaScript
sidebar_position: 1.5
slug: /manual/without-javascript
---

# Without JavaScript

The admin pages work in a browser with JavaScript turned off. Open the box at
its usual address and the box sends the browser to the same page under
`/basic/`: `https://<address>/settings/network` becomes
`https://<address>/basic/settings/network`. The box renders these pages itself
and sends them as finished HTML, with the same sidebar, top bar, colours and
fonts as the usual pages.

This helps when a browser blocks scripts, for example with NoScript or a
company policy, or when the usual pages will not load.

![The overview with JavaScript off: the sidebar, the box's name and the tiles, as the usual page shows them.](../img/without-javascript.png)

## Setting up a new box

The [first run](../start/first-run) works without JavaScript too, with the
same five steps, words and look. Until the box has an owner, every address
leads there. Each step's button opens the next step. A few things differ:

- **The password rules** tick together, once the password meets all four of
  them, not one by one.
- **The spare key** is selected with a click. Copy it with Ctrl+C or print
  the page with Ctrl+P, which prints the key alone.
- **A passkey** needs JavaScript. Add one later in Settings.

Open the box over `https://` if you can: the last step then signs you in. If
you stay on `http://`, the browser goes on with the spare key and deletes it
when you close the browser.

## Signing in

Sign in with your name and password, as on LosOS Login. If your account asks
for a code from an authenticator app, the next page asks for it. A passkey
needs JavaScript, so an account that signs in with one cannot sign in here.
Use the spare admin key instead. The browser keeps that key until you close
it.

Signing in is https only, like LosOS Login, so the box sends an `http://`
address on to `https://`. Only the first run, and a browser that still holds
the spare key from it, work over `http://`.

## What works

- **Overview.** The greeting, whether the box is answering, links to your
  recent files, repositories and issues, and the quick message, which opens
  LosOS Chat.
- **Storage.** How much room is used and left, and using the reserve, which
  asks first.
- **Network.** The box's name, being reachable from outside your home, and
  your own domains: add one, see its two records and remove it.
- **Hardware** and **Security.** Every switch on those panes.
- **Search.** Finds a page of the box by its name.
- **Look.** Your own background, plain or a picture the box ships, and the
  veil over it. A picture of your own is uploaded with JavaScript on.
- **Theme, language and the sidebar.** Light, dark or the browser's choice
  and the language, in your menu at the top right, and the sidebar folded
  to icons. The browser keeps these.

A change you make shows in the Apply bar at the bottom of the pane, which
counts the changes. **Apply** rebuilds the box as it does on the usual pages,
and the page reloads itself every few seconds until the rebuild is done, then
says whether it worked. **Discard** undoes the changes in the pane.

Pages not here yet, such as Store, Mesh or LosOS Cloud, say they need
JavaScript and change nothing.

## What does not work

- The widget board on the overview. Its widgets run in the browser and need a
  script.
- Anything that updates while the page is open, other than the rebuild. Reload
  the page to see what changed.

## Why the page looks the same

The pages without JavaScript use the stylesheet and the words of the usual
pages. Menus, folding the sidebar and the dialog that asks before using the
reserve open and close in CSS alone. Notices slide in and disappear by
themselves, also in CSS, and stay on the page if your system is set to reduce
motion.

## This handbook

The handbook reads without JavaScript too, on the box and on the web. On a
phone **More** in the bar at the bottom opens the chapters as a sheet. A
chapter in the sidebar folds open in place, and **On this page**, the
language menu and Light, Dark or the browser's choice all work. So does the
button that folds the sidebar away. A theme or a folded sidebar holds only
for the page you picked it on. Search needs JavaScript, so the search button
opens a list of every page instead, and your browser's Find searches it.
