import * as React from "react";
import { Cloud } from "@keyline-icons/react";

import { CloudPicker } from "@/components/cloud-picker";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogDescription, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { FieldError, Input } from "@/components/ui/input";
import { Progress } from "@/components/ui/progress";
import type { CloudEntry } from "@/lib/cloud-files";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { useCloudAvailable } from "@/lib/use-cloud-available";
import { formatBytes } from "./format-bytes";
import { StackRow } from "./rows";
import type { CopyPlace, ImageCopies } from "./use-image-copies";

/* An operating system out of the person's own LosOS Cloud files. The file
 * goes to other people's machines, so a dialog says who can read it before
 * anything is sent. */

export interface CloudImages {
  copies: ImageCopies;
  /** The largest image the edge takes, in bytes. */
  limit: number;
}

/** A file's name as an image's name: no ending, 40 characters at most. */
export function imageName(file: string): string {
  return file.replace(/\.(qcow2|qcow|img)$/i, "").slice(0, 40);
}

export function EfiField({
  checked,
  disabled,
  onChange,
}: {
  checked: boolean;
  disabled: boolean;
  onChange: (checked: boolean) => void;
}) {
  const t = useT();
  return (
    <label className="flex items-center gap-2 text-[13px] text-ink">
      <input
        type="checkbox"
        className="size-4 accent-accent"
        checked={checked}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
      />
      {t("machines.images.efi")}
    </label>
  );
}

/** "From LosOS Cloud", hidden where this box runs no LosOS Cloud for the
 *  person signed in. */
export function CloudImageButton({ copies, limit, place, disabled }: CloudImages & { place: CopyPlace; disabled: boolean }) {
  const t = useT();
  const available = useCloudAvailable();
  const [picking, setPicking] = React.useState(false);
  const [entry, setEntry] = React.useState<CloudEntry | null>(null);
  const accept = React.useCallback(
    (file: CloudEntry) => /\.(qcow2|qcow|img)$/i.test(file.name) && file.size <= limit,
    [limit],
  );
  if (!available) return null;
  return (
    <>
      <Button variant="secondary" disabled={disabled || copies.copy !== null} onClick={() => setPicking(true)}>
        <KeylineIcon icon={Cloud} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("machines.cloud.button")}
      </Button>
      <CloudPicker
        open={picking}
        onOpenChange={setPicking}
        accept={accept}
        title={t("machines.cloud.pick")}
        action={t("together.picker.choose")}
        onPick={(entries) => setEntry(entries[0] ?? null)}
      />
      {entry !== null && (
        <SendDialog key={entry.path} entry={entry} place={place} copies={copies} onClose={() => setEntry(null)} />
      )}
    </>
  );
}

function SendDialog({
  entry,
  place,
  copies,
  onClose,
}: {
  entry: CloudEntry;
  place: CopyPlace;
  copies: ImageCopies;
  onClose: () => void;
}) {
  const t = useT();
  const id = React.useId();
  const [name, setName] = React.useState(imageName(entry.name));
  const [efi, setEfi] = React.useState(false);
  const [problem, setProblem] = React.useState<string | null>(null);
  const [asking, setAsking] = React.useState(false);

  const send = async (event: React.FormEvent) => {
    event.preventDefault();
    const trimmed = name.trim();
    if (trimmed.length === 0) return setProblem(t("machines.start.nameInvalid"));
    setAsking(true);
    if (await copies.start({ path: entry.path, name: trimmed, efi }, place)) return onClose();
    setAsking(false);
  };

  return (
    // Once sent, the box has the request: closing then would look like a no.
    <Dialog
      open
      dismissible={!asking}
      onOpenChange={(open) => !open && onClose()}
      labelledBy={`${id}-title`}
      describedBy={`${id}-readers`}
    >
      <form onSubmit={(event) => void send(event)}>
        <DialogHeader>
          <DialogTitle id={`${id}-title`}>{t("machines.cloud.title")}</DialogTitle>
          <DialogDescription id={`${id}-readers`}>
            {t("machines.cloud.readers", { file: entry.name, size: formatBytes(entry.size) })}
          </DialogDescription>
        </DialogHeader>
        <DialogBody className="space-y-3">
          <div className="space-y-1.5">
            <label htmlFor={`${id}-name`} className="text-[13px] font-medium text-ink">
              {t("machines.images.name")}
            </label>
            <Input
              id={`${id}-name`}
              value={name}
              maxLength={40}
              disabled={asking}
              aria-invalid={problem !== null}
              aria-describedby={problem === null ? undefined : `${id}-problem`}
              onChange={(event) => setName(event.target.value)}
            />
            <FieldError id={`${id}-problem`}>{problem}</FieldError>
          </div>
          <EfiField checked={efi} disabled={asking} onChange={setEfi} />
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="secondary" disabled={asking} onClick={onClose}>
            {t("machines.cloud.cancel")}
          </Button>
          <Button type="submit" disabled={asking}>
            {t("machines.cloud.send")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}

/** The running copy, drawn where it was asked for. */
export function CloudCopyRow({ copies, place, last }: { copies: ImageCopies; place: CopyPlace; last?: boolean }) {
  const t = useT();
  const { copy } = copies;
  const shown = copy !== null && copies.place === place;
  const words = React.useRef<HTMLParagraphElement>(null);
  // The button that asked for the copy is disabled now, so the focus it had
  // would be lost.
  React.useEffect(() => {
    if (shown && document.activeElement === document.body) words.current?.focus({ preventScroll: true });
  }, [shown]);
  if (!shown) return null;
  const stopping = copy.state === "stopping";
  const percent = copy.size > 0 ? Math.floor((copy.sent / copy.size) * 100) : 0;
  return (
    <StackRow last={last} data-testid="machines-cloud-copy">
      <div className="flex items-center justify-between gap-3">
        <p ref={words} tabIndex={-1} className="text-[13px] text-ink outline-none">
          {stopping
            ? t("machines.cloud.stopping", { name: copy.name })
            : t("machines.cloud.copying", { name: copy.name, percent })}
        </p>
        <Button size="sm" variant="secondary" disabled={stopping} onClick={() => void copies.stop()}>
          {t("machines.cloud.stop")}
        </Button>
      </div>
      <Progress className="mt-2" value={percent} label={t("machines.cloud.copyingLabel")} />
    </StackRow>
  );
}
