import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldDescription, FieldError, FieldLabel } from "@/components/ui/field";
import { MonoInput } from "@/components/ui/input";
import type { AppRunAs } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { changesToValues } from "@/screens/settings/values-form";
import type { InstallDialogProps } from "./assistant-install-dialog";
import { StoreRunAsField } from "./run-as-field";
import { rowsFit, rowsToChanges, ServiceConfigForm, type ConfigRow } from "./service-config-form";
import { useShop } from "./shop";

/* A service's one dialog: its name on this box, the account it runs as and
 * its settings. Installing the same service twice makes two of them, which
 * is what the name is for. */

/** A lowercase letter, then up to 39 letters, digits or dashes, and no
 *  dash at the end; the box refuses anything else. */
export function isServiceName(name: string): boolean {
  return /^[a-z]([-a-z0-9]{0,38}[a-z0-9])?$/.test(name);
}

/** A name to start from, made of the service's own. */
export function serviceName(title: string): string {
  const slug = title
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^[^a-z]+/, "")
    .slice(0, 40)
    .replace(/-+$/, "");
  return slug === "" ? "service" : slug;
}

export function ServiceInstallDialog({
  item,
  runAs: open,
  sending,
  onClose,
  onInstall,
}: InstallDialogProps & {
  /** The accounts a service may run as now (GET /api/store/services). */
  runAs: readonly AppRunAs[];
}) {
  const t = useT();
  const shop = useShop();
  const titleId = React.useId();
  const nameId = React.useId();
  const [kept, setKept] = React.useState(item);
  const [name, setName] = React.useState("");
  const [rows, setRows] = React.useState<ConfigRow[]>([]);
  const [runAs, setRunAs] = React.useState<AppRunAs>("notshared");
  // Another service starts the dialog over.
  React.useEffect(() => {
    if (item === null) return;
    setKept(item);
    setName(serviceName(item.name));
    setRows([]);
    setRunAs("notshared");
  }, [item]);

  const shown = item ?? kept;
  const valid = isServiceName(name);
  const ready = valid && rowsFit(rows);
  const busy = sending || shop.disabled;

  const install = async (): Promise<void> => {
    if (shown === null || !ready) return;
    const values = { ...changesToValues(rowsToChanges(rows)), release: name };
    if (await onInstall(shown, { itemId: shown.id, target: "box", values, runAs })) onClose();
  };

  return (
    <Dialog
      open={item !== null}
      onOpenChange={(next) => next || onClose()}
      dismissible={!sending}
      labelledBy={titleId}
      dialogClassName="w-[min(34rem,calc(100vw-2rem))]"
      className="flex flex-col"
      data-testid="store-service-dialog"
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{t("store.installTitle", { name: shown?.name ?? "" })}</DialogTitle>
      </DialogHeader>
      <DialogBody className="flex min-h-0 flex-col gap-5 overflow-y-auto">
        {shown !== null && shown.summary !== "" && <p className="text-[13px] leading-snug text-ink">{shown.summary}</p>}
        <Field invalid={!valid}>
          <FieldLabel htmlFor={nameId}>{t("storeServices.install.name")}</FieldLabel>
          <MonoInput
            id={nameId}
            value={name}
            maxLength={40}
            disabled={busy}
            aria-invalid={!valid || undefined}
            onChange={(event) => setName(event.target.value.toLowerCase())}
            data-testid="store-service-name"
          />
          <FieldError>{valid ? null : t("storeServices.install.nameInvalid")}</FieldError>
          <FieldDescription>{t("storeServices.install.nameHint")}</FieldDescription>
        </Field>
        <StoreRunAsField open={open} value={runAs} disabled={busy} onChange={setRunAs} />
        <ServiceConfigForm installRef={shown?.installRef ?? ""} rows={rows} onChange={setRows} disabled={busy} />
      </DialogBody>
      <DialogFooter>
        <Button variant="ghost" disabled={sending} onClick={onClose}>
          {t("store.cancel")}
        </Button>
        <Button disabled={busy || !ready} onClick={() => void install()} data-testid="store-service-confirm">
          {t(sending ? "store.installing" : "store.install")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
