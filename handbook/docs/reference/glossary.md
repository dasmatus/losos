---
title: Glossary
sidebar_position: 5
---

# Glossary

![What the words name: boxes, the edge, the official LosOS edge, a company edge and the pool of the mesh.](../img/setup-types.svg)

**Admin pages.** The box's own web page at `/`, LAN-only, where you set up and
manage the box. It is a single-page app the box serves itself.

**Apply.** Pressing the button that turns edited settings into a rebuild of
the box.

**Board.** The grid of widgets on the Overview page, kept in your browser.

**Box.** A machine running LosOS. The admin pages say "this box".

**Edge.** A server on the internet, or on a company's network, that boxes
keep a tunnel open to. It gives them a public address, the mesh and the
market. The **LosOS edge** is the project's. A **company edge** is anyone
else's.

**Find my box.** The page on the LosOS edge that finds a box on your LAN
from a Chrome browser.

**Keyfile mode.** The disk unlock mode for machines without a TPM. The key is
stored on the boot partition.

**LosOS Cloud.** The box's own file service: files, photos, calendars,
contacts and boards, which the LosOS app syncs with.

**LosOS Repos.** The box's own Git server: repositories.

**Market.** Being paid for shared disk and CPU, and buying some, in USDC,
Bitcoin or Monero, or by card where the edge takes cards. It runs on the
LosOS edge only.

**Mesh.** The cluster of boxes connected to one edge. They pool spare disk,
which the mesh replicates, and spare CPU, which each box lends inside its
hours while it is idle.

**Overrides.** The one file holding the settings you chose,
`modules/overrides.nix`. The box is the LosOS source plus this file.

**Rebuild.** The box building a new version of its whole system from its
description and switching to it. Settings changes and the 03:00 update are
rebuilds.

**Reserve.** The 10 % of the disk the installer left unused. You can claim
it from the Storage pane.

**Spare admin key.** The 64-character key shown once in the wizard, for
unlocking the admin pages when LosOS Login cannot check the password.

**TPM.** The security chip in the machine's firmware that holds the disk key
in the default unlock mode.

**Veil.** The slider on the Look pane that lays the page colour over the
background picture.

**Widget.** A tile on the board. Built-in, built from readings, or written
by hand.

**Wizard.** The five steps the admin pages show on a new box: trust the
certificate, set the password, keep the spare key, add a passkey, sign in.

**Window.** The daily hours between which a box lends spare CPU.
