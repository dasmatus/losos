import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Label } from "@/components/ui/label";
import { NativeSelect } from "@/components/ui/native-select";
import type { ImageOffer, NewPc } from "@/graph/manage/netboot-types";
import { useT } from "@/lib/i18n-react";

interface EraseDialogProps {
  /** The PC an admin is about to accept. */
  pc: NewPc | null;
  boxes: ImageOffer[];
  onClose: () => void;
  onErase: (mac: string, from: string) => void;
}

/** Asks before the disks of a PC are erased, and whose settings it gets. */
export function EraseDialog({ pc, boxes, onClose, onErase }: EraseDialogProps) {
  const t = useT();
  const id = React.useId();
  const ready = boxes.filter((box) => box.state === "ready").map((box) => box.name);
  const [chosen, setChosen] = React.useState<string | null>(null);
  const from = chosen !== null && ready.includes(chosen) ? chosen : (ready[0] ?? null);
  return (
    <Dialog open={pc !== null} onOpenChange={(open) => !open && onClose()} labelledBy={`${id}-title`} describedBy={`${id}-body`}>
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t("newPcs.erase.title", { name: pc?.model || pc?.mac || "" })}</DialogTitle>
        <DialogDescription id={`${id}-body`}>
          {t(from === null ? "newPcs.erase.none" : "newPcs.erase.body")}
        </DialogDescription>
      </DialogHeader>
      <DialogBody>
        {ready.length > 1 && (
          <div className="grid gap-2">
            <Label htmlFor={`${id}-from`}>{t("newPcs.erase.from")}</Label>
            <NativeSelect id={`${id}-from`} value={from ?? ""} onChange={(event) => setChosen(event.target.value)}>
              {ready.map((name) => (
                <option key={name}>{name}</option>
              ))}
            </NativeSelect>
          </div>
        )}
      </DialogBody>
      <DialogFooter>
        <Button variant="ghost" onClick={onClose}>
          {t("ownFactors.cancel")}
        </Button>
        <Button variant="destructive" disabled={from === null} onClick={() => pc !== null && from !== null && onErase(pc.mac, from)}>
          {t("newPcs.erase.submit")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
