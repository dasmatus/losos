/* Comments on a document's text: each is a `comment` mark over the words
 * it is about (mdx/schema.ts), carrying what was said, who said it and
 * when. The pane beside the page lists them; a click goes to the words and
 * Resolve takes the mark off, so the file keeps only open comments. */

import type { Mark, Node as PMNode } from "prosemirror-model";
import { TextSelection, type EditorState } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import { Button } from "@/components/ui/button";
import { RowButton } from "@/components/ui/row-button";
import { intlTag } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { schema } from "@/mdx/schema";
import { STEP } from "./sync";

export interface Comment {
  from: number;
  to: number;
  mark: Mark;
  id: string | null;
  text: string;
  author: string | null;
  date: string | null;
  quote: string;
}

type Range = { from: number; to: number };

/** Every comment in reading order; a mark split across nodes is one. */
export function commentsOf(state: EditorState): Comment[] {
  const out: Comment[] = [];
  const type = schema.marks["comment"]!;
  let last: Comment | null = null;
  state.doc.descendants((node, pos) => {
    if (!node.isInline) return true;
    const mark = type.isInSet(node.marks);
    if (mark === undefined) return false;
    if (last !== null && last.mark === mark && last.to === pos) {
      last.quote += node.textContent;
      last.to = pos + node.nodeSize;
      return false;
    }
    last = {
      from: pos,
      to: pos + node.nodeSize,
      mark,
      id: (mark.attrs["id"] as string | null) ?? null,
      text: String(mark.attrs["text"]),
      author: (mark.attrs["author"] as string | null) ?? null,
      date: (mark.attrs["date"] as string | null) ?? null,
      quote: node.textContent,
    };
    out.push(last);
    return false;
  });
  return out;
}

/** The page positions of a mark with this id, so a chat link can find the
 *  sentence even after other text has been edited around it. */
export function commentRange(doc: PMNode, id: string): Range | null {
  let from: number | null = null;
  let to: number | null = null;
  const type = schema.marks["comment"]!;
  doc.descendants((node, pos) => {
    const mark = type.isInSet(node.marks);
    if (mark === undefined || mark.attrs["id"] !== id) return true;
    if (from === null) from = pos;
    to = pos + node.nodeSize;
    return false;
  });
  return from === null || to === null ? null : { from, to };
}

/** Where `quote` is now, nearest the selection it came from. A comment is
 *  posted before its mark is applied, so another edit can land in between. */
export function quoteRange(doc: PMNode, quote: string, near: number): Range | null {
  let best: Range | null = null;
  doc.descendants((node, pos) => {
    if (!node.isText) return true;
    const at = (node.text ?? "").indexOf(quote);
    if (at < 0) return false;
    const found = { from: pos + at, to: pos + at + quote.length };
    if (best === null || Math.abs(found.from - near) < Math.abs(best.from - near)) best = found;
    return false;
  });
  return best;
}

export function CommentsPane({ view, comments, readOnly }: { view: EditorView | null; comments: readonly Comment[]; readOnly: boolean }) {
  const t = useT();
  const when = new Intl.DateTimeFormat(intlTag(), { dateStyle: "medium" });
  const go = (c: Comment) => {
    if (view === null) return;
    view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, c.from + 1)).scrollIntoView());
    view.focus();
  };
  const resolve = (c: Comment) => {
    if (view === null) return;
    view.dispatch(view.state.tr.removeMark(c.from, c.to, c.mark).setMeta(STEP, true));
    view.focus();
  };
  return (
    <aside className="paper-chrome-bar w-64 shrink-0 overflow-y-auto border-l border-hair bg-surface p-3 max-lg:hidden" data-testid="paper-comments">
      <h2 className="mb-2 text-[13px] font-medium">{t("paper.comments")}</h2>
      <ul className="flex flex-col gap-2">
        {comments.map((c, i) => (
          <li key={c.id ?? `${c.from}-${i}`} className="rounded-control border border-line text-[13px]" data-comment={c.id ?? undefined}>
            <RowButton className="block p-2" onClick={() => go(c)}>
              <span className="block text-[11px] text-muted">
                {c.author ?? ""}
                {c.date !== null ? ` · ${when.format(new Date(c.date))}` : ""}
              </span>
              <span className="block break-words">{c.text}</span>
              <span className="mt-1 block truncate text-[12px] text-faint">“{c.quote}”</span>
            </RowButton>
            {!readOnly && (
              <div className="flex justify-end px-1 pb-1">
                <Button variant="ghost" size="xs" data-action="resolveComment" onClick={() => resolve(c)}>
                  {t("paper.comment.resolve")}
                </Button>
              </div>
            )}
          </li>
        ))}
      </ul>
    </aside>
  );
}
