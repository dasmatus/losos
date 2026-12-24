# Verification checklist: the mesh, with and without the edge gateway

This is the verification checklist: what to do, what to look at, and what has to be
there, for two LosOS boxes on one network, first with **no edge gateway**
(scenario A) and then **with one** (scenario B). The same list is what
`nix/demo/edge-lan/run.ts walk` performs over the API and what
`nix/demo/edge-lan/two-boxes.nix` asserts as a check and photographs as a
recording (`record-driver.ts`, `compose.ts`).

Setup for both scenarios: two boxes installed from the stock installer ISO,
claimed in the first-run wizard, on one switch with no internet; one more
machine that can run the edge module (`nixosModules.edge` with
`losos.edgeGateway.lan.advertise = true`, or the edge gateway image), switched off
until B1. The Mesh pane is `http://<box>.local/mesh` (or the box's IP) after
signing in; the API lines use the box's admin key as a Bearer token.

## Scenario A: no edge gateway

| # | Do | Look at | Expected |
| --- | --- | --- | --- |
| A1 | Boot both boxes; open each one's admin UI and Mesh pane. | Mesh pane, "Edge gateway" group. `GET /api/edge`. | Each box says **Searching for edge gateways…** / "This box searched its network and asked `<configured URL>`; nothing answered." The API answers `reachable: false`, `edges: []`, `lanSearched: true`, `discovery.state: none`. Both admin UIs load; LosOS Cloud answers on each box. |
| A2 | On each box try to turn **Join the mesh** or disk sharing on. Then `POST /api/change {"mode":"mesh"}`. | The two switches; the API status and body. | The switches are greyed with **Needs an edge gateway in reach.** The API answers **409** with `edgeRequired: true` and the sentence "no edge gateway is reachable from this box … Local use keeps working." `losos-ctl change --mode mesh` prints the same sentence and exits non-zero. `/var/lib/losos/state.json` is byte for byte what it was. |
| A3 | Wait two scan periods (about a minute) and read the pane again. Change something unrelated (`GET /api/settings`, or rename the box). | Mesh pane; `GET /api/settings`. | Nothing changed: still **Searching for edge gateways…**; settings read back; a hostname-only apply is accepted (the gate is about sharing, nothing else). |
| A4 | Reboot one box. | Its Mesh pane and `/api/edge` after the restart. | The same state as before the reboot: local services up, no edge, sharing still refused with the same 409. Nothing tried to join anything. |

Result of A: a box with no edge is a complete local appliance and **never
starts sharing its disk into a network that has no trusted edge in it**.

## Scenario B: with the edge gateway

| # | Do | Look at | Expected |
| --- | --- | --- | --- |
| B1 | Switch the edge on (the same LAN, `lan.advertise` on). | Both Mesh panes; `GET /api/edge` on both. | Within one scan (20 s; the pane refreshes every 10 s) both boxes show **Edge gateway found: losos edge on edge** with **On this network**, a check sign for an official edge or a warning sign for any other. The API lists it with `source: "lan"` and the advertised URL. |
| B2 | On both boxes turn **Join the mesh** on and Apply (or `POST /api/change {"mode":"mesh"}`). | The API status; the box's status line; on the edge `docker node ls` against the mesh's Docker. | **200**; the box rebuilds into mesh mode; afterwards `docker node ls` on the edge lists both boxes (their appliance ids) as Ready. |
| B3 | On both boxes turn disk sharing on, and pair them. | On the edge the node labels (`docker node inspect <node>`); on a box the Storage pane. | Each box says how much it lends; `/home/shared` on each box is unlocked (fscrypt) while sharing is on. |
| B4 | On one box create a volume with two copies (`docker volume create -d losos -o size=1G -o copies=2`) and write data into it. | `docker volume inspect` on both boxes. | The volume lists both boxes and is `ready`. |
| B5 | Switch the edge off. | Both Mesh panes; `POST /api/change {"mode":"mesh"}`; each box's own apps. | Within two scans both boxes say **Searching for edge gateways…** again, sharing is refused with the same 409, and each box's own files and apps keep working (back to scenario A). |
| B6 | Switch the edge back on. | Both Mesh panes; `docker node ls` on the edge. | Found again on both without any hand on the boxes; the gate reopens; already-joined nodes return to Ready without re-adding themselves (`/var` is persisted, so Docker keeps its place in the Swarm). |
| B7 | Set the compute window to 23:00–07:00 on a box and look at its node on the edge outside the window. | `docker node inspect <node>` on the edge. | The node's label `losos.window` is `closed` outside the window; inside it, while the box is idle, it is `open`. The edge evaluates the window in the box's time zone. |
| B8 | Point the boxes at an edge they cannot check (a company's own edge, or the demo edge with no passport). | The warning sign and its tooltip on the Mesh pane; `GET /api/market`; `POST /api/market/orders`. | Sharing is allowed through it; the tooltip lists what is missing ("buying storage or compute on the market", "selling this box's spare storage and compute"); the market answers `{available: false, reason: "noOfficialEdge"}` and an order is **409** `officialEdgeRequired`. |

Result of B: **one volume is kept on both boxes and seen from both sides**;
membership survives the edge going away and a reboot; trading is allowed
only through an official edge.

## What covers each step today

| Steps | Covered by |
| --- | --- |
| A1–A4, B1, B2 (acceptance), B5, B6, B8 | `checks.losos-edge-lan-two-boxes` (`nix/demo/edge-lan/two-boxes.nix`: two boxes with the real admin UI, one edge, the exact order above; the recording made by `record-driver.ts` is the same run photographed) and `checks.losos-edge-lan` (`nix/tests/edge-lan.nix`, one box). |
| B2 (the rebuild and the node registering), B6 (the node's return) | `checks.losos-edge-swarm-join` (`nix/tests/edge-swarm-join.nix`) for a box joining the edge's Swarm and joining again after a wipe; the join route in `edge/registrar/tests/cluster_join.rs`. |
| B3, B4 | `checks.losos-swarm-volumes` (`nix/tests/swarm-volumes.nix`): three boxes, a volume with three copies, and two power cuts. |
| B7 | Manual on a real site. |
