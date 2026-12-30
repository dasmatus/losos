import * as React from "react";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { Textarea } from "@/components/ui/textarea";
import { KeylineIcon } from "@/lib/icon";
import { useLocale, useT } from "@/lib/i18n-react";
import { MoreHorizontal } from "@keyline-icons/react";
import { whenFull } from "../format";
import { failed } from "../parts";

/* Changing and deleting what one wrote: the mark that it was changed, the
 * menu beside it, and the box the words are changed in. */

/** What this person may do with a text; what they may not is left out. */
export interface WordsActions {
  edit?: (body: string) => Promise<unknown>;
  remove?: () => Promise<unknown>;
}

/** "edited", with when in its tooltip. */
export function EditedMark({ at }: { at: string }) {
  useLocale(); // the date is written in it
  const t = useT();
  return (
    <Hint text={whenFull(at)}>
      <span className="text-[12.5px] text-ink" data-edited>
        {t("gitTalk.edited")}
      </span>
    </Hint>
  );
}

export function WordsMenu({ actions, onEdit }: { actions: WordsActions; onEdit: () => void }) {
  const t = useT();
  const [asking, setAsking] = React.useState(false);
  const { edit, remove } = actions;
  if (edit === undefined && remove === undefined) return null;
  return (
    <>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={
            <Button variant="ghost" size="icon-xs" className="ml-auto text-ink" aria-label={t("gitTalk.menu")} data-words-menu>
              <KeylineIcon icon={MoreHorizontal} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </Button>
          }
        />
        <DropdownMenuContent align="end" className="min-w-32">
          {edit !== undefined && <DropdownMenuItem onClick={onEdit}>{t("gitTalk.edit")}</DropdownMenuItem>}
          {remove !== undefined && (
            <DropdownMenuItem className="text-crit" onClick={() => setAsking(true)}>
              {t("gitTalk.delete")}
            </DropdownMenuItem>
          )}
        </DropdownMenuContent>
      </DropdownMenu>
      {remove !== undefined && <DeleteDialog open={asking} onClose={() => setAsking(false)} remove={remove} />}
    </>
  );
}

function DeleteDialog({ open, onClose, remove }: { open: boolean; onClose: () => void; remove: () => Promise<unknown> }) {
  const t = useT();
  const id = React.useId();
  const [busy, setBusy] = React.useState(false);
  const go = () => {
    setBusy(true);
    remove()
      .then(onClose, (err: unknown) => failed(t("gitTalk.deleteFailed"), err))
      .finally(() => setBusy(false));
  };
  return (
    <Dialog open={open} onOpenChange={(on: boolean) => !on && onClose()} labelledBy={id}>
      <DialogHeader>
        <DialogTitle id={id}>{t("gitTalk.delete.title")}</DialogTitle>
      </DialogHeader>
      <DialogBody>{t("gitTalk.delete.forGood")}</DialogBody>
      <DialogFooter>
        <Button variant="secondary" onClick={onClose}>
          {t("git.cancel")}
        </Button>
        <Button variant="destructive" disabled={busy} onClick={go}>
          {t("gitTalk.delete")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}

type EditorProps = { body: string; empty?: boolean; label: string; save: (body: string) => Promise<unknown>; onClose: () => void };

/** The words in a text box; `empty` lets them all go. */
export function WordsEditor({ body, empty = false, label, save, onClose }: EditorProps) {
  const t = useT();
  const [text, setText] = React.useState(body);
  const [busy, setBusy] = React.useState(false);
  const cannot = busy || (!empty && text.trim() === "");
  const send = (e: React.FormEvent) => {
    e.preventDefault();
    if (cannot) return;
    setBusy(true);
    save(text).then(onClose, (err: unknown) => {
      setBusy(false);
      failed(t("gitTalk.saveFailed"), err);
    });
  };
  return (
    <form className="flex flex-col gap-2" onSubmit={send} data-words-editor>
      <Textarea rows={Math.min(16, Math.max(4, text.split("\n").length + 1))} value={text} onChange={(e) => setText(e.target.value)} aria-label={label} autoFocus />
      <div className="flex justify-end gap-2">
        <Button type="button" size="sm" variant="secondary" onClick={onClose}>
          {t("git.cancel")}
        </Button>
        <Button type="submit" size="sm" disabled={cannot}>
          {t("gitTalk.save")}
        </Button>
      </div>
    </form>
  );
}
