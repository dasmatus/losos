/* Made by scripts/graph.ts from backend/graphql/t3code.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { T3Code, T3CodeEdge, T3CodeRemoved } from "./t3code-types";

/** The T3 Code machine of this box: where it stands, and whether it left a disk. */
export function t3code<T = T3Code>(options: AskOptions = {}): Promise<T> {
  return box.ask("t3code", "query t3code { t3code { enabled blocked machine { state problem } kept } }", {}, options);
}

/** The T3 Code on the box's edge: whether it is hosted there, the code that signs it in, and the agents it runs here. */
export function t3codeEdge<T = T3CodeEdge>(options: AskOptions = {}): Promise<T> {
  return box.ask("t3codeEdge", "query t3codeEdge { t3codeEdge { enabled hosted reason state code url sessions } }", {}, options);
}

/** Delete the disk the T3 Code machine left, once T3 Code is off. */
export function t3codeRemove<T = T3CodeRemoved>(options: AskOptions = {}): Promise<T> {
  return box.ask("t3codeRemove", "mutation t3codeRemove { t3codeRemove { removed } }", {}, options);
}
