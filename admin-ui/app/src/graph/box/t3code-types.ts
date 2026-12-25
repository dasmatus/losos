/* Made by scripts/graph.ts from backend/graphql/t3code.graphql: change that. */

export interface T3Code {
  enabled: boolean;
  /** Why no copy runs: `sharing` when the box runs no machines, `mesh` when it is not in the mesh. */
  blocked: string | null;
  /** Empty while the runner is off or blocked. */
  machines: T3CodeMachine[];
  /** The numbers of copies that left a disk here and are not set to run. */
  kept: number[];
}

export interface T3CodeMachine {
  number: number;
  /** `starting`, `waiting` for a person to sign it in, `ready`, `failed` or `unavailable`. */
  state: string;
  /** The code to sign in with, while it waits. */
  code: string | null;
  /** Where the code goes, already filled in. */
  url: string | null;
  /** The last thing a copy that failed said. */
  problem: string | null;
}

export interface T3CodeRemoved {
  /** The copy whose disk is gone. */
  removed: number;
}

export interface T3CodeRemoveInput {
  number: number;
}
