import { call, type RequestOptions } from "@/lib/api";

/* The T3 Code machines of this box (GET /api/t3code, administrators only).
 * What a machine prints is the machine's own word, so the answer is read
 * field by field here before anything is drawn. */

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

export interface T3CodeMachine {
  number: number;
  state: T3CodeState;
  code: string | null;
  /** Where the code is entered; null unless it is T3's own sign-in page. */
  url: string | null;
  problem: string | null;
}

export interface T3Code {
  /** Off, the box can still hold disks of machines it ran. */
  enabled: boolean;
  blocked: T3CodeBlock | null;
  machines: T3CodeMachine[];
  /** Machines no longer in use whose disk is still on the box. */
  kept: number[];
}

type Wire = Record<string, unknown>;

class Reader {
  static readonly signIn = "https://accounts.t3.codes/";

  static text(value: unknown): string | null {
    return typeof value === "string" && value.length > 0 ? value : null;
  }

  static list(value: unknown): Wire[] {
    return Array.isArray(value) ? value : [];
  }

  static machine(wire: Wire): T3CodeMachine {
    const url = Reader.text(wire.url);
    return {
      number: Number(wire.number),
      state: Object.values(T3CodeState).find((word) => word === wire.state) ?? T3CodeState.Unavailable,
      code: Reader.text(wire.code),
      url: url?.startsWith(Reader.signIn) === true ? url : null,
      problem: Reader.text(wire.problem),
    };
  }
}

/** GET /api/t3code: null while the feature is off and has left no disk. */
export async function getT3Code(options: RequestOptions = {}): Promise<T3Code | null> {
  const wire = await call<Wire>("/api/t3code", options);
  const enabled = wire.enabled === true;
  const kept = Reader.list(wire.kept).map(Number);
  if (!enabled && kept.length === 0) return null;
  return {
    enabled,
    blocked: Object.values(T3CodeBlock).find((word) => word === wire.blocked) ?? null,
    machines: Reader.list(wire.machines).map(Reader.machine),
    kept,
  };
}

/** POST /api/t3code/remove: delete the disk of a machine no longer in use. */
export async function postT3CodeRemove(number: number): Promise<void> {
  await call("/api/t3code/remove", {
    method: "POST",
    contentType: "application/json",
    body: JSON.stringify({ number }),
  });
}
