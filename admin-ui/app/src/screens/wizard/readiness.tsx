/* The password step's wait for a box that cannot take a password yet: the
 * poll of GET /api/setup/claim, and the panel that says what it waits for. */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { LoaderCircle } from "@keyline-icons/react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Spinner } from "@/components/ui/spinner";
import { getClaimState, isAbort } from "@/lib/api";
import { useT } from "@/lib/i18n-react";

/** How often the step asks lososd again while it is not ready. Each ask is a
 *  `crictl exec` on the box, so this is seconds, not milliseconds; the first
 *  boot's install takes minutes anyway. */
enum Readiness {
  PollMs = 5000,
}

export type ReadinessState =
  /* Not asked yet, or the answer is on its way: nothing is shown until the
   * first reply so a box that is ready never flashes a waiting panel, but
   * the form is disabled, as it is while waiting. */
  | { kind: "unknown" }
  /* lososd said not yet; `reason` is its sentence, `since` when waiting
   * began, `unreachable` whether the last poll got no answer at all. */
  | {
      kind: "waiting";
      reason: string | null;
      since: number;
      unreachable: boolean;
    }
  /* `waited` says whether a waiting panel was ever shown, so the step can
   * say "ready now" to someone who sat through it and nothing to anyone
   * else. */
  | { kind: "ready"; waited: boolean };

export interface ReadinessAnswer {
  state: ReadinessState;
  /** The submit got a 503: go back to waiting with lososd's reason. */
  notYet: (reason: string | null) => void;
}

/* Poll `GET /api/setup/claim` until `ready` is true. A lososd from before the
 * field answers without it, which reads as ready: an old box must not be
 * waited on forever for an answer it cannot give. A poll that fails outright
 * (the box rebooting, say) keeps waiting and says the box did not answer. */
export function useReadiness(enabled: boolean): ReadinessAnswer {
  const [state, setState] = React.useState<ReadinessState>(
    enabled ? { kind: "unknown" } : { kind: "ready", waited: false },
  );
  // Bumped by `notYet` so the effect below starts a fresh poll loop after a
  // 503 from the submit; `enabled` alone would not change.
  const [restarts, setRestarts] = React.useState(0);

  React.useEffect(() => {
    if (!enabled) return;
    const controller = new AbortController();
    let timer: ReturnType<typeof setTimeout> | undefined;
    let live = true;

    const ask = async (): Promise<void> => {
      try {
        const answer = await getClaimState({ signal: controller.signal });
        if (!live) return;
        if (answer.ready !== false) {
          setState((prev) => ({
            kind: "ready",
            waited: prev.kind === "waiting",
          }));
          return;
        }
        setState((prev) => ({
          kind: "waiting",
          reason: answer.waitingFor ?? null,
          since: prev.kind === "waiting" ? prev.since : Date.now(),
          unreachable: false,
        }));
      } catch (error) {
        if (!live || isAbort(error)) return;
        setState((prev) =>
          prev.kind === "waiting"
            ? { ...prev, unreachable: true }
            : {
                kind: "waiting",
                reason: null,
                since: Date.now(),
                unreachable: true,
              },
        );
      }
      timer = setTimeout(() => void ask(), Readiness.PollMs);
    };
    // A restart after a 503 already knows the answer is "not yet", so it
    // waits one interval before asking; the first run asks at once so a
    // ready box never shows the panel.
    if (restarts === 0) void ask();
    else timer = setTimeout(() => void ask(), Readiness.PollMs);

    return () => {
      live = false;
      controller.abort();
      if (timer !== undefined) clearTimeout(timer);
    };
  }, [enabled, restarts]);

  const notYet = React.useCallback((reason: string | null) => {
    setState((prev) => ({
      kind: "waiting",
      reason,
      since: prev.kind === "waiting" ? prev.since : Date.now(),
      unreachable: false,
    }));
    setRestarts((n) => n + 1);
  }, []);

  return { state, notYet };
}

/* What the owner sees instead of a disabled form with no explanation. The
 * reason is lososd's own sentence when it gave one, and the elapsed count
 * ticks so a long wait visibly is one rather than a hung page. */
export function WaitingPanel({ state, offer }: { state: ReadinessState; offer: React.ReactNode }) {
  const t = useT();
  const [now, setNow] = React.useState(() => Date.now());
  React.useEffect(() => {
    const id = setInterval(() => setNow(Date.now()), 1000);
    return () => clearInterval(id);
  }, []);
  if (state.kind !== "waiting") return null;
  const seconds = Math.max(0, Math.floor((now - state.since) / 1000));
  return (
    <Alert variant="default">
      <KeylineIcon icon={LoaderCircle} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertTitle className="flex items-center gap-2">
        <span className="flex-1">{t("wizard.signin.waiting.title")}</span>
        {offer}
      </AlertTitle>
      <AlertDescription>
        <div
          role="status"
          aria-live="polite"
          className="flex flex-col gap-2"
        >
          <p>{t("wizard.signin.waiting.body")}</p>
          {state.reason !== null && <p className="text-ink">{state.reason}</p>}
          <p className="flex items-center gap-2">
            <Spinner
              label={t("wizard.signin.waiting.title")}
            />
            {t("wizard.signin.waiting.since", { count: seconds })}
            {state.unreachable && (
              <span>{t("wizard.signin.waiting.unreachable")}</span>
            )}
          </p>
        </div>
      </AlertDescription>
    </Alert>
  );
}
