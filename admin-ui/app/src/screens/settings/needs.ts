import type { OptionDoc } from "@/lib/api";
import { OWNED } from "@/lib/option-value";
import type { SettingsForm } from "./use-settings-form";

/* What an option needs before it does anything, for the Features and
 * Advanced panes. The document names one other option (`needs`), which may
 * need another itself: T3 Code needs hosted machines, and those need the
 * box to share its disk. */

type Draft = Pick<SettingsForm, "draft" | "extra" | "options">;

/* Whether bool option `name` is on in the draft: the form's field when a
 * pane owns it, else the line overrides.nix will carry, else what the box
 * runs with. An option the document does not have counts as on, so a stale
 * `needs` never locks a row. */
function draftOn(form: Draft, name: string): boolean {
  const owned = OWNED[name];
  if (owned !== undefined && form.draft !== null) return form.draft[owned.key] === true;
  const raw = form.extra[name];
  if (raw === "true" || raw === "false") return raw === "true";
  const option = form.options?.options.find((candidate) => candidate.name === name);
  return option === undefined || option.current !== false;
}

/** The first option `option` needs, near to far, that is off in the draft.
 *  Null when all of them are on. */
export function firstOff(form: Draft, option: Pick<OptionDoc, "name" | "needs">): string | null {
  const seen = new Set([option.name]);
  let next = option.needs;
  while (next !== undefined && !seen.has(next)) {
    if (!draftOn(form, next)) return next;
    seen.add(next);
    const name = next;
    next = form.options?.options.find((candidate) => candidate.name === name)?.needs;
  }
  return null;
}
