/* The recovery key behind the passkey, shown on request in the keys
 * dialog: the way back in on a host or device the passkey does not reach. */

import * as React from "react";
import { encodeRecoveryKey } from "matrix-js-sdk/lib/crypto-api";
import { Button } from "@/components/ui/button";
import { HintMark } from "@/components/hint";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import type { ChatKeys } from "./flow";

export function RecoveryKey({ chatKeys }: { chatKeys: ChatKeys }) {
  const t = useT();
  const [held, setHeld] = React.useState(false);
  const [shown, setShown] = React.useState<string | null>(null);
  React.useEffect(() => {
    let live = true;
    void chatKeys
      .held()
      .then((key) => live && setHeld(key !== null))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [chatKeys]);
  if (!held) return null;
  if (shown === null) {
    return (
      <div className="flex items-center gap-1.5">
        <Button size="sm" variant="secondary" onClick={() => void chatKeys.held().then((key) => setShown(key === null ? null : (encodeRecoveryKey(key) ?? null)))}>
          {t("chat.keys.showRecovery")}
        </Button>
        <HintMark text={t("chat.keys.recoveryHint")} />
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-2">
      <p className="rounded-control border border-line bg-sunk p-3 font-mono text-[14px] leading-relaxed tracking-wide break-words select-all" data-private="" data-testid="recovery-key">
        {shown}
      </p>
      <Button size="sm" variant="secondary" className="self-start" onClick={() => void navigator.clipboard.writeText(shown).then(() => toast.done(t("chat.security.copied")))}>
        {t("chat.security.copy")}
      </Button>
    </div>
  );
}
