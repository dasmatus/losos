/* The language of the box's own password rules in the browser: the code
 * lososd decides with (backend/password-rules-core), built to WebAssembly.
 * ./pkg is gitignored: `bun run rules` writes it in a checkout and the Nix
 * build copies the losos-password-rules-wasm package into it. */

import init, { Draft, Rules } from "./pkg/losos_password_rules_core.js";
import wasmUrl from "./pkg/losos_password_rules_core_bg.wasm?url";

/** One rule: the administrator's sentence, and whether a password keeps it. */
export interface Verdict {
  says: string;
  kept: boolean;
}

/** What is wrong with a script, and on which line where that is known. */
export interface Flaw {
  line: number | null;
  column: number | null;
  says: string;
}

export interface Answer {
  rules: Verdict[];
  flaw: Flaw | null;
}

let ready: Promise<unknown> | null = null;
let loaded = false;

/** Fetches the language once for the page; a failed fetch is tried again. */
export function loadLanguage(): Promise<unknown> {
  ready ??= init({ module_or_path: wasmUrl }).then(
    () => {
      loaded = true;
    },
    (error: unknown) => {
      ready = null;
      throw error;
    },
  );
  return ready;
}

/** A script of rules, read once and asked at every keystroke. */
export class BoxRules {
  /** `read` is null where there is nothing to read, or no way to. */
  private constructor(
    readonly script: string,
    private readonly read: Rules | null,
  ) {}

  /** The rules of `script`. Without WebAssembly only the box can judge. */
  static async of(script: string): Promise<BoxRules> {
    if (script.trim() === "") return new BoxRules("", null);
    try {
      await loadLanguage();
      return new BoxRules(script, new Rules(script));
    } catch {
      return new BoxRules(script, null);
    }
  }

  get none(): boolean {
    return this.script === "";
  }

  /** What the rules make of a password for `name`; null when only the box
   *  can tell. */
  judge(password: string, name: string): Answer | null {
    if (this.none) return { rules: [], flaw: null };
    if (this.read === null) return null;
    const answer = JSON.parse(this.read.judge(password, name, Math.floor(Date.now() / 1000))) as Partial<Answer>;
    return { rules: answer.rules ?? [], flaw: answer.flaw ?? null };
  }
}

/** The example `id` as a rule under `says`, once the language is loaded. */
export function exampleRule(id: string, says: string): string {
  return Rules.example(id, says) ?? "";
}

/** Asks one thing about a script being written; null until the language is
 *  loaded, or where there is nothing to say. */
export function askDraft<Answer>(script: string, ask: (draft: Draft) => string): Answer | null {
  if (!loaded) return null;
  const draft = new Draft(script);
  try {
    return JSON.parse(ask(draft)) as Answer | null;
  } finally {
    draft.free();
  }
}
