/* The passkey in the Message keys dialog: the one the person signs in with,
 * from a click where the browser refused chat's own prompt, or a new one for
 * people who sign in with only a password. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { DialogBody } from "@/components/ui/dialog";
import { FieldError } from "@/components/ui/field";
import { HintMark } from "@/components/hint";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { ConfirmPasswordDialog } from "@/screens/settings/own-factors-confirm";
import { useT } from "@/lib/i18n-react";
import { type ChatKeysState, KeysEnd, KeysStep } from "./use-chat-keys";

interface PasskeyWayProps {
  state: ChatKeysState;
  /** This device reads the messages, so the passkey is for the next one. */
  unlocked: boolean;
  onDone: () => void;
  onOtherDevice: () => void;
}

export function PasskeyWay({ state, unlocked, onDone, onOtherDevice }: PasskeyWayProps) {
  const t = useT();
  const [busy, setBusy] = React.useState(false);
  const [end, setEnd] = React.useState<KeysEnd | null>(null);
  const adds = state.step === KeysStep.Add;
  const go = async (): Promise<void> => {
    setBusy(true);
    setEnd(null);
    const how = await state.run(adds);
    setBusy(false);
    setEnd(how);
    if (how !== KeysEnd.Done) return;
    toast.done(t("chat.keys.kept"));
    onDone();
  };
  if (state.step === KeysStep.Quiet && !busy) return null;
  if (state.step === KeysStep.OtherDevice) {
    return (
      <DialogBody className="flex flex-col gap-3 text-[13.5px]" data-chat-keys={state.step}>
        <p>{t("chat.keys.otherDevice")}</p>
        <Button onClick={onOtherDevice}>{t("chat.security.withDevice")}</Button>
      </DialogBody>
    );
  }
  return (
    <DialogBody className="flex flex-col gap-3 text-[13.5px]" data-chat-keys={state.step}>
      {adds && <p>{t("chat.keys.addLead")}</p>}
      {unlocked && !adds && <p>{t("chat.keys.useLead")}</p>}
      <div className="flex items-center gap-1.5">
        <Button className="flex-1" onClick={() => void go()} disabled={busy}>
          {busy && <Spinner size={14} />}
          {t(adds ? "chat.keys.addPasskey" : "chat.keys.usePasskey")}
        </Button>
        <HintMark text={t("chat.keys.passkeyHint")} />
      </div>
      {end === KeysEnd.Refused && <FieldError>{t("chat.keys.refused")}</FieldError>}
      {end === KeysEnd.NoPrf && (
        <FieldError>
          {t("chat.keys.tooOld")}{" "}
          <a className="underline underline-offset-2" href="/settings/account">
            {t("chat.keys.account")}
          </a>
        </FieldError>
      )}
      <ConfirmPasswordDialog
        open={end === KeysEnd.Password}
        onDone={(confirmed) => {
          setEnd(null);
          if (confirmed) void go();
        }}
      />
    </DialogBody>
  );
}
