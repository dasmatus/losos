import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldLabel } from "@/components/ui/field";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { useT } from "@/lib/i18n-react";
import { useShop } from "./shop";
import type { StoreInstallRequest, StoreItem } from "./types";

/* Where an add-on or a skill goes: one assistant, or, for an add-on, all of
 * them. An assistant that has it already is not offered again. */

enum Place {
  /** No assistant's slug holds a colon. */
  Everyone = "box:",
}

export interface InstallDialogProps {
  /** What is being installed; null while the dialog is closed. */
  item: StoreItem | null;
  sending: boolean;
  onClose: () => void;
  onInstall: (item: StoreItem, request: StoreInstallRequest) => Promise<boolean>;
}

export function AssistantInstallDialog({ item, sending, onClose, onInstall }: InstallDialogProps) {
  const t = useT();
  const shop = useShop();
  const titleId = React.useId();
  const placeId = React.useId();
  const [picked, setPicked] = React.useState("");
  // Kept while the dialog closes, so its text does not blank mid-animation.
  const [kept, setKept] = React.useState<StoreItem | null>(item);
  React.useEffect(() => {
    if (item === null) return;
    setKept(item);
    setPicked("");
  }, [item]);
  const shown = item ?? kept;

  const has = new Set((shown === null ? [] : shop.recordsOf(shown)).map((record) => record.assistantSlug ?? Place.Everyone));
  const places = shop.assistants
    .filter((assistant) => !has.has(assistant.slug))
    .map((assistant) => ({ value: assistant.slug, label: assistant.display }));
  if (shown?.kind === "mcp" && !has.has(Place.Everyone)) {
    places.push({ value: Place.Everyone, label: t("store.place.everyone") });
  }
  const place = places.find((entry) => entry.value === picked)?.value ?? places[0]?.value ?? "";

  const install = async (): Promise<void> => {
    if (shown === null) return;
    const request: StoreInstallRequest =
      place === Place.Everyone
        ? { itemId: shown.id, target: "box" }
        : { itemId: shown.id, target: "assistant", assistantSlug: place };
    if (await onInstall(shown, request)) onClose();
  };

  return (
    <Dialog
      open={item !== null}
      onOpenChange={(open) => open || onClose()}
      dismissible={!sending}
      labelledBy={titleId}
      data-testid="store-install-dialog"
    >
      <DialogHeader>
        <DialogTitle id={titleId}>{t("store.installTitle", { name: shown?.name ?? "" })}</DialogTitle>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-4">
        {shown !== null && shown.summary !== "" && <p className="text-[13px] leading-snug text-ink">{shown.summary}</p>}
        <Field>
          <FieldLabel htmlFor={placeId}>{t("store.place.label")}</FieldLabel>
          <NativeSelect
            id={placeId}
            value={place}
            disabled={sending || places.length === 0}
            onChange={(event) => setPicked(event.target.value)}
            data-testid="store-install-place"
          >
            {places.map((entry) => (
              <NativeSelectOption key={entry.value} value={entry.value}>
                {entry.label}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </Field>
      </DialogBody>
      <DialogFooter>
        <Button variant="ghost" disabled={sending} onClick={onClose}>
          {t("store.cancel")}
        </Button>
        <Button disabled={sending || shop.disabled || place === ""} onClick={() => void install()} data-testid="store-install-confirm">
          {t(sending ? "store.installing" : "store.install")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
