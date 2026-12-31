/* Made by scripts/graph.ts from backend/graphql/repairs.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { RepairInput, Repairs } from "./repairs-types";

/** The repairs with OpenCode: the attempts, the limits and when they end. */
export function repairsStatus<T = Repairs>(options: AskOptions = {}): Promise<T> {
  return box.ask("repairsStatus", "query repairsStatus { repairsStatus { enabled automatic asksLeft paused { code until } models { id until } running { kind id } attempts { kind id name at byHand state code image model cause changes { service set name removed } sources } } }", {}, options);
}

/** Repair one app or store service that does not start. */
export function repairStart<T = Repairs>(given: { input: RepairInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("repairStart", "mutation repairStart($input: RepairInput!) { repairStart(input: $input) { enabled automatic asksLeft paused { code until } models { id until } running { kind id } attempts { kind id name at byHand state code image model cause changes { service set name removed } sources } } }", given, options);
}
