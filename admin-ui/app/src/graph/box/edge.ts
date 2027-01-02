/* Made by scripts/graph.ts from backend/graphql/edge.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Edge, EdgeChanges, EdgeClusterInput, EdgeClustered, EdgePathChosen, EdgePathInput } from "./edge-types";

/** The edges in reach, the one in use and whether sharing is paused. */
export function edgeStatus<T = Edge>(options: AskOptions = {}): Promise<T> {
  return box.ask("edgeStatus", "query edgeStatus { edgeStatus { reachable localGateway official edges { name official gateway { state owner fingerprint image tls_key code reason since } url source onNetwork tier cluster member officialCluster latencyMs tunnel version } lanSearched configuredUrl checkedAt discovery { state lastLookedAt } preferredUrl path { name url source tunnel tier cluster member officialCluster } clusters { name gateways } cluster held leftBanned manage { candidate { name url } refused managedBy active joining { url state } } sharingPausedAt publicTls { own checkedAt seen } edgeless } }", {}, options);
}

/** What the local edge gateway changed on this box, newest first. */
export function edgeChanges<T = EdgeChanges>(options: AskOptions = {}): Promise<T> {
  return box.ask("edgeChanges", "query edgeChanges { edgeChanges { changes { at gateway by kind name value route outcome } } }", {}, options);
}

/** Move the box to another cluster in reach, or let it settle anew. */
export function edgeCluster<T = EdgeClustered>(given: { input: EdgeClusterInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("edgeCluster", "mutation edgeCluster($input: EdgeClusterInput!) { edgeCluster(input: $input) { cluster path { name url source tunnel tier cluster member officialCluster } } }", given, options);
}

/** Connect the box to an edge by its registrar URL, or leave the one in use. A local edge gateway manages the boxes connected to it. */
export function edgePath<T = EdgePathChosen>(given: { input: EdgePathInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("edgePath", "mutation edgePath($input: EdgePathInput!) { edgePath(input: $input) { cluster path { name url source tunnel tier cluster member officialCluster } preferredUrl } }", given, options);
}
