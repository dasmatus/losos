---
title: T3 Code
sidebar_position: 4.55
mdx:
  format: md
---

# T3 Code

[T3 Code](https://t3.codes) is an app for working with coding agents such as
Claude Code and Codex from a browser, a phone or a desktop. The agents run on
a computer that stays on, and your devices connect to it. Your box can be that
computer: it runs T3 Code in [virtual machines](virtual-machines.md) of its
own, and you use them from [app.t3.codes](https://app.t3.codes) or the T3 Code
apps.

These machines are yours. They are not on the market, and nobody pays for
them.

## What must be on first

T3 Code runs on the same parts as the box's other virtual machines, so four
things come first:

1. **An edge.** T3 Code works only through a LosOS [edge](mesh.md). While the
   box finds none, the switch stays grey and Apply refuses to turn T3 Code on.
2. **Sharing storage.** Turn it on in the **Market** pane
   (`losos.sharingMyStorage`).
3. **A mesh.** The box has to be in one. Join or start it in the **Mesh** pane
   (`losos.cluster.enable`).
4. **Hosting machines.** `losos.vms.host` is on unless you turned it off. You
   find it under **Settings** > **Advanced**.

If one of them is off, no machine runs, and the Machines page says what is
missing. The box also needs a processor with virtualisation (VT-x or AMD-V)
turned on in its firmware settings.

A box that reaches no edge for 10 minutes pauses its sharing by itself. The
machines are switched off for that time and start again with their disks once
sharing is back.

## Turning it on

Open **Settings** > **Features**, switch on **T3 Code** and apply the change.
Then open **Machines** (under **Mesh** in the sidebar). The **T3 Code** group
there lists each machine and what it is doing:

| State | What it means |
| --- | --- |
| Starting | The machine is being made or is booting. |
| Waiting for sign-in | A code is waiting for you. |
| Connected | The machine is signed in to T3 Connect. |
| Failed | The machine stopped. The page shows the last thing it said, and the box starts it again. |
| Unavailable | The mesh's Docker does not answer at the moment. |

The first start takes several minutes. The machine downloads Debian 13 from
`cloud.debian.org`, installs Node.js and Git from Debian, and downloads T3
Code from the npm registry. None of these come with LosOS, so the box needs a
working internet connection for this.

## Signing in

1. Wait until the machine shows a code, such as `BGBW-THGW`.
2. Choose **Open sign-in**. T3's own page opens in a new tab.
3. Sign in to your T3 account, check that the code matches and approve it.

A code is valid for 10 minutes. If you miss it, a new one appears by itself
shortly after.

**Every machine is signed in once, on its own.** It stays signed in when it
restarts. LosOS does not sign in for you: it only shows you the code, and it
never sees your T3 password or your account.

T3 Connect limits how many machines one account can link. According to
[T3's documentation](https://github.com/pingdotgg/t3code/blob/main/docs/user/remote-access.md),
a free account links up to 3, one with T3 Chat Pro up to 10 and one with T3
Chat Premier up to 100. Your other computers with T3 Connect count too; phones
and browsers do not.

## The agents

Three command line agents are ready in every machine:

| Agent | Where it comes from |
| --- | --- |
| Codex | LosOS brings it |
| OpenCode | LosOS brings it |
| Claude Code | the machine downloads it from the npm registry each time it starts, because its licence does not let LosOS pass it on |

Claude Code can show up a few minutes after the machine does, and each start
brings its newest version. Codex and OpenCode get newer with LosOS updates.
You can also install a version of your own as `coder`: `~/.local/bin` comes
first.

The agents have accounts of their own. Sign in to Claude Code, Codex or any
other one inside T3 Code, once on each machine, under **Settings** >
**Providers** there.

## How many, and how big

**Number of machines** in the T3 Code group sets how many run, from 1 to 16.
Each one is a separate computer with its own disk, its own sign-in and its own
projects. The other sizes are under **Settings** > **Advanced** and hold for
every machine:

| Option | Default | Range |
| --- | --- | --- |
| `losos.t3code.machines` | 1 | 1 to 16 |
| `losos.t3code.cpu` | 2 processors | 1 to 16 |
| `losos.t3code.memoryMiB` | 2048 MiB | 1024 to 65536 |
| `losos.t3code.diskGiB` | 20 GiB | 10 to 512 |

**A machine takes its whole disk from the box at its first start**, however
little is on it, so it cannot run out of room later. That first start needs
twice the disk size for a while, because the download lies beside the finished
disk, and 8 GiB of the box must stay free on top: 48 GiB in all for a disk of
20 GiB. With less, the machine does not start and tries again every few
seconds. A new disk size holds for new machines; one that has its disk keeps
the size it was made with.

Machines run around the clock, whatever compute window the box has. When the
box restarts, it switches them off properly and starts them again with it.

## What a machine can reach

A machine reaches the internet. It does not reach the box, your home network
or another machine, and nothing in your home network reaches it. T3 Connect
works because the machine opens the connection itself, so the box opens no
port for it.

This also means that an agent there cannot use LosOS Repos or LosOS Cloud on
the box. Use a Git host on the internet for the projects you work on.

The user in the machine is `coder`. It may use `sudo` without a password, so
an agent can install what it needs, inside its machine only.

## Fewer machines, and their disks

Lowering the number switches off the machines with the highest numbers.
Turning T3 Code off switches off all of them. Either way **the disks stay**,
with everything on them. Raise the number or turn T3 Code on again and each
machine comes back with its disk and its sign-in.

A disk that is no longer in use is listed in the **T3 Code** group on the
Machines page. **Delete** removes it after asking, and that cannot be undone.
Push your work first. The disk of a machine that is still set to run cannot be
deleted.

Your T3 account does not hear of a deleted disk. To free the machine's place
there, open the account menu in T3 Code, choose **T3 Connect** and then
**Deregister**.

## API

On the box, for administrators only:

| Route | Does |
| --- | --- |
| `GET /api/t3code` | Whether T3 Code is on, what blocks it (`sharing` or `mesh`), each machine with its state, code and sign-in address, and the numbers of the disks that are kept |
| `POST /api/t3code/remove` | `{number}`, deletes one kept disk; 409 if that machine is set to run, is still switching off, or has no disk |

AI tools connected to the box cannot call the first route, because its answer
holds the sign-in code. The code is not in the box's journal either.
