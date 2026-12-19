import * as React from "react";
import { Button, buttonVariants } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { FieldError } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { LoginRefusal, confirmApp, type NewApp } from "@/lib/login-factors";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";

/* Adding an authenticator app: the key LosOS Login made, as text and as an
 * otpauth: link, then the first code from the app. The app counts as added
 * only once that code passes. */

export function AppSetupDialog({
  setup,
  onClose,
  onAdded,
}: {
  setup: NewApp | null;
  onClose: () => void;
  onAdded: () => void;
}) {
  const t = useT();
  const id = React.useId();
  const [code, setCode] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);

  React.useEffect(() => {
    setCode("");
    setError(null);
  }, [setup]);

  const ready = /^\d{6}$/.test(code);
  const submit = async () => {
    if (!ready) return;
    setBusy(true);
    setError(null);
    try {
      await confirmApp(code);
      onAdded();
    } catch (failure) {
      const reason = failure instanceof LoginRefusal ? failure.reason : "";
      setError(reason === "banned" ? t("ownFactors.banned") : t("ownFactors.app.wrong"));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      open={setup !== null}
      onOpenChange={(next) => !next && onClose()}
      labelledBy={`${id}-title`}
      describedBy={`${id}-body`}
      data-testid="own-factors-app-setup"
    >
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void submit();
        }}
      >
        <DialogHeader>
          <DialogTitle id={`${id}-title`}>{t("ownFactors.app.title")}</DialogTitle>
          <DialogDescription id={`${id}-body`}>{t("ownFactors.app.body")}</DialogDescription>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-3">
          <p className="text-sm text-ink">
            {t("ownFactors.app.key")}{" "}
            <span data-testid="own-factors-app-secret" className="numeric font-medium tracking-wider break-all select-all">
              {setup?.secret}
            </span>
          </p>
          <a
            href={setup?.uri}
            data-testid="own-factors-app-link"
            className={cn(buttonVariants({ variant: "secondary", size: "sm" }), "w-fit")}
          >
            {t("ownFactors.app.link")}
          </a>
          <label htmlFor={id} className="sr-only">
            {t("ownFactors.app.code")}
          </label>
          <Input
            id={id}
            data-testid="own-factors-app-code"
            inputMode="numeric"
            autoComplete="one-time-code"
            maxLength={6}
            placeholder={t("ownFactors.app.code")}
            className="w-[10rem]"
            value={code}
            disabled={busy}
            aria-invalid={error !== null ? true : undefined}
            onChange={(event) => setCode(event.target.value.replace(/\D/g, ""))}
          />
          {error !== null && <FieldError>{error}</FieldError>}
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="secondary" onClick={onClose}>
            {t("ownFactors.cancel")}
          </Button>
          <Button type="submit" data-testid="own-factors-app-save" disabled={busy || !ready}>
            {t("ownFactors.app.save")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}
