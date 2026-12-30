import * as React from "react";
import { Cloud, Paperclip } from "@keyline-icons/react";
import { CloudPicker } from "@/components/cloud-picker";
import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { readCloudFile } from "@/lib/cloud-files";
import type { HandbookEntry } from "@/lib/handbook";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { useCloudAvailable } from "@/lib/use-cloud-available";

/** A file from this computer, or from LosOS Cloud where the box runs it. */
export function AttachButtons({ onFiles, disabled, locked, action, help }: { onFiles: (files: File[]) => void; disabled: boolean; locked: boolean; action: string | undefined; help: HandbookEntry }) {
  const t = useT();
  const input = React.useRef<HTMLInputElement>(null);
  const cloud = useCloudAvailable();
  const [picking, setPicking] = React.useState(false);
  return (
    <>
      <input
        ref={input}
        type="file"
        multiple
        hidden
        onChange={(event) => {
          onFiles([...(event.currentTarget.files ?? [])]);
          event.currentTarget.value = "";
        }}
      />
      <Button
        variant="ghost"
        size="icon-sm"
        aria-label={t("chat.composer.attach")}
        title={t(locked ? "superDuperSecureMessaging.sendLocked" : "chat.composer.attach")}
        onClick={() => input.current?.click()}
        disabled={disabled || locked}
        data-attach-locked={locked || undefined}
      >
        <KeylineIcon icon={Paperclip} className="size-4" />
      </Button>
      {cloud && (
        <Button
          variant="ghost"
          size="icon-sm"
          aria-label={t("chat.composer.fromCloud")}
          title={t(locked ? "superDuperSecureMessaging.sendLocked" : "chat.composer.fromCloud")}
          onClick={() => setPicking(true)}
          disabled={disabled || locked}
        >
          <KeylineIcon icon={Cloud} className="size-4" />
        </Button>
      )}
      <CloudPicker
        open={picking}
        onOpenChange={setPicking}
        multiple
        action={action}
        onPick={(entries) => {
          Promise.all(entries.map((entry) => readCloudFile(entry.path)))
            .then(onFiles)
            .catch((error: unknown) => toast.error(t("chat.share.failed"), error instanceof Error ? error.message : String(error), { help }));
        }}
      />
    </>
  );
}
