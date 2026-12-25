/* Made by scripts/graph.ts from backend/graphql/t3code.graphql: change that. */

export interface T3Code {
  enabled: boolean;
  /** Why the machine does not run: `sharing` when the box runs no machines, `mesh` when it is not in the mesh. */
  blocked: string | null;
  /** Null while T3 Code is off or blocked. */
  machine: T3CodeMachine | null;
  /** T3 Code is off and its machine's disk is still here. */
  kept: boolean;
}

export interface T3CodeMachine {
  /** `starting`, `ready` once it takes agents, `failed` or `unavailable`. */
  state: string;
  /** The last thing a machine that failed said. */
  problem: string | null;
}

export interface T3CodeEdge {
  /** Whether `losos.t3code.enable` is on. Off, nothing else here says anything. */
  enabled: boolean;
  /** Whether the edge runs T3 Code for this box. */
  hosted: boolean;
  /** Why it is not hosted: `noEdge` in reach, `notHosted` by the edge for this box, or `noAnswer` from it. */
  reason: string | null;
  /** The T3 Code on the edge: `starting`, `waiting` for a person to sign it in, `ready` once it is, or `failed`. */
  state: string | null;
  /** The code to sign in with, while it waits. */
  code: string | null;
  /** Where the code goes, already filled in. */
  url: string | null;
  /** The agents that run on this box now. */
  sessions: number;
}

export interface T3CodeRemoved {
  removed: boolean;
}
