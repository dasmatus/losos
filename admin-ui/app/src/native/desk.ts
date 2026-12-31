/* The app's `losos` commands (src-tauri/src/setup.rs): install the
 * terminal client, sign in with it, and set up this computer. The Rust side holds
 * the token and the progress; a page only ever reads who is signed in. */

import { run, type Problem } from "./glue";

/** One thing the app sets up, named after its `losos` command. */
export type Part = "repos" | "cloud" | "agents";

export type Stage = "waiting" | "running" | "done" | "failed";

export interface Step {
  part: Part;
  stage: Stage;
  /** What went wrong, or where the thing is now. */
  detail: string | null;
}

/** An AI tool found on this computer. */
export interface Tool {
  id: string;
  name: string;
  installed: boolean;
}

export interface View {
  url: string | null;
  /** Who `losos` is signed in as, once it is. */
  name: string | null;
  running: boolean;
  steps: Step[];
  tools: Tool[];
  /** Why the last sign-in ended without one. */
  problem: Problem | null;
  /** The box to open without asking, when the app has just started. */
  straight: string | null;
  /** Nothing here can look for boxes on the network, as inside Telegram. */
  typed?: boolean;
}

export const desk = {
  view: () => run<View>("desk"),
  /** Whether there is a `losos` for this computer, and it is here. */
  state: () => run<{ published: boolean; found: boolean }>("losos_state"),
  /** Copies the `losos` the app carries to `~/.local/bin`. */
  install: () => run<void>("losos_install"),
  /** Runs `losos auth login`; the window goes to LosOS Login or the box. */
  signIn: (url: string, accepted: string | null) => run<void>("sign_in", { url, accepted }),
  tools: () => run<Tool[]>("tools"),
  setUp: (parts: Part[], tools: string[]) => run<void>("set_up", { parts, tools }),
  /** Leave for the box's own pages. */
  enter: () => run<void>("enter"),
  terminal: () => run<void>("open_terminal"),
};
