---
title: What LosOS is
sidebar_position: 1
---

# What LosOS is

LosOS turns a small computer, typically a repurposed mini-PC, into an
appliance. You plug it into your network and power, install it once from a
USB stick, and after that you only use it through a web browser.

## What runs on it

| What you see          | What it is                                                                                      |
| --------------------- | ----------------------------------------------------------------------------------------------- |
| **LosOS Cloud**       | Your files, photos, calendars, contacts and boards. The Nextcloud apps sync with it. At `/cloud/`. |
| **LosOS Repos**         | Your code repositories, on by default. The box's own Git server. At `/repos/`.                    |
| **The admin pages**   | Where you set up and look after the box. At `/`, reachable only from your local network.         |
| **The mesh**          | Optional. Spare disk and CPU lent to other LosOS boxes, and borrowed from them.                  |
| **Remote access**     | Optional. A public address for the box through an edge server, with no port opened at home.      |

## What makes it different from a NAS

![Inside a box: nginx is the one front door, routing to LosOS Cloud, LosOS Repos and the admin pages; behind it the control daemon with the two apps beside it, rootless Docker per account for apps installed as shared, and Docker Swarm's routing mesh and encrypted overlay with Hivemind pooled storage; under them a RAM system disk and one encrypted volume.](../img/box-architecture.svg)

- **It forgets everything it does not need.** The box rebuilds its system
  disk from scratch on every boot. Only your data, the settings you chose and
  a short list of system directories survive. They live on an encrypted
  volume. Anything an attacker, a bug or a mistake changed anywhere else is
  gone by the next morning.
- **It restarts itself every night** at 00:07 and updates itself at 03:00.
  That restart is how it repairs itself. That is also why it has no shell.
  Nothing on the box needs one.
- **It encrypts its disk and keeps the key in its own chip.** On a machine
  with a TPM, someone who pulls the disk out and plugs it into another
  computer cannot read it.
- **A sign-in of your own.** Each person signs in to the admin pages with
  their own name and password, and the owner's password also opens LosOS
  Cloud. A printed spare key lets you in on a day LosOS Login, the box's
  sign-in page, is not running.
- **It can lend what it is not using.** A box can share its spare disk and
  CPU with other boxes, only within hours you choose and only while it is
  idle. The [market](../types/official-edge#what-the-edge-does-for-a-box) that pays owners for
  this is built. It will open once the business behind it exists.

## What it is not

- Not a general-purpose server. Without a shell, nobody can configure the box
  into a state that nobody wrote down.
- Not a backup. The box is one copy. Keep another copy of anything you cannot
  lose. LosOS Cloud's desktop and phone clients are one way to keep it.
- Not finished. The market is built, the mesh's spare disk is one Hivemind
  storage pool across boxes over Docker Swarm's encrypted overlay network,
  and the installer ISO is signed. What is still coming is the business
  around them: the market stays off until an official edge exists to run it.
