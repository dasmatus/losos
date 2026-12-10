/* The app's one way to the box: Tauri commands (src-tauri/src/lib.rs), each
 * a thin wrapper over the losos crate's `losos::app::Client`, the same
 * sign-in, certificate pin and keychain as `losos login` and `losos call`.
 * The webview never holds a token: it names a box and a path, the Rust side
 * signs the request.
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
  readonly code: string;
  readonly help: string | null;
  constructor(problem: Problem) {
    super(problem.message);
    this.name = "GlueError";
    this.code = problem.code;
    this.help = problem.help ?? null;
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

export interface Probe {
  url: string;
  certificate: string | null;
  pinned: string | null;
  changed: boolean;
}

export interface SignIn {
  url: string;
  link: string;
  userCode: string;
  expiresIn: number;
}

export interface Answer {
  status: number;
  body: unknown;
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

async function run<T>(command: string, args?: Record<string, unknown>): Promise<T> {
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
  probe: (url: string) => run<Probe>("probe", { url }),
  beginSignIn: (url: string, accepted: string | null) => run<SignIn>("begin_sign_in", { url, accepted }),
  /** Resolves once the person approves in their browser. */
  finishSignIn: (url: string) => run<Record<string, unknown>>("finish_sign_in", { url }),
  call: (url: string, method: string, path: string, body: unknown = null) =>
    run<Answer>("call", { url, method, path, body }),
  /** Show the box's own web UI in this window, at the box's origin. */
  openWebUi: (url: string) => run<void>("open_web_ui", { url }),
  signOut: (url: string) => run<boolean>("sign_out", { url }),
  openLink: (link: string) => run<void>("open_link", { link }),
  /** The native header's text (the macOS title bar; the window title elsewhere). */
  setTitle: (title: string) => run<void>("set_title", { title }),
  /** Native vibrancy under the window on macOS: on above 0, off at 0. */
  setGlass: (level: number) => run<void>("set_glass", { level }),
};

/** GET a JSON document; a non-2xx reads as the box's own `error` word. */
export async function read(url: string, path: string): Promise<Record<string, unknown>> {
  const answer = await glue.call(url, "GET", path);
  const body = (typeof answer.body === "object" && answer.body !== null ? answer.body : {}) as Record<string, unknown>;
  if (answer.status < 200 || answer.status >= 300) {
    const word = typeof body.error === "string" ? body.error : `HTTP ${answer.status}`;
    throw new GlueError({ code: "losos::http", message: word });
  }
  return body;
}

/** A fingerprint in groups of four, as `losos login` prints it. */
export function groupPin(pin: string): string {
  return (pin.toUpperCase().match(/.{1,4}/g) ?? []).join(" ");
}
