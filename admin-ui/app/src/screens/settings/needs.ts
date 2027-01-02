import type { OptionDoc } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { nixUnquote, OWNED } from "@/lib/option-value";
import type { SettingsForm } from "./use-settings-form";

/* What an option needs before it does anything, for the Features and
 * Advanced panes. The document names one other option (`needs`), which may
 * need another itself: T3 Code needs hosted machines, and those need the
 * box to share its disk. */

export type Draft = Pick<SettingsForm, "draft" | "extra" | "options">;

/* Whether a literal of overrides.nix turns its option on or fills it in. */
function holds(raw: string): boolean {
  if (raw === "false" || raw === "null" || /^\[\s*\]$/.test(raw)) return false;
  return nixUnquote(raw)?.trim() !== "";
}

/* Whether option `name` is on, or filled in, in the draft: the form's field
 * when a pane owns it, else the line overrides.nix will carry, else what the
 * box runs with, or the default once the draft took its line away. An option
 * the document does not have counts as on, so a stale `needs` never locks a
 * row. */
export function draftOn(form: Draft, name: string): boolean {
  const owned = OWNED[name];
  if (owned !== undefined && form.draft !== null) return form.draft[owned.key] === true;
  const raw = form.extra[name];
  if (raw != null) return holds(raw);
  const option = form.options?.options.find((candidate) => candidate.name === name);
  if (option === undefined) return true;
  const value = option.set == null ? option.current : option.default;
  return value !== false && value !== null && !(typeof value === "string" && value.trim() === "");
}

/** The first option `option` needs, near to far, that is off in the draft.
 *  Null when all of them are on. */
export function firstOff(form: Draft, option: Pick<OptionDoc, "name" | "needs">): string | null {
  const seen = new Set([option.name]);
  let next = option.needs;
  while (next != null && !seen.has(next)) {
    if (!draftOn(form, next)) return next;
    seen.add(next);
    const name = next;
    next = form.options?.options.find((candidate) => candidate.name === name)?.needs;
  }
  return null;
}

/** The sentence that says an option waits for `off`: to be turned on, or
 *  filled in when it is no switch. */
export function needsText(form: Draft, off: string): MessageKey {
  const option = form.options?.options.find((candidate) => candidate.name === off);
  return option === undefined || option.editor.kind === "bool" ? "advanced.needs" : "advanced.needsValue";
}
