/* The one control chat shows about keys: a small button where it could
 * not set up or unlock the messages by itself. */

import { Button } from "@/components/ui/button";
import { HintMark } from "@/components/hint";
import { useT } from "@/lib/i18n-react";
import type { Trust } from "../security";
import { type ChatKeysState, KeysStep } from "./use-chat-keys";

export function KeysButton({ state, trust, onDialog }: { state: ChatKeysState; trust: Trust; onDialog: () => void }) {
  const t = useT();
  if (state.step === KeysStep.Quiet || trust === "ready" || trust === "loading") return null;
  const label = trust === "new" ? t("chat.keys.keep") : t("chat.keys.unlock");
  const fallback = trust === "new" ? t("chat.security.newLead") : t("chat.security.unverifiedLead");
  return (
    <div className="flex items-center gap-1.5 border-b border-hair px-4 py-2" data-chat-keys={state.step}>
      <Button variant="secondary" size="sm" onClick={state.step === KeysStep.Fallback ? onDialog : state.retry}>
        {label}
      </Button>
      <HintMark text={state.step === KeysStep.Fallback ? fallback : t("chat.keys.passkeyHint")} />
    </div>
  );
}
