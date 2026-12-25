# Shared storage demo

Three separate LosOS boxes join into one mesh, a laptop saves files through one
of them, and the box that serves the files loses power. The page in your
browser shows each step as it happens, with what the machines answered.

```console
nix run github:dasmatus/losos#losos-demo
```

The boxes are virtual machines, each with its own disk. It needs x86_64 Linux
with Nix, 9 GiB of free memory and, to be quick, a usable `/dev/kvm`.

## Before showing it to people

Do these while you still have a network:

```console
nix build github:dasmatus/losos#losos-demo -o losos-demo
./losos-demo/bin/losos-demo
```

The first command gets everything the demo runs and keeps it. The second one
runs the demo once, which also leaves a recording. From then on neither needs a
network.

On the day, start it early and let it wait for you:

```console
./losos-demo/bin/losos-demo --pause
```

The boxes start, and **Next step** on the page begins each step. After the last
step the boxes stay on, so you can open their pages, until you press the button
once more. The boxes wait for up to a day.

If something goes wrong, press Ctrl-C and start it again: every run boots fresh
boxes, so nothing is left over from the last one. If the machine cannot run it
at all, show the recording:

```console
./losos-demo/bin/losos-demo replay
```

A recording is one HTML file, `losos-demo.html` in the run's folder under
`~/.local/share/losos-demo`. It opens in any browser on any computer, and **Play
the run** goes through the steps again.

## What it shows

| Step | How you can tell |
| --- | --- |
| A box alone has only its own disk | It refuses a volume that asks for three copies. |
| The boxes pair and form one Swarm | Docker lists three nodes, all of them managers. |
| Three disks become one storage | Every box counts the same three disks, with about three times what alpha had alone. These are the figures of **Combined storage** on the Storage page. |
| One volume lies on all three disks | Every box has a copy. A volume with four copies is refused, since there are three boxes. |
| Files saved through one box are on every box | The laptop gets them back through each box's address with the same SHA-256, and each disk grew by their size. |
| The box that serves the files loses power | Another box takes over. Both boxes that are left return the files with the same SHA-256, and a new one can be saved. The storage says that a copy is missing. |
| The box comes back | Its copy gets the file saved while it was off. |

The strip in the middle is the laptop's own view. It asks every box for the
files once a second, and an answer that never came is red. After the power cut
the strip is red on every box until another box has taken over: the old box
could still be writing, so the new one waits until the old box has sent nothing
for 30 seconds.

## The boxes' own pages

While a run is going, each box on the page has a link, **Open its Storage
page**. It opens that box's real admin pages through a proxy on this computer
only (`127.0.0.1:4401` to `4403`), which sends the box its spare key for you. A
new key is made for every run and is deleted with the boxes.

## What is set up beforehand

The boxes run LosOS's own services, but they are not installed from the ISO,
and they start with the mesh and storage sharing already on. On an installed
box the owner turns those on in the settings, and sharing needs an edge gateway
in reach ([edge-lan](../edge-lan/README.md) shows that part). The boxes are
paired by the demo with the same codes an owner would type.

## Files

`demo.nix` has the machines, `alone.py` and `walk.py` the steps, `tell.py` and
`storage.py` what they tell the page, `files/` the
small file service, and `show/` the page. `nix build
.#checks.x86_64-linux.losos-shared-storage` is the same walk as a check.
