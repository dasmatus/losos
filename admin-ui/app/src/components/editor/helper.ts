/* A language as the code editor asks it for help: a crate built to
 * WebAssembly that answers in the JSON of backend/editor-core. */

/** One text, read once. Places are offsets as JavaScript counts. */
export interface Draft {
  offers(at: number): string | undefined;
  hover(at: number): string | undefined;
  call(at: number): string | undefined;
  free(): void;
}

export interface Helper {
  /** Fetches the language; asked again after a failure, it tries again. */
  load(): Promise<unknown>;
  /** Null until it is loaded. */
  read(text: string): Draft | null;
  /** The mistakes in a text, for a language that looks for them itself. */
  flaws?(text: string): readonly HelperFlaw[];
  /** The brackets and quotes closed as they are typed; a language that
   *  names none gets the usual ones. */
  pairs?: readonly string[];
  /** For a language whose words are not a script's. */
  words?: Words;
}

/** Which letters matter to the list of suggestions. */
export interface Words {
  /** What was just typed when the list opens by itself. */
  open: RegExp;
  /** What may be typed on while the same list stands. */
  more: RegExp;
}

/** A mistake as a language tells it: a sentence, or the key of one. */
export interface HelperFlaw {
  from: number;
  to: number;
  severity: "error" | "warning";
  says: string;
  translated: boolean;
  holes: Record<string, string>;
}

/** Asks one thing about a text; null where there is nothing to say. */
export function ask<Answer>(helper: Helper, text: string, what: (draft: Draft) => string | undefined): Answer | null {
  const draft = helper.read(text);
  if (draft === null) return null;
  try {
    const answer = what(draft);
    return answer === undefined ? null : (JSON.parse(answer) as Answer);
  } finally {
    draft.free();
  }
}

/** The mistakes a text has, and the text is let go. */
export function flawsIn(draft: (Draft & { flaws(): string }) | null): HelperFlaw[] {
  if (draft === null) return [];
  try {
    return JSON.parse(draft.flaws()) as HelperFlaw[];
  } finally {
    draft.free();
  }
}

/** Loads a language at most once at a time, and says whether it is there. */
export class Loader {
  #ready: Promise<unknown> | null = null;
  #loaded = false;
  readonly #fetch: () => Promise<unknown>;

  constructor(fetch: () => Promise<unknown>) {
    this.#fetch = fetch;
  }

  get loaded(): boolean {
    return this.#loaded;
  }

  load(): Promise<unknown> {
    this.#ready ??= this.#fetch().then(
      () => {
        this.#loaded = true;
      },
      (error: unknown) => {
        this.#ready = null;
        throw error;
      },
    );
    return this.#ready;
  }
}
