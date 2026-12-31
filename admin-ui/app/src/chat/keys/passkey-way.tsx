/* The passkey in the Message keys dialog, above the recovery key and the
 * emoji: shown where the browser refused the prompt chat opened by itself,
 * since a click may get one. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { DialogBody } from "@/components/ui/dialog";
import { FieldError } from "@/components/ui/field";
import { HintMark } from "@/components/hint";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { type ChatKeysState, KeysStep } from "./use-chat-keys";

/** `children` are the other ways, held while the passkey prompt is open. */
export function PasskeyWay({ state, onDone, children }: { state: ChatKeysState; onDone: () => void; children: React.ReactNode }) {
  const t = useT();
  const [busy, setBusy] = React.useState(false);
  const [refused, setRefused] = React.useState(false);
  const ask = async (): Promise<void> => {
    setBusy(true);
    setRefused(false);
    const done = await state.retry();
    setBusy(false);
    setRefused(!done);
    if (!done) return;
    toast.done(t("chat.security.unlocked"));
    onDone();
  };
  const offered = busy || refused || state.step === KeysStep.NeedsClick;
  return (
    <>
      {offered && (
        <DialogBody className="flex flex-col gap-3 text-[13.5px]" data-chat-keys={state.step}>
          <div className="flex items-center gap-1.5">
            <Button className="flex-1" onClick={() => void ask()} disabled={busy}>
              {busy && <Spinner size={14} />}
              {t("chat.keys.usePasskey")}
            </Button>
            <HintMark text={t("chat.keys.passkeyHint")} />
          </div>
          {refused && <FieldError>{t("chat.keys.refused")}</FieldError>}
          <div className="flex items-center gap-3 text-[12px] text-ink">
            <span className="h-px flex-1 bg-hair" />
            {t("chat.security.or")}
            <span className="h-px flex-1 bg-hair" />
          </div>
        </DialogBody>
      )}
      <fieldset className="contents" disabled={busy}>
        {children}
      </fieldset>
    </>
  );
}
