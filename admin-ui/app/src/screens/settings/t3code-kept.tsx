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
import { toast } from "@/components/ui/toast";
import { isUnauthorized } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { postT3CodeRemove } from "@/lib/t3code";
import { Row, RowText } from "./rows";

/* The disks of machines this box no longer runs. Each stays until someone
 * deletes it, so lowering the number of machines loses no work. */

interface Kept {
  kept: number[];
  enabled: boolean;
  locked: boolean;
  refresh: () => void;
}

export function T3CodeKept({ kept, enabled, locked, refresh }: Kept) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const [asked, setAsked] = React.useState(false);
  const [sending, setSending] = React.useState(false);
  // Kept while the dialog closes, so its text does not change on the way out.
  const [number, setNumber] = React.useState(0);

  const remove = async () => {
    setSending(true);
    try {
      await postT3CodeRemove(number);
      toast.done(t("t3code.kept.done", { number }));
    } catch (error) {
      if (!isUnauthorized(error)) {
        toast.error(t("t3code.kept.failed"), error instanceof Error ? error.message : "", { help: "index" });
      }
    } finally {
      setSending(false);
      setAsked(false);
      refresh();
    }
  };

  // The dialog is a sibling of the rows, so without a disk it is not there.
  if (kept.length === 0) return null;
  return (
    <>
      {kept.map((disk) => (
        <Row key={disk} last={disk === kept.at(-1)} data-testid={`t3code-kept-${disk}`}>
          <RowText title={t("t3code.kept.title", { number: disk })} hint={enabled ? t("t3code.kept.hint") : undefined} />
          <Button
            variant="secondary"
            size="sm"
            aria-label={t("t3code.kept.deleteOne", { number: disk })}
            disabled={locked || sending}
            onClick={() => {
              setNumber(disk);
              setAsked(true);
            }}
          >
            {t("t3code.kept.delete")}
          </Button>
        </Row>
      ))}
      <Dialog open={asked} onOpenChange={setAsked} dismissible={!sending} labelledBy={titleId} describedBy={bodyId}>
        <DialogHeader>
          <DialogTitle id={titleId}>{t("t3code.kept.ask", { number })}</DialogTitle>
        </DialogHeader>
        <DialogBody>
          <DialogDescription id={bodyId}>{t("t3code.kept.askBody")}</DialogDescription>
        </DialogBody>
        <DialogFooter>
          <Button variant="ghost" disabled={sending} onClick={() => setAsked(false)}>
            {t("t3code.kept.cancel")}
          </Button>
          <Button variant="destructive" disabled={sending} onClick={() => void remove()}>
            {sending && <Spinner size={14} />}
            {t("t3code.kept.confirm")}
          </Button>
        </DialogFooter>
      </Dialog>
    </>
  );
}
