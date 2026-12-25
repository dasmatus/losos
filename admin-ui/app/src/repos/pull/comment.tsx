import * as React from "react";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { useLocale, useT } from "@/lib/i18n-react";
import { whenFull } from "../format";
import { Markdown } from "../markdown";
import { failed, Person } from "../parts";

/* One comment: who wrote it, with when in a tooltip, and its text. An empty
 * description says so in the same tooltip. */
export function CommentCard({ login, at, body, empty }: { login: string; at: string; body: string; empty?: string }) {
  useLocale(); // the date is written in it
  const blank = body.trim() === "";
  const about = blank && empty !== undefined ? `${whenFull(at)} · ${empty}` : whenFull(at);
  return (
    <article className="overflow-hidden rounded-card border border-line bg-surface" data-comment>
      <header className={blank ? "px-4 py-2 text-[12.5px]" : "border-b border-line bg-sunk/60 px-4 py-2 text-[12.5px]"}>
        <Hint text={about}>
          <span className="inline-flex">
            <Person login={login} />
          </span>
        </Hint>
      </header>
      {!blank && <Markdown source={body} className="px-4 py-3" />}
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
