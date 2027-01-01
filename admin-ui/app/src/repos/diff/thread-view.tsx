import * as React from "react";
import { useLocation } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { CircleCheck } from "@keyline-icons/react";
import { LineWords } from "../pull/line-words";
import { threadAt, type ReviewHooks, type Thread } from "./threads";

/* A thread under its line: the comments, a reply, and Resolve, which folds
 * it to one row. */

export function ThreadView({ thread, review }: { thread: Thread; review: ReviewHooks }) {
  const t = useT();
  const [replying, setReplying] = React.useState(false);
  const [text, setText] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const { root } = thread;
  const wanted = threadAt(useLocation().hash, [thread]) !== undefined;
  const [folded, setFolded] = React.useState(root.resolved && !wanted);
  if (folded) {
    return (
      <div className="flex flex-wrap items-center gap-2 rounded-control border border-line bg-surface px-3 py-2 text-[12.5px] text-ink" data-thread={root.id}>
        <KeylineIcon icon={CircleCheck} size={15} strokeWidth={1.5} color="currentColor" className="text-ok" aria-hidden="true" />
        {root.resolved_by !== null ? t("git.review.resolvedBy", { name: root.resolved_by.login }) : t("git.review.resolved")}
        <Button variant="link" size="xs" className="ml-auto" onClick={() => setFolded(false)}>
          {t("git.review.show")}
        </Button>
      </div>
    );
  }
  return (
    <div className="flex flex-col gap-3 rounded-control border border-line bg-surface px-3 py-3" data-thread={root.id}>
      <LineWords comment={root} review={review} />
      {thread.replies.map((r) => (
        <LineWords key={r.id} comment={r} review={review} tone="reply" />
      ))}
      {replying ? (
        <form
          className="flex flex-col gap-2 border-t border-line pt-3"
          onSubmit={(e) => {
            e.preventDefault();
            if (text.trim() === "" || busy) return;
            setBusy(true);
            review.reply(root.id, text.trim()).then(
              () => {
                setText("");
                setReplying(false);
                setBusy(false);
              },
              () => setBusy(false),
            );
          }}
        >
          <Textarea rows={3} value={text} onChange={(e) => setText(e.target.value)} aria-label={t("git.review.reply")} autoFocus />
          <div className="flex justify-end gap-2">
            <Button type="button" size="sm" variant="secondary" onClick={() => setReplying(false)}>
              {t("git.cancel")}
            </Button>
            <Button type="submit" size="sm" disabled={text.trim() === "" || busy}>
              {t("git.review.reply")}
            </Button>
          </div>
        </form>
      ) : (
        review.canComment && (
          <div className="flex flex-wrap items-center gap-2 border-t border-line pt-2.5">
            <Button size="xs" variant="secondary" onClick={() => setReplying(true)}>
              {t("git.review.reply")}
            </Button>
            <Button
              size="xs"
              variant="ghost"
              onClick={() => {
                void review.resolve(root.id, !root.resolved).then(() => setFolded(!root.resolved));
              }}
            >
              {t(root.resolved ? "git.review.unresolve" : "git.review.resolve")}
            </Button>
          </div>
        )
      )}
    </div>
  );
}
