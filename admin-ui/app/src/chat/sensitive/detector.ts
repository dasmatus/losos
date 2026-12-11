/* Sensitive-topic detection for the chat page: decide whether a piece of
 * text looks like it should go to Super duper secure messaging mode.
 *
 * Everything runs in this browser; text is never sent anywhere for
 * classification. `rulesDetector` needs no model. `modelDetector()` runs
 * multilingual-e5-small in a Web Worker against labelled examples, lazily,
 * only on first use. `combinedDetector` prefers the model when it is
 * allowed, loaded, and says something other than none, else the rules. */

import { ruleMatch } from "./rules";

export type Category =
  | "tax"
  | "finance"
  | "personal"
  | "employment"
  | "health"
  | "credentials"
  | "legal";

export interface Detector {
  detect(text: string): Promise<Category | null>;
}

export const rulesDetector: Detector = {
  detect(text: string): Promise<Category | null> {
    return Promise.resolve(ruleMatch(text));
  },
};

/* What the worker accepts and answers (sensitive-worker.ts). */
export type SensitiveLabel = Category | "none";
export type SensitiveIn =
  | { type: "init" }
  | { type: "classify"; id: number; text: string };
export type SensitiveOut = { type: "answer"; id: number; label: SensitiveLabel };

export const CATEGORY_NAMES: readonly Category[] = [
  "tax",
  "finance",
  "personal",
  "employment",
  "health",
  "credentials",
  "legal",
];

function isCategory(value: unknown): value is Category {
  return typeof value === "string" && (CATEGORY_NAMES as readonly string[]).includes(value);
}

/* Lazily starts a worker on first use; classify asks `{id, text}`, the
 * worker answers `{id, label}`. */
export function modelDetector(): Detector {
  let worker: Worker | null = null;
  let ids = 0;
  const pending = new Map<number, { done: (label: SensitiveLabel) => void; fail: (e: Error) => void }>();

  const start = (): Worker => {
    if (worker !== null) return worker;
    const w = new Worker(new URL("./sensitive-worker.ts", import.meta.url), { type: "module" });
    w.onmessage = (ev: MessageEvent<SensitiveOut>) => {
      const m = ev.data;
      if (m.type !== "answer") return;
      const waiter = pending.get(m.id);
      if (waiter === undefined) return;
      pending.delete(m.id);
      waiter.done(m.label);
    };
    w.onerror = (ev) => {
      const message = ev.message || "the sensitive-topic worker failed";
      for (const [id, waiter] of pending) {
        pending.delete(id);
        waiter.fail(new Error(message));
      }
    };
    w.postMessage({ type: "init" } satisfies SensitiveIn);
    worker = w;
    return w;
  };

  return {
    async detect(text: string): Promise<Category | null> {
      const w = start();
      const id = ids++;
      const label = await new Promise<SensitiveLabel>((done, fail) => {
        pending.set(id, { done, fail });
        try {
          w.postMessage({ type: "classify", id, text } satisfies SensitiveIn);
        } catch (e) {
          pending.delete(id);
          fail(e instanceof Error ? e : new Error(String(e)));
        }
      });
      return isCategory(label) ? label : null;
    },
  };
}

export function combinedDetector(opts: { modelAllowed: () => boolean; model?: Detector }): Detector {
  const model = opts.model ?? modelDetector();
  return {
    async detect(text: string): Promise<Category | null> {
      if (opts.modelAllowed()) {
        let found: Category | null = null;
        try {
          found = await model.detect(text);
        } catch {
          found = null;
        }
        if (found !== null) return found;
      }
      return ruleMatch(text);
    },
  };
}

/** The i18n key for a category's reason. */
export function reasonKey(category: Category): string {
  return `superDuperSecureMessaging.reason.${category}`;
}
