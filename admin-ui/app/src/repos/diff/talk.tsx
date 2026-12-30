import type { Side } from "../api";
import { LineComposer, PendingComment } from "./composer";
import type { Piece } from "./colours";
import { anchorKey, type Row } from "./rows";
import { ThreadView } from "./thread-view";
import type { ReviewHooks, Said } from "./threads";

/** What the unified and the split table are both given. */
export interface TableProps {
  path: string;
  rows: readonly Row[];
  /** The rows' text in colour, in the same order. */
  pieces: readonly (readonly Piece[])[];
  review: ReviewHooks | undefined;
  /** The threads and waiting comments by the line they are on. */
  said: ReadonlyMap<string, Said>;
  /** The line a comment is being written on (`anchorKey`), or null. */
  composing: string | null;
  setComposing: (key: string | null) => void;
}

type At = { side: Side; line: number };

/** Whether there is anything to show under a line. */
export function hasTalk({ said, composing, review }: TableProps, at: At | null): at is At {
  if (at === null || review === undefined) return false;
  return said.has(anchorKey(at)) || composing === anchorKey(at);
}

/* Everything under one line: its threads, the comments waiting to be sent
 * with the review, and the box to write one. */
export function LineTalk({ at, path, review, said, composing, setComposing }: TableProps & { at: At }) {
  const key = anchorKey(at);
  const here = said.get(key);
  if (review === undefined) return null;
  const close = () => setComposing(null);
  return (
    <div className="flex max-w-3xl flex-col gap-3 font-sans whitespace-normal">
      {here?.threads.map((thread) => (
        <ThreadView key={thread.root.id} thread={thread} review={review} />
      ))}
      {here?.pending.map(({ comment, index }) => (
        <PendingComment key={index} comment={comment} onDrop={() => review.dropPending(index)} />
      ))}
      {composing === key && (
        <LineComposer
          onCancel={close}
          onAdd={(body) => {
            review.addPending({ path, side: at.side, line: at.line, body });
            close();
          }}
          onNow={async (body) => {
            await review.commentNow({ path, side: at.side, line: at.line, body });
            close();
          }}
        />
      )}
    </div>
  );
}
