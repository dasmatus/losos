/* Runs flow.ts by itself once chat is signed in: set up on the first
 * device, unlock on another. Where that fails, the Message keys dialog has
 * the rest: a click the browser wants before a passkey prompt
 * (passkey-way.tsx), the recovery key and the emoji. */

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
  /** Try again, from a click; false when the passkey did not do it. */
  retry: () => Promise<boolean>;
  keys: ChatKeys;
}

/** Opens the Message keys dialog, from anywhere in chat. */
export const OpenKeys = React.createContext<() => void>(() => undefined);

export function useChatKeys(signed: Signed, trust: Trust, recheck: () => void): ChatKeysState {
  const t = useT();
  const [step, setStep] = React.useState(KeysStep.Quiet);
  const keys = React.useMemo(() => new ChatKeys(signed.client, signed.keys, { name: signed.name, displayName: signed.displayName }), [signed]);
  const tried = React.useRef<Trust | null>(null);

  const run = React.useCallback(
    async (want: Trust): Promise<boolean> => {
      if (want !== "new" && want !== "unverified") return true;
      setStep(KeysStep.Quiet);
      try {
        const done = want === "new" ? await keys.setUp().then(() => true) : await keys.unlock();
        setStep(done ? KeysStep.Quiet : KeysStep.Fallback);
        if (done) recheck();
        return done;
      } catch (error: unknown) {
        const refused = error instanceof PasskeyError;
        // A refusal can be a prompt closed by mistake, so the click stays.
        setStep(refused && error.why === PasskeyFailure.NeedsGesture ? KeysStep.NeedsClick : KeysStep.Fallback);
        if (!refused) toast.error(t(want === "new" ? "chat.security.setupFailed" : "chat.security.unlockFailed"), error instanceof Error ? error.message : String(error), { help: "chat" });
        return false;
      }
    },
    [keys, recheck, t],
  );

  React.useEffect(() => {
    if (trust === "loading" || tried.current === trust) return;
    tried.current = trust;
    void run(trust);
  }, [trust, run]);

  return { step, retry: () => run(trust), keys };
}
