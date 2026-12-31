/* What a people picker offers (./suggest.tsx): whom it asks for, what a
 * suggestion puts in the field, and where it comes from. */

import * as React from "react";
import { suggestContacts, type ContactSuggestion } from "@/lib/api";
import type { useT } from "@/lib/i18n-react";

export type Want = "any" | "email" | "matrix" | "mesh" | "repos";

/** What a suggestion puts in the field, for each kind of field. */
export function valueFor(s: ContactSuggestion, want: Want): string | null {
  switch (want) {
    case "email":
      return s.emails[0] ?? null;
    case "matrix":
      return s.matrixId ?? null;
    case "mesh":
      return s.meshAddress ?? null;
    case "repos":
      // Their sign-in name, with the box for someone of another one. The
      // owner's account has another name, which nobody knows them by.
      return s.key.slice(s.key.indexOf(":") + 1);
    default:
      return s.emails[0] ?? s.matrixId ?? s.meshAddress ?? null;
  }
}

/** Where a suggestion comes from, in words. */
export function whence(s: ContactSuggestion, t: ReturnType<typeof useT>): string {
  if (s.source === "mesh") return t("contacts.suggest.mesh", { box: s.boxName ?? "" });
  return t(s.source === "box" ? "contacts.suggest.box" : "contacts.suggest.contact");
}

/** The suggestions for `q`, fetched as the person types, newest answer only. */
export function useSuggestions(q: string, want: Want, enabled = true): ContactSuggestion[] {
  const [found, setFound] = React.useState<ContactSuggestion[]>([]);
  React.useEffect(() => {
    if (!enabled) {
      setFound([]);
      return;
    }
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      suggestContacts(q.trim(), want, { signal: controller.signal })
        .then(setFound)
        .catch(() => {
          /* nothing to offer, then: the field still takes what is typed */
        });
    }, 120);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [q, want, enabled]);
  return found;
}
