import * as React from "react";
import type { Side } from "../api";
import { cn } from "@/lib/utils";
import { CommentButton, LineText, rowTone } from "./line";
import { anchor, anchorKey, pairRows, type Pair } from "./rows";
import { hasTalk, LineTalk, type TableProps } from "./talk";

/** Where a comment on this half of a pair lands: an unchanged line's is on
 *  the new side alone. */
function anchorOn(side: Side, { rows }: TableProps, pair: Pair) {
  const row = rows[(side === "old" ? pair.left : pair.right) ?? -1];
  const at = row === undefined ? null : anchor(row);
  return at?.side === side ? at : null;
}

/* The old lines on the left, the new ones on the right, long ones wrapped. */
export function SplitTable(props: TableProps) {
  const pairs = React.useMemo(() => pairRows(props.rows), [props.rows]);
  return (
    <>
      <colgroup>
        <col className="w-12" />
        <col />
        <col className="w-12" />
        <col />
      </colgroup>
      <tbody>
        {pairs.map((pair, i) => (
          <SplitRow key={i} pair={pair} table={props} />
        ))}
      </tbody>
    </>
  );
}

function SplitRow({ pair, table }: { pair: Pair; table: TableProps }) {
  const only = table.rows[pair.left ?? -1];
  if (only?.kind === "hunk" || only?.kind === "note") {
    return (
      <tr className={rowTone(only.kind)} data-split-row={only.kind}>
        <td colSpan={4} className="px-4 wrap-anywhere whitespace-pre-wrap text-ink">
          {only.text}
        </td>
      </tr>
    );
  }
  const old = anchorOn("old", table, pair);
  const next = anchorOn("new", table, pair);
  const talkOld = hasTalk(table, old);
  const talkNew = hasTalk(table, next);
  return (
    <>
      <tr data-split-row="">
        <Half side="old" place={pair.left} table={table} at={old} />
        <Half side="new" place={pair.right} table={table} at={next} />
      </tr>
      {(talkOld || talkNew) && (
        <tr>
          <td colSpan={2} className="border-y border-line bg-ground px-3 py-3 align-top">
            {talkOld && <LineTalk {...table} at={old} />}
          </td>
          <td colSpan={2} className="border-y border-l border-line bg-ground px-3 py-3 align-top">
            {talkNew && <LineTalk {...table} at={next} />}
          </td>
        </tr>
      )}
    </>
  );
}

type HalfProps = { side: Side; place: number | null; table: TableProps; at: ReturnType<typeof anchorOn> };

function Half({ side, place, table, at }: HalfProps) {
  const row = place === null ? undefined : table.rows[place];
  const edge = side === "new" && "border-l border-line";
  if (row === undefined) return <td colSpan={2} className={cn("bg-sunk/60", edge)} data-side={side} />;
  const tone = rowTone(row.kind);
  const pieces = table.pieces[place ?? -1] ?? [];
  return (
    <>
      <td className={cn("px-2 text-right align-top text-ink select-none", tone, edge)}>{side === "old" ? row.old : row.new}</td>
      <td className={cn("group relative pr-2 pl-6 align-top wrap-anywhere whitespace-pre-wrap text-ink", tone)} data-side={side} data-row={row.kind}>
        {at !== null && table.review?.canComment === true && (
          <CommentButton row={row} onClick={() => table.setComposing(anchorKey(at))} />
        )}
        <LineText row={row} pieces={side === "new" ? pieces : pieces.filter(({ hint }) => hint !== true)} />
      </td>
    </>
  );
}
