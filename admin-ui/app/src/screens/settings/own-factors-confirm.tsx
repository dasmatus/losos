import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { FieldError } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { LoginRefusal, confirmPassword } from "@/lib/login-factors";
import { useT } from "@/lib/i18n-react";

/* The password typed again before a change to one's own second factors.
 * LosOS Login keeps changes open for five minutes after it; the pane asks
 * only when a change comes back refused for "elevation". */

export function ConfirmPasswordDialog({ open, onDone }: { open: boolean; onDone: (confirmed: boolean) => void }) {
  const t = useT();
  const id = React.useId();
  const [password, setPassword] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);

  React.useEffect(() => {
    if (!open) {
      setPassword("");
      setError(null);
    }
  }, [open]);

  const submit = async () => {
    if (password.length === 0) return;
    setBusy(true);
    setError(null);
    try {
      await confirmPassword(password);
      onDone(true);
    } catch (failure) {
      const reason = failure instanceof LoginRefusal ? failure.reason : "";
      setError(reason === "banned" ? t("ownFactors.banned") : t("ownFactors.confirm.wrong"));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => !next && onDone(false)}
      labelledBy={`${id}-title`}
      describedBy={`${id}-body`}
      data-testid="own-factors-confirm"
    >
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void submit();
        }}
      >
        <DialogHeader>
          <DialogTitle id={`${id}-title`}>{t("ownFactors.confirm.title")}</DialogTitle>
          <DialogDescription id={`${id}-body`}>{t("ownFactors.confirm.body")}</DialogDescription>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-2">
          <label htmlFor={id} className="sr-only">
            {t("ownFactors.confirm.password")}
          </label>
          <Input
            id={id}
            data-testid="own-factors-password"
            type="password"
            autoComplete="current-password"
            placeholder={t("ownFactors.confirm.password")}
            value={password}
            disabled={busy}
            aria-invalid={error !== null ? true : undefined}
            onChange={(event) => setPassword(event.target.value)}
          />
          {error !== null && <FieldError>{error}</FieldError>}
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="secondary" onClick={() => onDone(false)}>
            {t("ownFactors.cancel")}
          </Button>
          <Button type="submit" data-testid="own-factors-password-go" disabled={busy || password.length === 0}>
            {t("ownFactors.confirm.go")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}
