/* A core answer: a refusal becomes a toast in the reader's language and
 * null; anything else is passed on. */

import { type MessageKey, t } from "@/lib/i18n";
import { type Err, isErr } from "../core";
import type { DiagramStore } from "../store";

export function problem(err: Err): string {
  return t(`dg.err.${err.error}` as MessageKey);
}

export function answer<T>(s: DiagramStore, r: T | Err): T | null {
  if (isErr(r)) {
    s.toast(problem(r));
    return null;
  }
  return r;
}
