import * as React from "react";
import { passwordRules, passwordRulesSet } from "@/graph/box/sign-in-rules";
import { keep, lastKept } from "@/kept/use-kept";
import { ApiError, isUnauthorized, useMe } from "@/lib/api";
import { BoxRules } from "./language";

/** GET /api/password-rules: the box's own rules for new passwords. */
export async function getPasswordRules(signal?: AbortSignal): Promise<BoxRules> {
  const { script } = await passwordRules({ signal });
  return BoxRules.of(script ?? "");
}

/** POST /api/people/password-rules: all of them, with an example password
 *  that keeps them, which the box checks and forgets. */
export async function postPasswordRules(script: string, example: string): Promise<BoxRules> {
  const kept = await passwordRulesSet({ input: { script, example } });
  return BoxRules.of(kept.script);
}

/* Every form on a page that asks for a new password shares one copy, so a
 * rule saved on the Users pane shows at once in the form below it. */
const listeners = new Set<(rules: BoxRules) => void>();

/** Where a page that asks before it draws keeps them. */
export enum KeptAs {
  Rules = "password rules",
}

/** Hand every open form the rules just saved. */
export function sharePasswordRules(rules: BoxRules): void {
  keep(KeptAs.Rules, rules);
  for (const listener of listeners) listener(rules);
}

enum Pause {
  Retry = 5000,
}

/** The rules a page brings itself: an edge gateway's, for all its boxes. */
export const PageRules = React.createContext<BoxRules | null | undefined>(undefined);

/** The box's rules, null until they are known: a failed read is asked again,
 *  never taken for "no rules". Only a lososd without the route has none. */
export function usePasswordRules(): BoxRules | null {
  const [rules, setRules] = React.useState<BoxRules | null>(() => lastKept<BoxRules | null>(KeptAs.Rules) ?? null);
  const name = useMe()?.name;
  const brought = React.useContext(PageRules);
  const asks = brought === undefined;
  React.useEffect(() => {
    if (!asks) return;
    const controller = new AbortController();
    let retry: number | undefined;
    const ask = () =>
      getPasswordRules(controller.signal)
        .then((known) => {
          if (!controller.signal.aborted) setRules(known);
        })
        .catch(async (error: unknown) => {
          if (controller.signal.aborted || isUnauthorized(error)) return;
          if (error instanceof ApiError && error.status === 404) setRules(await BoxRules.of(""));
          else retry = window.setTimeout(ask, Pause.Retry);
        });
    listeners.add(setRules);
    void ask();
    return () => {
      listeners.delete(setRules);
      window.clearTimeout(retry);
      controller.abort();
    };
  }, [name, asks]);
  return asks ? rules : brought;
}

/** The rules of a script somebody is writing: the last text that was read,
 *  until the next one is. */
export function useDraftRules(script: string): BoxRules | null {
  const [rules, setRules] = React.useState<BoxRules | null>(null);
  React.useEffect(() => {
    let current = true;
    void BoxRules.of(script).then((read) => {
      if (current) setRules(read);
    });
    return () => {
      current = false;
    };
  }, [script]);
  return rules;
}
