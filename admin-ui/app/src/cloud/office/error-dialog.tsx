import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Disclosure } from "@/components/ui/disclosure";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import type { OfficeFailure } from "./api";

/** An Office import or open that failed, as a dialog: what happened in plain
 * words, the box's own message one click away, and a way forward. Dismissing
 * it is the same as going back. */
export function OfficeErrorDialog({
  error,
  name,
  raw,
  onRetry,
  onBack,
}: {
  error: OfficeFailure;
  name?: string;
  raw?: string;
  onRetry?: () => void;
  onBack: () => void;
}) {
  const t = useT();
  const detail = [error.detail, raw].find((d) => d !== undefined && d !== "" && d !== error.reason) ?? "";
  return (
    <Dialog
      open
      onOpenChange={(open) => {
        if (!open) onBack();
      }}
      labelledBy="office-error-title"
      describedBy="office-error-body"
      dialogClassName="w-[min(30rem,calc(100vw-2rem))]"
    >
      <DialogHeader>
        <DialogTitle id="office-error-title">{t(`office.error.${error.reason}.title` as MessageKey)}</DialogTitle>
        {name !== undefined && <DialogDescription>{name}</DialogDescription>}
      </DialogHeader>
      <DialogBody>
        <p id="office-error-body" className="text-sm">
          {t(`office.error.${error.reason}` as MessageKey, { ext: error.extension })}
        </p>
        {detail !== "" && (
          <Disclosure title={t("office.error.details")} className="mt-3">
            <pre data-import-detail className="mt-2 whitespace-pre-wrap break-words rounded-card bg-ground p-2 font-mono text-xs">
              {detail}
            </pre>
          </Disclosure>
        )}
      </DialogBody>
      <DialogFooter>
        <Button variant="secondary" onClick={onBack}>
          {t("office.back")}
        </Button>
        {onRetry !== undefined && <Button onClick={onRetry}>{t("office.retry")}</Button>}
      </DialogFooter>
    </Dialog>
  );
}
