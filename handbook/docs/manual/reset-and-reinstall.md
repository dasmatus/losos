---
title: Reset and reinstall
sidebar_position: 9
---

# Reset and reinstall

Reset and reinstall are different things, done from different places.

## Reset: put every setting back

**Settings → Reset → Reset…** puts every setting back to what it was after the
install: the name, the network, the mesh, the apps. It does not change your
files, photos or repositories. The box rebuilds itself and has its original
name again, so the name you reach it by changes back too. The IP address stays
the same. The dialog lists what goes and what stays, and you have to press a
second time.

![The reset dialog spelling out what is reset and what is kept, with Keep my settings first.](../img/settings-reset-dialog.png)

![Settings, Reset: Put every setting back, with what goes and what stays.](../img/settings-reset.png)

:::note[What a reset keeps]
A reset does not change the owner's password or the spare key, and does not
re-open the claim window.
:::

To delete the data as well, use **Erase…** below it on the same screen. [Backup
and erase](./backup-and-erase) explains it, and how a backup restores
everything afterwards.

## Reinstall: wipe and start over

:::danger[A reinstall wipes every disk]
Booting the installer stick again repeats the whole install. It **wipes every
disk**, including your files, the password, the spare key, the box's identity
in the mesh and its keys. There is no "keep my data" option, by design. The box
is one copy, and your other copy is where your data is safe.
:::

After a reinstall the box is a new box. Run the wizard again, print a new
spare key and trust the new certificate. With an edge, have the box enrolled
again under its new identity.

## What a reinstall does not need

A machine that boots the installer stick. That is all. The only thing to keep
is the box's firmware settings: Secure Boot off for the installed box, or the
LosOS certificate enrolled for the stick. [Secure Boot](../start/secure-boot)
explains both.
