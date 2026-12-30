import * as React from "react";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { FieldError } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { toast } from "@/components/ui/toast";
import { adminAdd, adminPassword } from "@/graph/manage/admins";
import type { GatewayAdmins } from "@/graph/manage/admins-types";
import { useT } from "@/lib/i18n-react";

/** Whose password the dialog sets; no name is an admin to add. */
export interface Editing {
  name: string | null;
}

interface AdminDialogProps {
  editing: Editing | null;
  onClose: () => void;
  onSaved: (now: GatewayAdmins) => void;
}

/** Adds an admin, or gives one a new password. */
export function AdminDialog({ editing, onClose, onSaved }: AdminDialogProps) {
  const t = useT();
  const id = React.useId();
  const [name, setName] = React.useState("");
  const [password, setPassword] = React.useState("");
  const [forgetApp, setForgetApp] = React.useState(false);
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);
  const existing = editing?.name ?? null;

  React.useEffect(() => {
    setName("");
    setPassword("");
    setForgetApp(false);
    setProblem(null);
  }, [editing]);

  const submit = async () => {
    setBusy(true);
    setProblem(null);
    const who = existing ?? name.trim();
    try {
      const saved =
        existing === null
          ? await adminAdd({ input: { name: who, password } })
          : await adminPassword({ name: who, input: { password, forgetApp } });
      onSaved(saved);
      toast.done(t(existing === null ? "admins.added" : "admins.renewed", { name: who }));
      onClose();
    } catch (error) {
      setProblem(error instanceof Error ? error.message : t("admins.failed"));
    } finally {
      setBusy(false);
    }
  };

  return (
    <Dialog open={editing !== null} onOpenChange={(open) => !open && onClose()} labelledBy={`${id}-title`} describedBy={`${id}-body`}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void submit();
        }}
      >
        <DialogHeader>
          <DialogTitle id={`${id}-title`}>
            {existing === null ? t("admins.add") : t("admins.newPasswordFor", { name: existing })}
          </DialogTitle>
          <DialogDescription id={`${id}-body`}>{t(existing === null ? "admins.addBody" : "admins.renewBody")}</DialogDescription>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-3">
          {existing === null && (
            <div>
              <Label htmlFor={`${id}-name`} className="mb-1.5 block">{t("admins.name")}</Label>
              <Input id={`${id}-name`} autoComplete="off" autoCapitalize="none" spellCheck={false} value={name} onChange={(event) => setName(event.target.value)} />
            </div>
          )}
          <div>
            <Label htmlFor={`${id}-password`} className="mb-1.5 block">{t("admins.password")}</Label>
            <Input id={`${id}-password`} type="password" autoComplete="new-password" value={password} onChange={(event) => setPassword(event.target.value)} />
          </div>
          {existing !== null && (
            <div className="flex items-center gap-2">
              <Checkbox id={`${id}-forget`} checked={forgetApp} onChange={(event) => setForgetApp(event.target.checked)} />
              <Label htmlFor={`${id}-forget`}>{t("admins.forgetApp")}</Label>
            </div>
          )}
          {problem !== null && <FieldError>{problem}</FieldError>}
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="secondary" onClick={onClose}>
            {t("ownFactors.cancel")}
          </Button>
          <Button type="submit" disabled={busy || password === "" || (existing === null && name.trim() === "")}>
            {t(existing === null ? "admins.add" : "admins.save")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}

interface RemoveDialogProps {
  name: string | null;
  onClose: () => void;
  onRemove: (name: string) => void;
}

/** The question before an admin is taken off. */
export function RemoveDialog({ name, onClose, onRemove }: RemoveDialogProps) {
  const t = useT();
  const id = React.useId();
  return (
    <Dialog open={name !== null} onOpenChange={(open) => !open && onClose()} labelledBy={`${id}-title`} describedBy={`${id}-body`}>
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t("admins.removeTitle", { name: name ?? "" })}</DialogTitle>
        <DialogDescription id={`${id}-body`}>{t("admins.removeBody")}</DialogDescription>
      </DialogHeader>
      <DialogBody />
      <DialogFooter>
        <Button variant="ghost" onClick={onClose}>
          {t("ownFactors.cancel")}
        </Button>
        <Button variant="destructive" onClick={() => name !== null && onRemove(name)}>
          {t("admins.remove")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
