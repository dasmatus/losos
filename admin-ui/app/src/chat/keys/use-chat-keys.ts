/* Runs flow.ts once chat is signed in: set up on the first device, unlock on
 * another, with the passkey the person signs in with. What needs the person
 * is in the Message keys dialog (passkey-way.tsx): a click the browser wants
 * first, or a passkey to add to their sign-in. */

import * as React from "react";
import { toast } from "@/components/ui/toast";
import { LoginRefusal } from "@/lib/login-factors";
import { useT } from "@/lib/i18n-react";
import type { Signed } from "../session";
import type { Trust } from "../security";
import { ChatKeys } from "./flow";
import { type AskPasskey, ChatPasskey, PasskeyError, PasskeyFailure } from "./passkey";
import { KeyStore } from "./store";

export enum KeysStep {
  /** Nothing to do, or chat is at it. */
  Quiet = "quiet",
  /** The passkey they sign in with, from a click. */
  Use = "use",
  /** They sign in without a passkey, so there is one to add. */
  Add = "add",
  /** No passkey opens the keys at this address yet: another device does. */
  OtherDevice = "otherDevice",
}

/** How a click on the passkey ended. */
export enum KeysEnd {
  Done = "done",
  /** The browser gave no passkey. */
  Refused = "refused",
  /** The passkey is too old to open keys. */
  NoPrf = "noPrf",
  /** LosOS Login wants the password first. */
  Password = "password",
  /** Something else, said in a toast. */
  Failed = "failed",
}

export interface ChatKeysState {
  step: KeysStep;
  /** With the passkey they sign in with, or with a new one for it. */
  run: (add: boolean) => Promise<KeysEnd>;
}

/** Opens the Message keys dialog, from anywhere in chat. */
export const OpenKeys = React.createContext<() => void>(() => undefined);

/** What is left to do, before any prompt. */
async function stepFor(keys: ChatKeys, trust: Trust): Promise<KeysStep> {
  if (trust === "unverified") return (await KeyStore.here(ChatPasskey.rpId())).length === 0 ? KeysStep.OtherDevice : KeysStep.Use;
  if ((await ChatPasskey.mine()).length === 0) return KeysStep.Add;
  return trust === "ready" && (await keys.unsealed()).length === 0 ? KeysStep.Quiet : KeysStep.Use;
}

/** The end an error is, or null for one nobody expected. */
function endOf(error: unknown): KeysEnd | null {
  if (error instanceof LoginRefusal && error.reason === "elevation") return KeysEnd.Password;
  if (!(error instanceof PasskeyError)) return null;
  return error.why === PasskeyFailure.NoPrf ? KeysEnd.NoPrf : KeysEnd.Refused;
}

export function useChatKeys(signed: Signed, trust: Trust, recheck: () => void): ChatKeysState {
  const t = useT();
  const [step, setStep] = React.useState(KeysStep.Quiet);
  const keys = React.useMemo(() => new ChatKeys(signed.client, signed.keys), [signed]);
  const seen = React.useRef<Trust | null>(null);

  const run = React.useCallback(
    async (add: boolean): Promise<KeysEnd> => {
      const known = () => (trust === "ready" ? keys.unsealed() : ChatPasskey.mine());
      const ask: AskPasskey = add ? ChatPasskey.add : async (salt) => ChatPasskey.use(await known(), salt);
      try {
        if (trust === "new") await keys.setUp(ask);
        else if (trust === "ready") await keys.adopt(ask);
        else if (!(await keys.unlock())) return KeysEnd.Refused;
        setStep(KeysStep.Quiet);
        recheck();
        return KeysEnd.Done;
      } catch (error: unknown) {
        const end = endOf(error);
        // An added passkey is there to use, whatever came after it.
        if (add && end !== KeysEnd.Password) void stepFor(keys, trust).then(setStep, () => undefined);
        if (end !== null) return end;
        toast.error(t(trust === "unverified" ? "chat.security.unlockFailed" : "chat.security.setupFailed"), error instanceof Error ? error.message : String(error), { help: "chat" });
        return KeysEnd.Failed;
      }
    },
    [keys, recheck, t, trust],
  );

  React.useEffect(() => {
    if (trust === "loading" || seen.current === trust) return;
    seen.current = trust;
    void (async () => {
      const next = await stepFor(keys, trust).catch(() => (trust === "ready" ? KeysStep.Quiet : KeysStep.Use));
      // Chat asks by itself only when messages wait for it.
      const asks = next === KeysStep.Use && trust !== "ready";
      if (!asks || (await run(false)) !== KeysEnd.Done) setStep(next);
    })();
  }, [trust, run, keys]);

  return { step, run };
}
