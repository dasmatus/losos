/* Setting up the message keys without a passkey: a recovery key made here,
 * for the person to copy or download before the dialog lets go of it. */

import * as React from "react";
import type { MatrixClient } from "matrix-js-sdk";
import { Button } from "@/components/ui/button";
import { DialogBody, DialogFooter } from "@/components/ui/dialog";
import { HintMark } from "@/components/hint";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";

function saveText(name: string, text: string): void {
  const url = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  document.body.append(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

/** First device, without a passkey: a recovery key to copy, and a backup. */
export function SetUp({ client, onDone }: { client: MatrixClient; onDone: () => void }) {
  const t = useT();
  const [key, setKey] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);
  const [saved, setSaved] = React.useState(false);
  const begin = async (): Promise<void> => {
    const crypto = client.getCrypto();
    if (crypto === undefined) return;
    setBusy(true);
    try {
      await crypto.bootstrapCrossSigning({
        // A first upload needs no password on this homeserver (MSC3967),
        // and chat has none to give.
        authUploadDeviceSigningKeys: async (makeRequest) => {
          await makeRequest(null);
        },
      });
      await crypto.bootstrapSecretStorage({
        createSecretStorageKey: async () => {
          const made = await crypto.createRecoveryKeyFromPassphrase();
          setKey(made.encodedPrivateKey ?? null);
          return made;
        },
        setupNewKeyBackup: true,
      });
    } catch (error) {
      toast.error(t("chat.security.setupFailed"), error instanceof Error ? error.message : String(error), { help: "chat" });
    } finally {
      setBusy(false);
    }
  };
  if (key === null) {
    return (
      <>
        <DialogBody className="flex flex-col gap-2 text-[13.5px]">
          <p className="flex items-start gap-1.5">
            {t("chat.security.setupLead")}
            <HintMark text={t("chat.security.setupHow")} className="mt-0.5" />
          </p>
        </DialogBody>
        <DialogFooter>
          <Button onClick={() => void begin()} disabled={busy}>
            {busy && <Spinner size={14} />}
            {t("chat.security.setupGo")}
          </Button>
        </DialogFooter>
      </>
    );
  }
  return (
    <>
      <DialogBody className="flex flex-col gap-3 text-[13.5px]">
        <p>{t("chat.security.keyLead")}</p>
        <p className="rounded-control border border-line bg-sunk p-3 font-mono text-[14px] leading-relaxed tracking-wide break-words select-all" data-private="" data-testid="recovery-key">
          {key}
        </p>
        <div className="flex gap-2">
          <Button
            size="sm"
            variant="secondary"
            onClick={() => {
              void navigator.clipboard.writeText(key).then(() => toast.done(t("chat.security.copied")));
              setSaved(true);
            }}
          >
            {t("chat.security.copy")}
          </Button>
          <Button
            size="sm"
            variant="secondary"
            onClick={() => {
              saveText("losos-chat-recovery-key.txt", `${key}\n`);
              setSaved(true);
            }}
          >
            {t("chat.security.download")}
          </Button>
        </div>
      </DialogBody>
      <DialogFooter>
        <Button onClick={onDone} disabled={!saved}>
          {t("chat.security.keySaved")}
        </Button>
      </DialogFooter>
    </>
  );
}
