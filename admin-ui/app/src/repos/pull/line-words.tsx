import * as React from "react";
import { useLocation } from "react-router-dom";
import { useLocale, useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { LineComment } from "../api";
import { commentHash, type ReviewHooks } from "../diff/threads";
import { when, whenFull } from "../format";
import { Markdown } from "../markdown";
import { Person } from "../parts";
import { EditedMark, WordsEditor, WordsMenu } from "./words";

/** One comment of a thread under a line: who, when, and the words. Its date
 *  is its address: opening it scrolls here. */
export function LineWords({ comment, review, tone }: { comment: LineComment; review: ReviewHooks; tone?: "reply" }) {
  useLocale(); // the dates are written in it
  const t = useT();
  const [editing, setEditing] = React.useState(false);
  const actions = review.words?.(comment) ?? {};
  const { user } = comment;
  const place = React.useRef<HTMLDivElement>(null);
  const id = commentHash(comment.id);
  const wanted = useLocation().hash === `#${id}`;
  React.useEffect(() => {
    if (wanted) place.current?.scrollIntoView({ block: "center" });
  }, [wanted]);
  return (
    <div ref={place} id={id} className={cn("flex flex-col gap-1.5", tone === "reply" && "border-t border-line pt-3")} data-line-comment={comment.id}>
      <div className="flex min-h-6 flex-wrap items-center gap-2 text-[12.5px] text-ink">
        <Person login={user.login} {...(user.full_name != null ? { name: user.full_name } : {})} bot={user.is_bot === true} />
        <a href={`#${id}`} title={whenFull(comment.created_at)} className={cn("hover:underline", wanted && "font-medium text-accent")}>
          {when(comment.created_at)}
        </a>
        {comment.edited_at != null && <EditedMark at={comment.edited_at} />}
        {!editing && <WordsMenu actions={actions} onEdit={() => setEditing(true)} />}
      </div>
      {editing && actions.edit !== undefined ? (
        <WordsEditor body={comment.body} label={t("git.pull.comment")} save={actions.edit} onClose={() => setEditing(false)} />
      ) : (
        <Markdown source={comment.body} className="text-[13.5px]" />
      )}
    </div>
  );
}
