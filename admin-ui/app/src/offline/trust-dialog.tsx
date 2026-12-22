import { Dialog, DialogBody, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { HelpLink } from "@/components/ui/help-link";
import { Skeleton } from "@/components/ui/skeleton";
import { useT } from "@/lib/i18n-react";
import { ReadyTrust } from "@/screens/wizard/StepTrust";
import { useSetupState } from "@/screens/wizard/useSetupState";

/* The first-run wizard's "Trust this box" step, for a device that skipped
 * it: the one-line installer, the certificate and its fingerprint. A lazy
 * chunk, loaded only when the banner's button is pressed. */

export default function TrustDialog({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const t = useT();
  const query = useSetupState();
  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy="trust-dialog-title" dialogClassName="w-[min(40rem,calc(100vw-2rem))]">
      <DialogHeader>
        <DialogTitle id="trust-dialog-title">{t("offline.trust.action")}</DialogTitle>
      </DialogHeader>
      <DialogBody data-testid="trust-dialog">
        {query.kind === "loading" && <Skeleton className="h-16 w-full" />}
        {query.kind === "ready" && (
          <div className="flex flex-col gap-4">
            <ReadyTrust query={query} />
          </div>
        )}
        {query.kind !== "loading" && query.kind !== "ready" && (
          <p className="text-[13px]">
            {t("offline.trust.unavailable")} <HelpLink entry="certificate-warning" />
          </p>
        )}
      </DialogBody>
    </Dialog>
  );
}
