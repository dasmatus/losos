/* Made by scripts/graph.ts from backend/graphql/swarm.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { SwarmJoinInput, SwarmNetworks, SwarmStartInput, SwarmStatus } from "./swarm-types";

/** The box's Docker Swarm state, manager addresses, join tokens for admins and nodes. */
export function swarmStatus<T = SwarmStatus>(options: AskOptions = {}): Promise<T> {
  return box.ask("swarmStatus", "query swarmStatus { swarmStatus { available state cluster advertiseAddr managers workerToken managerToken nodes { id hostname role status availability addr } } }", {}, options);
}

/** The box's Swarm overlay networks: the tasks behind each service address, and the boxes the encrypted data path reaches. */
export function swarmNetworks<T = SwarmNetworks>(options: AskOptions = {}): Promise<T> {
  return box.ask("swarmNetworks", "query swarmNetworks { swarmNetworks { daemons { account networks { name ingress services { name address tasks } } address boxes { address at } waiting } } }", {}, options);
}

/** Start a Docker Swarm on this box as its first manager. */
export function swarmStart<T = SwarmStatus>(given: { input: SwarmStartInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("swarmStart", "mutation swarmStart($input: SwarmStartInput!) { swarmStart(input: $input) { available state cluster advertiseAddr managers workerToken managerToken nodes { id hostname role status availability addr } } }", given, options);
}

/** Join this box to another Docker Swarm with its manager address and token. */
export function swarmJoin<T = SwarmStatus>(given: { input: SwarmJoinInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("swarmJoin", "mutation swarmJoin($input: SwarmJoinInput!) { swarmJoin(input: $input) { available state cluster advertiseAddr managers workerToken managerToken nodes { id hostname role status availability addr } } }", given, options);
}

/** Take this box out of its Docker Swarm. */
export function swarmLeave<T = SwarmStatus>(options: AskOptions = {}): Promise<T> {
  return box.ask("swarmLeave", "mutation swarmLeave { swarmLeave { available state cluster advertiseAddr managers workerToken managerToken nodes { id hostname role status availability addr } } }", {}, options);
}
