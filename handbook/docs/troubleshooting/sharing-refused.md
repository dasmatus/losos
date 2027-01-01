---
title: Sharing is refused
sidebar_position: 12
slug: /troubleshooting/sharing-refused
---

# Sharing is refused

<div className="losos-symptom">

**What you see:** the switch for sharing your disk, joining the mesh or
lending spare time cannot be turned on, is greyed out, or Apply refuses the
change with a reason.

</div>

## The reasons, and which one you have

![The Mesh pane with no edge in reach: the sharing switches are greyed with Needs an edge gateway in reach.](../img/mesh-none.png)

| What you see                                           | Reason                                                                                      | What to do                                                                 |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------- |
| Switch greyed, "Needs an edge gateway in reach."; the Mesh pane says **Searching for edge gateways…** | The box found no edge. Storage and compute sharing need somewhere to share *to*. | [No edge found](edge-not-found).                                            |
| Apply refused: "no edge gateway is reachable from this box, so `losos.sharingMyStorage` cannot be turned on …" | The edge answered when you turned the switch on and no longer answered when you applied. The box does not share room with a pool it cannot reach. | Wait for the Mesh pane to show the edge again, which it rechecks every 20 seconds, and apply again. Nothing changed. |
| **T3 Code** under **Features** greyed, "Needs an edge gateway in reach." | [T3 Code](../in-depth/t3-code) works only through an edge, and the box found none. | [No edge found](edge-not-found). |
| "Share with this network's edge gateways" greyed, "Give this box a name of its own in Network first." | The boxes of a network tell each other apart by name, and this one still has the name every box starts with. The switch needs no edge gateway. | Rename the box in **Network**, then turn the switch on; one apply makes both changes. |
| The edge's row shows a warning sign; Market says "The edge gateway this box found did not pass the edge gateway checks" | The edge shows no edge gateway passport (a company's own edge, usually), or its checks failed, or the gateway image and LosOS's payout addresses are not published yet. Sharing through it works. The box refuses trading through it by design. | Use a checked edge gateway for trading; the edge's tooltip says which check failed. See [official or not](../types/official-edge#official-or-not). |
| "Join the mesh first."                                 | Lending spare time needs the box in the edge's mesh.                                         | Turn **Join the mesh** on, then set the hours; one apply makes both changes.     |
| Hours set, nothing is ever lent                        | The window starts and ends at the same minute, or the box is never idle inside it.           | Set a real window. The caption under the hours says how long it is.          |
| Apply fails on a mesh change                           | The rebuild itself failed, after the box accepted the change.                                 | [Apply fails](apply-fails), then try again with the edge up.                 |

:::note[Only turning on is refused]
The box only ever refuses *turning on*. A box whose edge no longer answers
keeps the sharing it already had, can still change every other setting, and
can turn sharing off at any time. The one exception is
[apps whose files are on other boxes](../in-depth/docker-volumes.md#apps): the
box copies the files back first and refuses to turn sharing off while it cannot.
:::

## What sharing never does

It never shares your own files. Shared room belongs to a separate account on
the box with its own encrypted directory. Your files and the mesh's copies
cannot read each other. Turning sharing off makes that directory unreadable again,
even to the box.
