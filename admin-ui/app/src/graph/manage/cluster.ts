/* Made by scripts/graph.ts from edge/graph/graphql-manage/cluster.graphql: change that. */

import { manage, type AskOptions } from "../manage";
import type { ClusterInput, GatewayClusterLink, GatewayClusterMade } from "./cluster-types";

/** Start a secondary cluster with a name alone, or join one with its secret and the address of a gateway in it. */
export function clusterSet<T = GatewayClusterMade>(given: { input: ClusterInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("clusterSet", "mutation clusterSet($input: ClusterInput!) { clusterSet(input: $input) { name member secret url } }", given, options);
}

/** Stand alone again. */
export function clusterLeave<T = GatewayClusterLink>(options: AskOptions = {}): Promise<T> {
  return manage.ask("clusterLeave", "mutation clusterLeave { clusterLeave { joined { name member secret url gateways { member url } } } }", {}, options);
}
