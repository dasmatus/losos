/* The app's one way to the box: Tauri commands (src-tauri/src/lib.rs).
 * Connect checks a box's certificate and opens the box's own web UI in
 * this window; signing in with `losos` and setting up are in desk.ts.
 *
 * `window.__TAURI__` is Tauri's own global (app.withGlobalTauri in
 * tauri.conf.json), so the bundle needs no npm package of Tauri's. */

/** What a refused command says: the losos Problem, as the CLI shows it. */
export interface Problem {
  code: string;
  message: string;
  help?: string | null;
}

export class GlueError extends Error {
  readonly #code: string;
  get code() { return this.#code; }
  readonly #help: string | null;
  get help() { return this.#help; }
  constructor(problem: Problem) {
    super(problem.message);
    this.name = "GlueError";
    this.#code = problem.code;
    this.#help = problem.help ?? null;
  }
}

export interface Host {
  url: string;
  kind: "box" | "edge";
  signedIn: boolean;
  pinned: string | null;
}

/** A box announcing `_losos._tcp` on this network, not saved yet. Found
 *  is not trusted: it goes through probe, the certificate and LosOS Login
 *  like a typed address. */
export interface Found {
  name: string;
  url: string;
  version: string | null;
  addresses: string[];
}

/** An edge here that takes people to the boxes it serves, `boxes` being
 *  those of them this app found or saved. */
export interface Edge {
  name: string;
  url: string;
  boxes: string[];
}

export interface Probe {
  url: string;
  certificate: string | null;
  pinned: string | null;
  changed: boolean;
}

type Invoke = (command: string, args?: Record<string, unknown>) => Promise<unknown>;

function invoker(): Invoke | null {
  const tauri = (globalThis as { __TAURI__?: { core?: { invoke?: Invoke } } }).__TAURI__;
  return tauri?.core?.invoke ?? null;
}

/** True inside the Tauri shell. */
export function inApp(): boolean {
  return invoker() !== null;
}

export async function run<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  const invoke = invoker();
  if (invoke === null) throw new GlueError({ code: "losos::not_app", message: "Not inside the LosOS app" });
  try {
    return (await invoke(command, args)) as T;
  } catch (e) {
    if (typeof e === "object" && e !== null && "message" in e) throw new GlueError(e as Problem);
    throw new GlueError({ code: "losos::glue", message: String(e) });
  }
}

export const glue = {
  hosts: () => run<Host[]>("hosts"),
  /** Boxes on this network (mDNS, about three seconds). */
  discover: () => run<Found[]>("discover"),
  /** Edges here that serve boxes the app knows, the one with most first. */
  edges: () => run<Edge[]>("edges"),
  /** The box the edge at `url` takes `name` to; null when it has none now. */
  edgeBox: (url: string, name: string) => run<string | null>("edge_box", { url, name }),
  probe: (url: string) => run<Probe>("probe", { url }),
  /** Check the certificate, remember the box, and open its web UI in this window. */
  openBox: (url: string, accepted: string | null) => run<void>("open_box", { url, accepted }),
  /** The native header's text (the macOS title bar; the window title elsewhere). */
  setTitle: (title: string) => run<void>("set_title", { title }),
  /** Native vibrancy under the window on macOS: on above 0, off at 0. */
  setGlass: (level: number) => run<void>("set_glass", { level }),
};

/** A refusal in the person's words, with what to do about it. */
export function words(refused: unknown): string {
  if (!(refused instanceof GlueError)) return String(refused);
  return [refused.message, refused.help].filter(Boolean).join(" ");
}

/** A fingerprint in groups of four, as `losos login` prints it. */
export function groupPin(pin: string): string {
  return (pin.toUpperCase().match(/.{1,4}/g) ?? []).join(" ");
}
