import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Alert } from "@keyline-icons/react";

/** The question before an option that can lock people out is changed.
 *  Open while `names` holds the options asked about. */
export function DangerDialog({ names, onKeep, onChange }: { names: string | null; onKeep: () => void; onChange: () => void }) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  return (
    <Dialog
      open={names !== null}
      onOpenChange={(open) => {
        if (!open) onKeep();
      }}
      labelledBy={titleId}
      describedBy={bodyId}
    >
      <DialogHeader>
        <DialogTitle id={titleId} className="flex items-center gap-2">
          <KeylineIcon icon={Alert} size={19} strokeWidth={1.5} color="currentColor" className="text-warn" aria-hidden="true" />
          <span className="numeric">{t("advanced.danger.title", { name: names ?? "" })}</span>
        </DialogTitle>
        <DialogDescription id={bodyId}>{t("advanced.danger.body")}</DialogDescription>
      </DialogHeader>
      <DialogBody />
      <DialogFooter>
        <Button variant="ghost" onClick={onKeep}>
          {t("advanced.danger.keep")}
        </Button>
        <Button variant="destructive" onClick={onChange}>
          {t("advanced.danger.confirm")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
