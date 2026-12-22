import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field";
import { Textarea } from "@/components/ui/textarea";
import { useT } from "@/lib/i18n-react";
import { getStoreShare } from "../api";
import type { StoreShare } from "../types";
import { ShareFacts } from "./share-facts";
import { isStoreShare, messageOf } from "./shares";
import { tokenFromInput } from "./token";

/* Shows what a share somebody handed over holds. */

export function OpenShareDialog({ open, onClose }: { open: boolean; onClose: () => void }) {
  const t = useT();
  const titleId = React.useId();
  const fieldId = React.useId();
  const [text, setText] = React.useState("");
  const [wrong, setWrong] = React.useState<string | null>(null);
  const [reading, setReading] = React.useState(false);
  const [share, setShare] = React.useState<StoreShare | null>(null);
  React.useEffect(() => {
    if (!open) return;
    setText("");
    setWrong(null);
    setShare(null);
  }, [open]);

  const read = async (): Promise<void> => {
    const parsed = tokenFromInput(text);
    if ("error" in parsed) {
      setWrong(t(parsed.error === "empty" ? "storeSharing.import.empty" : "storeSharing.import.invalid"));
      return;
    }
    setReading(true);
    try {
      const found = await getStoreShare(parsed.token);
      if (isStoreShare(found)) setShare(found);
      else setWrong(t("storeSharing.import.failed"));
    } catch (error) {
      setWrong(messageOf(error));
    } finally {
      setReading(false);
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => next || onClose()}
      labelledBy={titleId}
      dialogClassName="w-[min(34rem,calc(100vw-2rem))]"
      data-testid="store-share-open-dialog"
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{t(share === null ? "storeSharing.open" : "storeSharing.import.previewTitle")}</DialogTitle>
      </DialogHeader>
      <DialogBody>
        {share !== null ? (
          <ShareFacts share={share} />
        ) : (
          <Field invalid={wrong !== null}>
            <FieldLabel htmlFor={fieldId}>{t("storeSharing.import.label")}</FieldLabel>
            <Textarea
              id={fieldId}
              value={text}
              rows={3}
              spellCheck={false}
              aria-invalid={wrong !== null || undefined}
              onChange={(event) => {
                setText(event.target.value);
                setWrong(null);
              }}
              data-testid="store-share-paste"
            />
            <FieldError>{wrong}</FieldError>
            <FieldDescription>{t("storeSharing.import.caption")}</FieldDescription>
          </Field>
        )}
      </DialogBody>
      <DialogFooter>
        <Button variant={share === null ? "ghost" : "primary"} onClick={onClose}>
          {t(share === null ? "store.cancel" : "store.close")}
        </Button>
        {share === null && (
          <Button disabled={reading} onClick={() => void read()} data-testid="store-share-read">
            {t(reading ? "storeSharing.import.reading" : "storeSharing.import.read")}
          </Button>
        )}
      </DialogFooter>
    </Dialog>
  );
}
