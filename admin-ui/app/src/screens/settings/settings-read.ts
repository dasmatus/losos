import { getOptions, getSettings, isUnauthorized, isValidTime, type OptionsResponse, type SettingsResponse } from "@/lib/api";
import type { MessageKey } from "@/lib/i18n";
import { pageRead } from "./box-read";

/* The settings of the box with every option it declares: one document, which
 * the form (use-settings-form.ts) edits and Apply writes back whole. */

/** What lososd falls back to, and what an unusable field is replaced with. */
export enum Default {
  HostName = "losos",
  WindowStart = "23:00",
  WindowEnd = "07:00",
}

/** A sentence held as its key, or as the box's own words when it sent some,
 *  so it is in the language on screen whenever it is drawn. */
export type Msg = { key: MessageKey } | { raw: string };

export function describe(error: unknown): Msg {
  if (error instanceof Error && error.message.length > 0) return { raw: error.message };
  return { key: "settings.form.noAnswer" };
}

export interface BoxSettings {
  /** Null, like `options`, only when the box never gave them. */
  saved: SettingsResponse | null;
  options: OptionsResponse | null;
  error: Msg | null;
}

/* An <input type="time"> silently drops anything that is not HH:MM, so a
 * malformed stored window cannot be shown back the way a malformed name is:
 * the field would simply read empty. Substitute the default, which is what
 * the daemon falls back to as well, and take `saved` from the substituted
 * document so the substitution is not counted as a pending edit. */
function normalize(settings: SettingsResponse): SettingsResponse {
  return {
    ...settings,
    computeWindowStart: isValidTime(settings.computeWindowStart)
      ? settings.computeWindowStart
      : Default.WindowStart,
    computeWindowEnd: isValidTime(settings.computeWindowEnd)
      ? settings.computeWindowEnd
      : Default.WindowEnd,
  };
}

/* A box without the route (an older lososd) still gets its settings: the
 * pane then says the document is not served, and Apply writes the thirteen
 * lines as before. An answer that is not the document (a proxy's page, an
 * older daemon's empty object) counts as no document, not a broken form. */
async function readOptions(): Promise<OptionsResponse> {
  const doc = await getOptions().catch((error: unknown) => {
    if (isUnauthorized(error)) throw error;
    return null;
  });
  if (doc !== null && Array.isArray(doc.options) && Array.isArray(doc.stray)) return doc;
  return { available: false, version: 0, options: [], stray: [], excluded: {} };
}

export const settingsRead = pageRead<BoxSettings>("settings", {
  ask: async () => {
    const [saved, options] = await Promise.all([getSettings(), readOptions()]);
    return { saved: normalize(saved), options, error: null };
  },
  refused: (error, last) => ({ saved: last?.saved ?? null, options: last?.options ?? null, error: describe(error) }),
});
