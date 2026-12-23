import * as React from "react";
import { ApiError, call } from "@/lib/api";
import type { Rule } from "./types";

interface Kept {
  rules?: Rule[];
}

/** GET /api/password-rules: the box's own rules for new passwords. */
async function getPasswordRules(signal: AbortSignal): Promise<Rule[]> {
  const kept = await call<Kept>("/api/password-rules", { signal });
  return Array.isArray(kept.rules) ? kept.rules : [];
}

/** POST /api/people/password-rules: all of them, with an example password
 *  that keeps them, which the box checks and forgets. */
export async function postPasswordRules(rules: Rule[], example: string): Promise<Rule[]> {
  const kept = await call<Kept>("/api/people/password-rules", {
    method: "POST",
    contentType: "application/json",
    body: JSON.stringify({ rules: { rules }, example }),
  });
  return kept.rules ?? [];
}

/* Every form on a page that asks for a new password shares one copy, so a
 * rule saved on the Users pane shows at once in the form below it. */
const listeners = new Set<(rules: Rule[]) => void>();

/** Hand every open form the rules just saved. */
export function sharePasswordRules(rules: Rule[]): void {
  for (const listener of listeners) listener(rules);
}

/** The box's rules, null until they are known. A lososd without the route
 *  has none; a box that did not answer still checks them itself. */
export function usePasswordRules(): Rule[] | null {
  const [rules, setRules] = React.useState<Rule[] | null>(null);
  React.useEffect(() => {
    const controller = new AbortController();
    listeners.add(setRules);
    getPasswordRules(controller.signal)
      .then(setRules)
      .catch((error: unknown) => {
        if (error instanceof ApiError) setRules([]);
      });
    return () => {
      listeners.delete(setRules);
      controller.abort();
    };
  }, []);
  return rules;
}
