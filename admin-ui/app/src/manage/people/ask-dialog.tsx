import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";

interface AskDialogProps {
  /** Who it is about; null while it is closed. */
  name: string | null;
  title: MessageKey;
  body: MessageKey;
  confirm: MessageKey;
  onClose: () => void;
  onConfirm: (name: string) => void;
}

/** The question before a person's account changes on every box. */
export function AskDialog({ name, title, body, confirm, onClose, onConfirm }: AskDialogProps) {
  const t = useT();
  const id = React.useId();
  return (
    <Dialog
      open={name !== null}
      onOpenChange={(open) => !open && onClose()}
      labelledBy={`${id}-title`}
      describedBy={`${id}-body`}
    >
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t(title, { name: name ?? "" })}</DialogTitle>
        <DialogDescription id={`${id}-body`}>{t(body, { name: name ?? "" })}</DialogDescription>
      </DialogHeader>
      <DialogFooter>
        <Button variant="ghost" onClick={onClose}>
          {t("users.cancel")}
        </Button>
        <Button
          onClick={() => {
            onClose();
            if (name !== null) onConfirm(name);
          }}
        >
          {t(confirm)}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
