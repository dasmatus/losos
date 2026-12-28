---
title: T3 Code
sidebar_position: 4.55
mdx:
  format: md
---

# T3 Code

[T3 Code](https://t3.codes) is an app for working with coding agents such as
Claude Code and Codex from a browser, a phone or a desktop. With LosOS it runs
on your boxes' [edge](mesh.md), where you sign in once. The agents run on the
boxes, in a [virtual machine](virtual-machines.md) on each, and every new agent
starts on the least busy one. You use it from
[app.t3.codes](https://app.t3.codes) or the T3 Code apps.

The machine is yours. It is not on the market, and nobody pays for it.

## What must be on first

The agents run on the same parts as the box's other virtual machines, so four
things come first on each box:

1. **An edge.** T3 Code works only through a LosOS [edge](mesh.md). While the
   box finds none, the switch stays grey and Apply refuses to turn T3 Code on.
2. **Sharing storage.** Turn it on in the **Market** pane
   (`losos.sharingMyStorage`).
3. **A mesh.** The box has to be in one. Join or start it in the **Mesh** pane
   (`losos.cluster.enable`).
4. **Hosting machines.** `losos.vms.host` is on unless you turned it off. You
   find it under **Settings** > **Advanced**.

If one of them is off, the machine does not run, and the Machines page says what is
missing. The box also needs a processor with virtualisation (VT-x or AMD-V)
turned on in its firmware settings.

A box that reaches no edge for 10 minutes pauses its sharing by itself. The
machine is switched off for that time and starts again with its disk once
sharing is back.

## Turning it on

1. Whoever runs the edge switches it on there and names the boxes by their ids
   in `losos.edgeGateway.tenants`:

   ```nix
   losos.edgeGateway.t3code = {
     enable = true;
     boxes = [ "den" "attic" ];
   };
   ```

2. On each of those boxes, open **Settings** > **Features**, switch on
   **T3 Code** and apply the change.
3. Open **Machines** (under **Mesh** in the sidebar). The **T3 Code** group
   there has one row for the T3 Code on the edge and one for the machine on
   this box.

Until the edge has the box on its list, the page says that the edge does not
host T3 Code for this box yet.

| State | What it means |
| --- | --- |
| Starting | It is being made or is booting. |
| Waiting for sign-in | The T3 Code on the edge has a code waiting for you. |
| Connected | The T3 Code on the edge is signed in to T3 Connect. |
| Ready | The machine takes agents. Once the edge is signed in, the row also says how many run here. |
| Failed | It stopped and is started again. The machine's row shows the last thing it said. |
| Unavailable | The mesh's Docker does not answer at the moment. |

The machine's first start takes 10 to 30 minutes, because it sets up
[t3os](#what-is-on-the-machine) and restarts once. The row says **Starting**
until then. The machine downloads Ubuntu 26.04 from `cloud-images.ubuntu.com`
and its tools from their makers, and the edge downloads T3 Code from its makers'
releases on GitHub. None of these come with LosOS, so both need a working
internet connection for this.

## Signing in

1. Wait until **T3 Code on the edge** shows a code, such as `BGBW-THGW`. Every
   listed box shows the same one.
2. Choose **Open sign-in**. T3's own page opens in a new tab.
3. Sign in to your T3 account, check that the code matches and approve it.

A code is valid for 10 minutes. If you miss it, a new one appears by itself
shortly after.

**You sign in once, on any of the boxes, and all of them are signed in.** It
stays that way when a box or the edge restarts. LosOS does not sign in for you:
it only shows you the code, and it never sees your T3 password.

T3 Connect limits how many computers one account can link. According to
[T3's documentation](https://github.com/pingdotgg/t3code/blob/main/docs/user/remote-access.md),
a free account links up to 3. The edge counts as one, however many boxes work
for it.

## What is on the machine

Each machine runs [t3os](https://github.com/pingdotgg/t3os), T3's setup of
Ubuntu for coding agents. LosOS brings t3os 0.0.4, and the machine sets it up at
its first start. An agent finds there:

- **Developer tools:** Git, the GitHub CLI, Python, Go, Rust, C and C++ compilers,
  Node.js, pnpm, Bun, ffmpeg, Playwright and more.
- **`sudo` without a password.** An agent can install what is missing.
- **A screen of its own.** Claude Code and Codex can open Google Chrome or another
  app, take a screenshot and use the mouse and the keyboard. The screen is gone
  when the session ends. You cannot open it yourself, so ask the agent for a
  screenshot.
- **Notes about the machine** that Claude Code and Codex read at the start of every
  session.

LosOS leaves out what a PC needs and this machine does not: t3os's own T3 Code
server, because yours runs on the edge, and Tailscale, SSH, Wi-Fi and t3os's newer
Linux kernel. The message that t3os sends its makers after an install is off.

t3os asks GitHub once a day whether there is a newer t3os. An agent then tells you
and updates the machine only if you agree.

A machine made by LosOS 0.9.0 keeps the Debian it has. To get t3os, turn T3
Code off, [delete the disk](#turning-it-off-and-the-disk) and turn it on again.

## The agents

Three command line agents are ready on every box:

| Agent | Where it comes from |
| --- | --- |
| Codex | LosOS brings it |
| OpenCode | LosOS brings it |
| Claude Code | the machine downloads it from the npm registry each time it starts, because its licence does not let LosOS pass it on |

Claude Code can show up a few minutes after the machine does, and each start
brings its newest version. Codex and OpenCode get newer with LosOS updates.
A version of your own that an agent installs in `~/.local/bin` comes first.

The agents have accounts of their own. Sign in to Claude Code, Codex or any
other one once, in T3 Code under **Settings** > **Providers**. The edge keeps
the sign-in, so it holds for every box. An agent's own sign-in screen in a
terminal does not work.

## Where an agent runs

Each new agent starts on the least busy box: the one with the lowest load for
its processors, where every agent already running there counts too. A box that
does not answer within 5 seconds is passed over. **A running agent stays on the
box it started on**, and as long as it runs, a new session of the same agent in
the same project goes to that box as well. OpenCode's sessions stay on the box
they began on.

A restart of the edge ends the agents that are running. Files that had reached
the edge are kept.

## What is kept where

The edge keeps the T3 Code sign-in, your projects and the folders of the
agents, with their sign-ins and their history. That copy is the one that
counts. The machine on the box has a working copy. While an agent runs, changes
go both ways, and T3 Code sees a changed file before it sees what the agent
says next.

These are not carried over, and each side makes its own: `node_modules`,
`target`, `.venv`, `__pycache__`, `.cache` and any folder with a `CACHEDIR.TAG`
file. The first build on another box therefore starts without them.

## How big the machine is

Each box runs one machine. Its sizes are under **Settings** > **Advanced**:

| Option | Default | Range |
| --- | --- | --- |
| `losos.t3code.cpu` | 2 processors | 1 to 16 |
| `losos.t3code.memoryMiB` | 2048 MiB | 1024 to 65536 |
| `losos.t3code.diskGiB` | 20 GiB | 10 to 512 |

**The machine takes its whole disk from the box at its first start**, however
little is on it, so it cannot run out of room later. That first start needs
twice the disk size for a while, because the download lies beside the finished
disk, and 8 GiB of the box must stay free on top: 48 GiB in all for a disk of
20 GiB. With less, the machine does not start and tries again every few
seconds. Once made, the disk keeps its size.

The machine runs around the clock, whatever compute window the box has. When
the box restarts, it switches the machine off properly and starts it again.

## What a machine can reach

A machine reaches the internet. It does not reach the box, your home network
or another machine, and nothing in your home network reaches it. The edge gets
in through the box's own tunnel, and the machine starts an agent only for an
edge that has proved itself.

This also means that an agent there cannot use LosOS Repos or LosOS Cloud on
the box. Use a Git host on the internet for the projects you work on.

The agents run as the user `coder`, who can become root with `sudo`. So an agent
can read and change everything on the machine, the files and sign-ins of the other
agents there included. The machine is what holds them in: root in it reaches no
more than the list above.

## What to know first

- **All listed boxes must belong to one person.** Whoever is signed in can run
  programs in the T3 Code machine of every listed box, and an administrator of
  any of those boxes sees the sign-in code.
- Whoever runs the edge can read the projects and the agents' sign-ins kept
  there, and can start programs in those machines. The machines still reach
  neither your boxes nor your home network.
- A listed box has to be connected to this edge itself, not through another
  one.

## Turning it off, and the disk

Turning T3 Code off switches the machine off. **Its disk stays**: turn T3 Code
on again and the machine uses it again. Your projects are on the edge, not only
on this disk.

While T3 Code is off, the **T3 Code** group on the Machines page shows the disk.
**Delete** removes it after asking, and that cannot be undone.

## API

On the box, for administrators only:

| Route | Does |
| --- | --- |
| `GET /api/t3code` | Whether T3 Code is on, what blocks it (`sharing` or `mesh`), the machine's state, and whether a disk is kept |
| `GET /api/t3code/edge` | How the T3 Code on the edge stands: whether the edge hosts it for this box and if not why (`noEdge`, `notHosted` or `noAnswer`), its state, code and sign-in address, and the number of agents on this box |
| `POST /api/t3code/remove` | Deletes the kept disk; 409 if T3 Code is on, the machine is still switching off, or there is no disk |

AI tools connected to the box cannot call `GET /api/t3code/edge`, because its
answer holds the sign-in code.

Any signed-in member with relevant access can also use the T3 Code virtual
environment the edge hosts:

| Route | Does | Companion tool | Kind |
| --- | --- | --- | --- |
| `POST /api/t3code/exec` | Runs a command in the environment | `t3code_exec` | write |
| `POST /api/t3code/file/read` | Reads part of a file in it | `t3code_file_read` | read |
| `POST /api/t3code/file/write` | Writes a file in it | `t3code_file_write` | write |
| `POST /api/t3code/files` | Lists a directory in it | `t3code_files` | read |

Load is autobalanced across the edge's listed boxes: each call goes to the
least busy box unless you pass a box name or a sticky key. The route
`GET /api/t3code/edge` stays admin-only and is never offered to AI tools.
