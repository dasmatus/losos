---
title: Disk growth
sidebar_position: 7
---

# Disk growth

The installer leaves 10 % of the disk unused on purpose. The box keeps its
own software on the same encrypted volume as your files, and that software
grows with every update. A volume that could never grow would one day fill
up, on a box where nobody can open a shell.

## Claiming the reserve

**Storage pane → Use the reserve.** A dialog says how much this adds. The
box grows the volume, the encryption layer and the filesystem, in that order.
Nothing stops and nothing is unmounted. The pane's capacity meter shows the
reserve as a hatched slice until you claim it.

![The Use the reserve dialog: how much room it adds, with Cancel first.](../img/storage-use-reserve.png)

![The three layers grown in order: the logical volume, then the encryption layer, then the filesystem.](../img/disk-growth.svg)

Once the reserve is used up, the button reads **Reserve in use** and stays
greyed, in every browser and after a reload, because the box itself
reports the reserve.

## Adding a disk

A box is one volume group across every fixed disk the installer found. To add
a disk later, connect it to the box and press **Add a disk…** on **Settings →
Storage**, in the web UI or in the `losos` terminal client. Only an
administrator can do it.

The box lists every disk it detects and offers only the blank ones: whole,
fixed disks of at least 1 GiB with no partitions, no filesystem and no other
signature, nothing mounted, on the same kind of connection as the disk the box
starts from. Any other disk is shown with the reason it is not offered. Type
the disk's name to confirm, and the box checks it again before it writes
anything. It then adds the disk to the volume group and enlarges the volume by
its space.

:::danger[The disk is erased, and the box needs it afterwards]
Everything on the chosen disk is lost. Once added, the disk is part of the
box's storage: do not unplug or remove it, because the box cannot open its
storage at start-up without it. Take a backup first.
:::

## Running out of room

The Overview shows **Almost full** and then **Out of room**. A full disk
stops LosOS Cloud from accepting uploads. Worse, it can stop the nightly
rebuild. [Out of room](../troubleshooting/out-of-room) has the steps.

![The Overview on a box that is almost full: the Files tile and the storage card warn.](../img/overview-almost-full.png)
