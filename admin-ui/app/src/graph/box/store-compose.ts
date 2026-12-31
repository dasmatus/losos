/* Made by scripts/graph.ts from backend/graphql/store-compose.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { ComposeVerdict } from "./apps-types";
import type { ServiceCompose, ServiceComposeInput, ServiceComposeReset } from "./store-compose-types";

/** The Compose file a store service runs from and the files beside it, which may hold secrets. */
export function storeServiceCompose<T = ServiceCompose>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("storeServiceCompose", "query storeServiceCompose($id: String!) { storeServiceCompose(id: $id) { id name own compose files revision worked { compose files } } }", given, options);
}

/** Check a Compose file the way storeServiceComposeSave would, and save nothing. */
export function storeServiceComposeCheck<T = ComposeVerdict>(given: { id: string; input: ServiceComposeInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("storeServiceComposeCheck", "mutation storeServiceComposeCheck($id: String!, $input: ServiceComposeInput!) { storeServiceComposeCheck(id: $id, input: $input) { problem port } }", given, options);
}

/** Run a store service from this Compose file instead of the Store's. */
export function storeServiceComposeSave<T = ServiceCompose>(given: { id: string; input: ServiceComposeInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("storeServiceComposeSave", "mutation storeServiceComposeSave($id: String!, $input: ServiceComposeInput!) { storeServiceComposeSave(id: $id, input: $input) { id name own compose files revision worked { compose files } } }", given, options);
}

/** Run a store service as the Store has it again. The Compose file written for it goes. */
export function storeServiceComposeReset<T = ServiceComposeReset>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("storeServiceComposeReset", "mutation storeServiceComposeReset($id: String!) { storeServiceComposeReset(id: $id) { id own } }", given, options);
}
