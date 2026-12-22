---
title: Where the apps run
sidebar_position: 5
---

# Where the apps run

LosOS Cloud and LosOS Repos are services of the box itself, like the admin
pages. Each runs as its own system service with its own data directory, and
neither needs Docker Swarm or the mesh. You see them at the same addresses on
every box.

Apps you install from the Store pane run in one of two places, picked by who
they run as:

| Runs as         | Where it runs                                                                                    |
| --------------- | ------------------------------------------------------------------------------------------------ |
| **notshared**   | Rootless Docker as the `notshared` account (add-ons on Podman), as you. No mesh is needed.       |
| **shared**      | Rootless Docker as the `shared` account, which runs only while the box shares its disk with a mesh. |

## Local apps, separate from the mesh

The box's own shared apps live on its own `shared` rootless Docker daemon.
The [mesh](../in-depth/mesh.md) is Docker Swarm, run on the LAN or behind an
edge, and it is a separate layer. LosOS never places the box's own apps in
the Swarm mesh. Your own apps must start without the mesh, and the box
restarts every night at 00:07, so a mesh outage over midnight must never take
them offline.

![Inside a box: rootless Docker per account runs the apps installed as shared, while Docker Swarm is the mesh with its routing mesh, encrypted losos-mesh overlay and Hivemind pooled storage.](../img/box-architecture.svg)

## Where the apps are

![The Store: your apps, the apps on the box, and the pages under Store in the sidebar.](../img/apps.png)

| App          | Address             | Note                                                                                      |
| ------------ | ------------------- | ----------------------------------------------------------------------------------------- |
| LosOS Cloud  | `/cloud/`           | The desktop and phone apps take the box's address without a path.                         |
| LosOS Repos    | `/repos/`             | Turn it off in the Store pane if you do not want it.                                       |
| Admin pages  | `/`                 | LAN only.                                                                                 |
| Handbook     | `/handbook/`        | LAN only.                                                                                 |
