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
import { useT } from "@/lib/i18n-react";

/** Asks before the file somebody wrote for a service goes. */
export function ResetDialog({
  name,
  open,
  onClose,
  onReset,
}: {
  name: string;
  open: boolean;
  onClose: () => void;
  onReset: () => Promise<void>;
}) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const [sending, setSending] = React.useState(false);
  const confirm = async (): Promise<void> => {
    setSending(true);
    try {
      await onReset();
    } finally {
      setSending(false);
    }
  };
  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      dismissible={!sending}
      labelledBy={titleId}
      describedBy={bodyId}
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{t("compose.reset.title", { name })}</DialogTitle>
      </DialogHeader>
      <DialogBody>
        <DialogDescription id={bodyId}>{t("compose.reset.body")}</DialogDescription>
      </DialogBody>
      <DialogFooter>
        <Button variant="ghost" disabled={sending} onClick={onClose}>
          {t("compose.cancel")}
        </Button>
        <Button disabled={sending} onClick={() => void confirm()}>
          {t("compose.reset.confirm")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
