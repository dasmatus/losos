import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { deleteUserApp, type UserAppSummary } from "@/lib/api";
import { useT } from "@/lib/i18n-react";

/** Asks before an app goes away, since its data goes with it. */
export function DeleteAppDialog({
  app,
  onClose,
  onDeleted,
}: {
  app: UserAppSummary | null;
  onClose: () => void;
  onDeleted: () => void;
}) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const [sending, setSending] = React.useState(false);
  // Kept while the dialog closes, so its text does not blank mid-animation.
  const [shown, setShown] = React.useState<UserAppSummary | null>(app);
  React.useEffect(() => {
    if (app !== null) setShown(app);
  }, [app]);

  const confirm = async (): Promise<void> => {
    if (app === null) return;
    setSending(true);
    try {
      await deleteUserApp(app.id);
      toast.success(t("userApps.deleted", { name: app.name }));
      onDeleted();
    } catch (error) {
      toast.error(t("userApps.deleteFailed"), error instanceof Error ? error.message : undefined, { help: "apps" });
    } finally {
      setSending(false);
    }
  };

  return (
    <Dialog
      open={app !== null}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      dismissible={!sending}
      labelledBy={titleId}
      describedBy={bodyId}
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{t("userApps.deleteTitle", { name: shown?.name ?? "" })}</DialogTitle>
      </DialogHeader>
      <DialogBody>
        <DialogDescription id={bodyId}>{t("userApps.deleteBody")}</DialogDescription>
      </DialogBody>
      <DialogFooter>
        <Button variant="ghost" disabled={sending} onClick={onClose}>
          {t("userApps.cancel")}
        </Button>
        <Button disabled={sending} onClick={() => void confirm()}>
          {sending && <Spinner size={14} label={t("userApps.delete")} />}
          {t("userApps.delete")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
