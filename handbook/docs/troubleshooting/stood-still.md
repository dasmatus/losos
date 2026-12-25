---
title: The box stood still
sidebar_position: 10.5
slug: /troubleshooting/stood-still
---

# The box stood still

<div className="losos-symptom">

**What you see:** Settings → Problems says **The box stood still for more
than a minute**.

</div>

For more than a minute, nothing on the box ran. Afterwards the box restarted
one or more of its services, because they had seemed to hang. Your files are
not affected, and the services are running again.

## Why it happens

The box is almost always a virtual machine when this happens:

- the computer it runs on **went to sleep** or its lid was closed;
- somebody **paused** the virtual machine, or a snapshot or a backup did;
- the computer's own **disk was full**: QEMU, which runs the virtual machine,
  pauses it when it cannot write any more;
- the computer ran out of **processor time or memory**, and the virtual machine
  got no processor time.

Services report to the system every minute and a half, and one that does not
report for three minutes is restarted. After a pause, the system can count the
missing minutes before the service has reported again.

## What to do

1. **Once, after a sleep or a pause you know about:** nothing. Choose
   **Dismiss**.
2. **Keep the computer from going to sleep.** Turn off automatic sleep on the
   computer the box runs on. While it sleeps, nobody can reach the box, and the
   nightly update and backup may not run.
3. **Free disk space on that computer**, not on the box. A virtual disk grows
   as the box fills it, so leave room for its full size.
4. **Leave the virtual machine enough processor time and memory.** Close what
   keeps the computer's processor or memory busy, or give the virtual machine
   less memory and fewer processors than the computer has.
5. **If the box is not a virtual machine**, and the entry comes back, its
   hardware may be failing, most often the disk. Make a
   [backup](../manual/backup-and-erase.md), then see
   [Getting help](./getting-help.md).
