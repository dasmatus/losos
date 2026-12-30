import * as React from "react";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { useLocale, useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { whenFull } from "../format";
import { Markdown } from "../markdown";
import { failed, Person } from "../parts";
import { EditedMark, WordsEditor, WordsMenu, type WordsActions } from "./words";

type CardProps = {
  login: string;
  at: string;
  body: string;
  /** What to say of a description nobody wrote. */
  empty?: string;
  edited?: string | null;
  actions?: WordsActions;
};

/* One comment: who wrote it, with when in a tooltip, and its text. An empty
 * description says so in the same tooltip. */
export function CommentCard({ login, at, body, empty, edited = null, actions = {} }: CardProps) {
  useLocale(); // the date is written in it
  const t = useT();
  const [editing, setEditing] = React.useState(false);
  const blank = body.trim() === "" && !editing;
  const about = blank && empty !== undefined ? `${whenFull(at)} · ${empty}` : whenFull(at);
  return (
    <article className="overflow-hidden rounded-card border border-line bg-surface" data-comment>
      <header className={cn("flex min-h-10 items-center gap-2 px-4 py-2 text-[12.5px]", !blank && "border-b border-line bg-sunk/60")}>
        <Hint text={about}>
          <span className="inline-flex">
            <Person login={login} />
          </span>
        </Hint>
        {edited !== null && <EditedMark at={edited} />}
        {!editing && <WordsMenu actions={actions} onEdit={() => setEditing(true)} />}
      </header>
      {editing && actions.edit !== undefined ? (
        <div className="p-3">
          <WordsEditor
            body={body}
            empty={empty !== undefined}
            label={t(empty !== undefined ? "git.compare.prBody" : "git.pull.comment")}
            save={actions.edit}
            onClose={() => setEditing(false)}
          />
        </div>
      ) : (
        !blank && <Markdown source={body} className="px-4 py-3" />
      )}
    </article>
  );
}

export function CommentComposer({ onSend }: { onSend: (body: string) => Promise<void> }) {
  const t = useT();
  const [text, setText] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const send = (e: React.FormEvent) => {
    e.preventDefault();
    if (text.trim() === "" || busy) return;
    setBusy(true);
    onSend(text.trim()).then(
      () => {
        setText("");
        setBusy(false);
      },
      (err: unknown) => {
        setBusy(false);
        failed(t("git.pull.commentFailed"), err);
      },
    );
  };
  return (
    <form className="flex flex-col gap-2" onSubmit={send}>
      <Textarea rows={4} value={text} onChange={(e) => setText(e.target.value)} aria-label={t("git.pull.comment")} placeholder={t("git.pull.commentPlaceholder")} />
      <div className="flex justify-end">
        <Button type="submit" size="sm" disabled={text.trim() === "" || busy}>
          {t("git.pull.comment")}
        </Button>
      </div>
    </form>
  );
}
