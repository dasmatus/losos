import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { EmojiButton } from "@/emoji/emoji-button";
import { useT } from "@/lib/i18n-react";
import { most, type Accolade } from "./api";

/** Writes one accolade: an emoji for its medal, what it is for, and the
 *  story if there is one. */
export function AccoladeDialog({
  accolade,
  onClose,
  onSave,
}: {
  accolade: Accolade | null;
  onClose: () => void;
  onSave: (written: Accolade) => Promise<boolean>;
}) {
  const t = useT();
  const ids = { title: React.useId(), what: React.useId(), note: React.useId() };
  const [emblem, setEmblem] = React.useState(accolade?.emblem ?? "🏆");
  const [title, setTitle] = React.useState(accolade?.title ?? "");
  const [note, setNote] = React.useState(accolade?.note ?? "");
  const [busy, setBusy] = React.useState(false);
  const submit = async () => {
    setBusy(true);
    // The note is one line on the page, so a line break becomes a space.
    const saved = await onSave({ emblem, title: title.trim(), note: note.replace(/\s+/gu, " ").trim() });
    setBusy(false);
    if (saved) onClose();
  };
  return (
    <Dialog open onOpenChange={(next) => !next && onClose()} labelledBy={ids.title} dialogClassName="w-[min(28rem,calc(100vw-2rem))]">
      <form
        data-testid="accolade-dialog"
        onSubmit={(event) => {
          event.preventDefault();
          void submit();
        }}
      >
        <DialogHeader>
          <DialogTitle id={ids.title}>{t(accolade === null ? "profile.page.accolade.new" : "profile.page.accolade.change")}</DialogTitle>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-4">
          <div className="flex items-end gap-3">
            <EmojiButton
              label={t("profile.page.accolade.emblem")}
              side="bottom"
              onPick={setEmblem}
              render={
                <Button type="button" variant="secondary" className="size-12 shrink-0 rounded-full p-0 text-[24px]" data-testid="accolade-emblem">
                  {emblem}
                </Button>
              }
            />
            <Field className="min-w-0 flex-1">
              <FieldLabel htmlFor={ids.what}>{t("profile.page.accolade.what")}</FieldLabel>
              <Input
                id={ids.what}
                data-testid="accolade-title"
                value={title}
                maxLength={most.title}
                placeholder={t("profile.page.accolade.example")}
                autoFocus
                onChange={(event) => setTitle(event.target.value)}
              />
            </Field>
          </div>
          <Field>
            <FieldLabel htmlFor={ids.note}>{t("profile.page.accolade.note")}</FieldLabel>
            <Textarea id={ids.note} data-testid="accolade-note" value={note} maxLength={most.note} rows={3} onChange={(event) => setNote(event.target.value)} />
          </Field>
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="ghost" onClick={onClose}>
            {t("profile.page.cancel")}
          </Button>
          <Button type="submit" disabled={busy || title.trim() === ""} data-testid="accolade-save">
            {t("profile.page.save")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}
