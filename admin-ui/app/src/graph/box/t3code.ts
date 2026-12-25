/* Made by scripts/graph.ts from backend/graphql/t3code.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { T3Code, T3CodeRemoveInput, T3CodeRemoved } from "./t3code-types";

/** The T3 Code runner: where each copy stands, the code that signs it in, and the disks it left. */
export function t3code<T = T3Code>(options: AskOptions = {}): Promise<T> {
  return box.ask("t3code", "query t3code { t3code { enabled blocked machines { number state code url problem } kept } }", {}, options);
}

/** Delete the disk of a T3 Code copy the box no longer runs. */
export function t3codeRemove<T = T3CodeRemoved>(given: { input: T3CodeRemoveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("t3codeRemove", "mutation t3codeRemove($input: T3CodeRemoveInput!) { t3codeRemove(input: $input) { removed } }", given, options);
}
