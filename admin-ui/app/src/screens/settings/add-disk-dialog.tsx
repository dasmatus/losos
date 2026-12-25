import * as React from "react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { MonoInput } from "@/components/ui/input";
import { Spinner } from "@/components/ui/progress";
import { getStorageDisks, isAbort, isUnauthorized, type DiskRow } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { formatBytes } from "./format";

/* Add disk (Settings → Storage). The box lists every whole disk and says which
 * are blank (backend/state-core/src/add_disk.rs); only those can be picked. The others
 * are shown with the box's sentence, so "why not this one?" has an answer.
 * pvcreate wipes the disk it is given, so the button stays off until the
 * disk's name is typed back exactly, and the box checks that again and
 * re-reads the disk before it writes anything. */

type Load =
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready"; disks: DiskRow[] };

export function AddDiskDialog({
  open,
  onClose,
  busy,
  onAdd,
}: {
  open: boolean;
  onClose: () => void;
  busy: boolean;
  onAdd: (path: string, confirm: string) => Promise<void>;
}) {
  const t = useT();
  const titleId = React.useId();
  const bodyId = React.useId();
  const [load, setLoad] = React.useState<Load>({ kind: "loading" });
  const [picked, setPicked] = React.useState<string | null>(null);
  const [typed, setTyped] = React.useState("");
  const [refusal, setRefusal] = React.useState<string | null>(null);

  React.useEffect(() => {
    if (!open) return;
    setLoad({ kind: "loading" });
    setPicked(null);
    setTyped("");
    setRefusal(null);
    const controller = new AbortController();
    void (async () => {
      try {
        const answer = await getStorageDisks({ signal: controller.signal });
        setLoad({ kind: "ready", disks: answer.disks });
      } catch (error) {
        if (isAbort(error) || isUnauthorized(error)) return;
        setLoad({ kind: "failed", message: error instanceof Error ? error.message : "" });
      }
    })();
    return () => controller.abort();
  }, [open]);

  const disks = load.kind === "ready" ? load.disks : [];
  const blank = disks.filter((d) => d.blank);
  const others = disks.filter((d) => !d.blank);
  const chosen = blank.find((d) => d.path === picked) ?? null;
  const matches = chosen !== null && typed === chosen.name;

  const submit = async () => {
    if (chosen === null || !matches) return;
    setRefusal(null);
    try {
      await onAdd(chosen.path, typed);
      onClose();
    } catch (error) {
      if (isUnauthorized(error)) return;
      setRefusal(error instanceof Error && error.message.length > 0 ? error.message : t("settings.form.noAnswer"));
    }
  };

  const label = (d: DiskRow) =>
    [d.name, formatBytes(d.sizeBytes), d.model ?? ""].filter((part) => part.length > 0).join(" · ");

  return (
    <Dialog open={open} onOpenChange={(next) => (next ? undefined : onClose())} labelledBy={titleId} describedBy={bodyId}>
      <DialogHeader>
        <DialogTitle id={titleId}>{t("panes.storage.addDisk.title")}</DialogTitle>
        <DialogDescription id={bodyId}>{t("panes.storage.addDisk.intro")}</DialogDescription>
      </DialogHeader>

      <DialogBody className="flex flex-col gap-3">
      <Alert variant="crit" data-testid="add-disk-warning">
        <AlertTitle>{t("panes.storage.addDisk.warning.title")}</AlertTitle>
        <AlertDescription>{t("panes.storage.addDisk.warning.body")}</AlertDescription>
      </Alert>

      {load.kind === "loading" && <Spinner size={16} label={t("panes.storage.addDisk.loading")} />}
      {load.kind === "failed" && (
        <Alert variant="crit">
          <AlertDescription>{load.message.length > 0 ? load.message : t("settings.form.noAnswer")}</AlertDescription>
        </Alert>
      )}
      {load.kind === "ready" && blank.length === 0 && (
        <p className="text-[13.5px] text-muted" data-testid="add-disk-none">
          {t("panes.storage.addDisk.none")}
        </p>
      )}

      {blank.length > 0 && (
        <fieldset className="flex flex-col gap-1.5" data-testid="add-disk-blank">
          <legend className="mb-1 text-[13px] text-muted">{t("panes.storage.addDisk.pick")}</legend>
          {blank.map((d) => (
            <label key={d.path} className="flex items-center gap-2 text-[14px]">
              <input
                type="radio"
                name="add-disk"
                value={d.path}
                checked={picked === d.path}
                onChange={() => {
                  setPicked(d.path);
                  setTyped("");
                  setRefusal(null);
                }}
              />
              <span className="numeric">{label(d)}</span>
            </label>
          ))}
        </fieldset>
      )}

      {others.length > 0 && (
        <ul className="flex flex-col gap-1 text-[12.5px] text-muted" data-testid="add-disk-others">
          {others.map((d) => (
            <li key={d.path}>
              <span className="numeric">{label(d)}</span> — {d.reason ?? t("panes.storage.addDisk.notBlank")}
            </li>
          ))}
        </ul>
      )}

      {chosen !== null && (
        <div className="flex flex-col gap-1.5">
          <label htmlFor={`${bodyId}-confirm`} className="text-[13.5px] text-ink">
            {t("panes.storage.addDisk.type", { name: chosen.name })}
          </label>
          <MonoInput
            id={`${bodyId}-confirm`}
            value={typed}
            autoComplete="off"
            spellCheck={false}
            onChange={(e) => setTyped(e.target.value)}
          />
        </div>
      )}

      {refusal !== null && (
        <Alert variant="crit" data-testid="add-disk-refusal">
          <AlertDescription>{refusal}</AlertDescription>
        </Alert>
      )}

      </DialogBody>

      <DialogFooter>
        <Button variant="ghost" onClick={onClose}>
          {t("panes.storage.cancel")}
        </Button>
        <Button variant="destructive" disabled={!matches || busy} onClick={() => void submit()}>
          {busy ? t("panes.storage.claiming") : t("panes.storage.addDisk.confirm")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
