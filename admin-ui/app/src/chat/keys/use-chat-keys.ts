/* Runs flow.ts by itself once chat is signed in: set up on the first
 * device, unlock on another. What is left for the person is one small
 * button: a click the browser wants before a passkey prompt, or the
 * recovery key and emoji dialog where no passkey can do it. */

import * as React from "react";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import type { Signed } from "../session";
import type { Trust } from "../security";
import { ChatKeys } from "./flow";
import { PasskeyError, PasskeyFailure } from "./passkey";

export enum KeysStep {
  /** Nothing to do, or chat is at it. */
  Quiet = "quiet",
  /** The browser wants a click before it asks for the passkey. */
  NeedsClick = "needsClick",
  /** No passkey here: the recovery key or another device. */
  Fallback = "fallback",
}

export interface ChatKeysState {
  step: KeysStep;
  /** Try again, from a click. */
  retry: () => void;
  keys: ChatKeys;
}

export function useChatKeys(signed: Signed, trust: Trust, recheck: () => void): ChatKeysState {
  const t = useT();
  const [step, setStep] = React.useState(KeysStep.Quiet);
  const keys = React.useMemo(() => new ChatKeys(signed.client, signed.keys, { name: signed.name, displayName: signed.displayName }), [signed]);
  const tried = React.useRef<Trust | null>(null);

  const run = React.useCallback(
    (want: Trust, clicked: boolean) => {
      if (want !== "new" && want !== "unverified") return;
      setStep(KeysStep.Quiet);
      const work = want === "new" ? keys.setUp().then(() => true) : keys.unlock();
      work
        .then((done) => {
          setStep(done ? KeysStep.Quiet : KeysStep.Fallback);
          if (done) recheck();
        })
        .catch((error: unknown) => {
          if (error instanceof PasskeyError) {
            // Refused after a click: no such passkey here, so the other ways.
            setStep(error.why === PasskeyFailure.NeedsGesture && !clicked ? KeysStep.NeedsClick : KeysStep.Fallback);
            return;
          }
          setStep(KeysStep.Fallback);
          toast.error(t(want === "new" ? "chat.security.setupFailed" : "chat.security.unlockFailed"), error instanceof Error ? error.message : String(error), { help: "chat" });
        });
    },
    [keys, recheck, t],
  );

  React.useEffect(() => {
    if (trust === "loading" || tried.current === trust) return;
    tried.current = trust;
    run(trust, false);
  }, [trust, run]);

  return { step, retry: () => run(trust, true), keys };
}
