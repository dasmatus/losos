import * as React from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Spinner } from "@/components/ui/progress";
import type { InstalledApp } from "@/lib/api";
import { useT } from "@/lib/i18n-react";

/* Asks before an app is taken away; its files stay in its user's data
 * folder, and the dialog names it. */

type RemovableApp = Pick<InstalledApp, "release" | "runAs">;

export function RemoveAppDialog({
  record,
  onClose,
  onRemove,
}: {
  record: RemovableApp | null;
  onClose: () => void;
  onRemove: (release: string) => Promise<boolean>;
}) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const [sending, setSending] = React.useState(false);
  // Kept while the dialog closes, so its text does not blank mid-animation.
  const [shown, setShown] = React.useState<RemovableApp | null>(record);
  React.useEffect(() => {
    if (record !== null) setShown(record);
  }, [record]);

  const confirm = async () => {
    if (record === null) return;
    setSending(true);
    try {
      if (await onRemove(record.release)) onClose();
    } finally {
      setSending(false);
    }
  };

  return (
    <Dialog
      open={record !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      dismissible={!sending}
      labelledBy={titleId}
      describedBy={bodyId}
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{t("install.removeTitle", { name: shown?.release ?? "" })}</DialogTitle>
      </DialogHeader>
      <DialogBody>
        <DialogDescription id={bodyId}>
          {t("install.removeBody", {
            path: shown === null ? "" : `/home/${shown.runAs}/data/apps/${shown.release}`,
          })}
        </DialogDescription>
      </DialogBody>
      <DialogFooter>
        <Button variant="ghost" disabled={sending} onClick={onClose}>
          {t("install.cancel")}
        </Button>
        <Button disabled={sending} onClick={() => void confirm()}>
          {sending && <Spinner size={14} label={t("install.sending")} />}
          {t("install.removeConfirm")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
