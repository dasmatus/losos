import * as React from "react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Textarea } from "@/components/ui/textarea";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { isAbort } from "../api";
import { explain } from "../dialogs";
import { useAnswer, type Question } from "../reading";
import { readText, writeText } from "./api";

/** The copy this browser kept, with the version it was. */
const savedNote = (path: string): Question<{ text: string; etag: string }> => ({
  key: `cloud/note/saved/${path}`,
  ask: () => readText(path, { quiet: true }),
});

/** A note while the box is out of reach: typed here, sent when it is back. */
export function OfflineNoteEditor({
  name,
  path,
  onLive,
  preview,
}: {
  name: string;
  path: string;
  onLive: (text: string) => void;
  preview: React.ReactNode;
}) {
  const t = useT();
  const { value: saved, error } = useAnswer(savedNote(path));
  const [typed, setTyped] = React.useState<string | null>(null);
  const value = typed ?? saved?.text ?? null;

  const change = (next: string) => {
    setTyped(next);
    onLive(next);
    const options = saved !== null && saved.etag !== "" ? { etag: saved.etag } : {};
    void writeText(path, next, options).catch((err: unknown) => {
      if (!isAbort(err)) toast.error(t("notes.error.save"), explain(err), { help: "index" });
    });
  };

  return (
    <div className="flex flex-col gap-3" data-note-editor data-note-editor-offline>
      <p className="text-[12.5px] text-muted">{t("offline.sync.offline")}</p>
      {value === null ? (
        <Alert variant="crit">
          <AlertDescription>{explain(error)}</AlertDescription>
        </Alert>
      ) : (
        <div className="grid gap-4 xl:grid-cols-2">
          <Textarea
            value={value}
            onChange={(event) => change(event.target.value)}
            aria-label={t("collab.label", { name })}
            placeholder={t("notes.edit.placeholder")}
            className="min-h-[55dvh]"
          />
          <div className="hidden rounded-card border border-hair bg-surface px-7 py-5 xl:block" aria-label={t("notes.edit.preview")}>
            {preview}
          </div>
        </div>
      )}
    </div>
  );
}
