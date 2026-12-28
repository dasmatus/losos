---
title: The television
sidebar_position: 1.2
slug: /manual/television
---

# The television

Open the box's address in a television's own browser and the page is the
TV view: the whole screen, large type, and a ring around whatever the
remote is on. A computer still gets the desk, the admin pages with the
sidebar. The box's own screen, when it has one, keeps the address banner
on tty1. The television shows the box's web page in a browser, not that banner.

![The TV view on a 1080p set: the box's name, the time, whether it is answering, how full the disk is, and the apps, with the focus ring on the first tile.](../img/tv/tv-home.png)

## What you see

The home screen names the box and shows the time. Two tiles are under that.
**The box** says whether it is answering. **Disk** says how full
it is, once you are signed in. Under those are the apps that are
actually there: Files, Photos, Code, Issues and Settings. Each tile opens
a screen inside the TV view, not a separate page. Files lists a folder,
Photos shows pictures by month, Code lists repositories, Issues shows a
Jira-style board of workflow-state columns, and Settings is a short
summary of the host, sharing and hardening. All five are read only: a
remote cannot change anything on them, and the list says how much it is
showing so nothing is hidden off the bottom of the screen.

The disk, the desk, and the five app screens need a sign-in. Files,
Photos, Code and Issues also read through a login session, so a visitor
who has only a spare key sees a sign-in panel on those screens. The TV view
stays open: there is no second sign-in form and no jump to
another page. Sign in on a computer, then come back.

**Back** (the set's Back control or Escape) returns from an app to the
screen before it, and **Home** returns to the home screen straight away.
Neither leaves the TV view. **Desk** is the one control that does: it
opens the admin forms for a computer up close.

The margins stay inside the strip a television may crop, at 1080p and
at 4K. The type grows with the screen, so a 4K set is readable from the
sofa as well.

## The remote

You do not need a mouse.

- **Arrows** move the ring to the next tile. It does not wrap around
  the edge of the screen.
- **OK** or Enter opens whatever the ring is on.
- **Back** (Escape on a keyboard) returns to the previous screen. On
  the home screen it stays there. While you are typing, Backspace
  deletes a character first.
- **Home** returns to the home screen from anywhere in the TV view.
- **Desk** leaves the TV view and opens the admin pages as on a
  computer.

The ring is drawn whenever something is focused, including from a
remote that never moves a pointer.

## When it opens

It opens by itself when the browser identifies itself as a television's: Android
TV, Apple TV, Fire TV, Chromecast, webOS, Tizen, and the other sets the
box recognises. On a computer, open the person menu, then **TV layout**,
then **On**, and you get the same view. **Auto** is the usual choice: a
television gets the view, a computer does not. **Off** keeps the desk
even on a television. The choice is remembered in that browser.

A box that has never been set up still shows the first-run wizard. The
TV view starts once that wizard is finished.

The home screen works before anyone signs in. The disk reading, and the
desk, need a sign-in. **Sign in** is a large form on the same screen.
Back leaves it.
