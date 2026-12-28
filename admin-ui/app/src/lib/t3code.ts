import { t3code, t3codeEdge, t3codeRemove } from "@/graph/box/t3code";
import type { RequestOptions } from "@/lib/api";

/* The T3 Code machine of this box and the T3 Code on its edge
 * (GET /api/t3code and /api/t3code/edge, administrators only). Both pass on
 * what others say, so each answer is read field by field before it is drawn. */

export enum T3CodeState {
  Starting = "starting",
  Waiting = "waiting",
  Ready = "ready",
  Failed = "failed",
  Unavailable = "unavailable",
}

export enum T3CodeBlock {
  Sharing = "sharing",
  Mesh = "mesh",
}

/** Where the machine or the T3 Code on the edge stands. */
export interface T3CodeStanding {
  state: T3CodeState;
  code: string | null;
  /** Where the code is entered; null unless it is T3's own sign-in page. */
  url: string | null;
}

export interface T3CodeMachine {
  state: T3CodeState;
  problem: string | null;
}

export interface T3Code {
  enabled: boolean;
  blocked: T3CodeBlock | null;
  /** Null while T3 Code is off or blocked. */
  machine: T3CodeMachine | null;
  /** T3 Code is off and its machine's disk is still on the box. */
  kept: boolean;
}

export enum T3CodeAway {
  NoEdge = "noEdge",
  NotHosted = "notHosted",
  NoAnswer = "noAnswer",
}

/** The T3 Code on the box's edge, or why there is none to show. */
export type T3CodeEdge =
  | { away: T3CodeAway }
  | ({ away: null; sessions: number } & T3CodeStanding);

type Wire = Record<string, unknown>;

class Reader {
  private static readonly signIn = "https://accounts.t3.codes/";

  static text(value: unknown): string | null {
    return typeof value === "string" && value.length > 0 ? value : null;
  }

  private static state(value: unknown): T3CodeState {
    return Object.values(T3CodeState).find((word) => word === value) ?? T3CodeState.Unavailable;
  }

  static standing(wire: Wire): T3CodeStanding {
    const url = Reader.text(wire.url);
    return {
      state: Reader.state(wire.state),
      code: Reader.text(wire.code),
      url: url?.startsWith(Reader.signIn) === true ? url : null,
    };
  }

  static machine(value: unknown): T3CodeMachine | null {
    if (typeof value !== "object" || value === null) return null;
    const wire = value as Wire;
    return { state: Reader.state(wire.state), problem: Reader.text(wire.problem) };
  }

  static edge(wire: Wire): T3CodeEdge {
    if (wire.hosted !== true) {
      return { away: Object.values(T3CodeAway).find((word) => word === wire.reason) ?? T3CodeAway.NoAnswer };
    }
    return { away: null, ...Reader.standing(wire), sessions: Number(wire.sessions) || 0 };
  }
}

/** GET /api/t3code: null while the feature is off and has left no disk. */
export async function getT3Code(options: RequestOptions = {}): Promise<T3Code | null> {
  const wire = await t3code<Wire>(options);
  const enabled = wire.enabled === true;
  const kept = wire.kept === true;
  if (!enabled && !kept) return null;
  return {
    enabled,
    blocked: Object.values(T3CodeBlock).find((word) => word === wire.blocked) ?? null,
    machine: Reader.machine(wire.machine),
    kept,
  };
}

/** GET /api/t3code/edge: how the T3 Code on the box's edge stands. */
export async function getT3CodeEdge(options: RequestOptions = {}): Promise<T3CodeEdge> {
  return Reader.edge(await t3codeEdge<Wire>(options));
}

/** POST /api/t3code/remove: delete the disk left once T3 Code is off. */
export async function postT3CodeRemove(): Promise<void> {
  await t3codeRemove();
}
