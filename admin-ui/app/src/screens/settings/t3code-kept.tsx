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

/* The disk the machine left once T3 Code is off. It stays until someone
 * deletes it, so turning T3 Code off loses no work. */

interface Kept {
  locked: boolean;
  refresh: () => void;
}

export function T3CodeKept({ locked, refresh }: Kept) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const [asked, setAsked] = React.useState(false);
  const [sending, setSending] = React.useState(false);

  const remove = async () => {
    setSending(true);
    try {
      await postT3CodeRemove();
      toast.done(t("t3code.kept.done"));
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

  return (
    <>
      <Row last data-testid="t3code-kept">
        <RowText title={t("t3code.kept.title")} hint={t("t3code.kept.hint")} />
        <Button
          variant="secondary"
          size="sm"
          aria-label={t("t3code.kept.deleteIt")}
          disabled={locked || sending}
          onClick={() => setAsked(true)}
        >
          {t("t3code.kept.delete")}
        </Button>
      </Row>
      <Dialog open={asked} onOpenChange={setAsked} dismissible={!sending} labelledBy={titleId} describedBy={bodyId}>
        <DialogHeader>
          <DialogTitle id={titleId}>{t("t3code.kept.ask")}</DialogTitle>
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
