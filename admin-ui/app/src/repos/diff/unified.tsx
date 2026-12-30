import * as React from "react";
import { cn } from "@/lib/utils";
import { CommentButton, LineText, rowTone } from "./line";
import { anchor, anchorKey } from "./rows";
import { hasTalk, LineTalk, type TableProps } from "./talk";

/* The old and the new lines in one column, with both line numbers. */
export function UnifiedTable(props: TableProps) {
  const { rows, pieces, review, setComposing } = props;
  return (
    <tbody>
      {rows.map((row, i) => {
        const at = anchor(row);
        return (
          <React.Fragment key={i}>
            <tr className={cn("group", rowTone(row.kind))} data-row={row.kind}>
              <td className="w-0 px-2 text-right align-top text-ink select-none">{row.old ?? ""}</td>
              <td className="w-0 px-2 text-right align-top text-ink select-none">{row.new ?? ""}</td>
              <td className="relative pr-4 pl-6 whitespace-pre text-ink">
                {at !== null && review?.canComment === true && <CommentButton row={row} onClick={() => setComposing(anchorKey(at))} />}
                <LineText row={row} pieces={pieces[i] ?? []} />
              </td>
            </tr>
            {hasTalk(props, at) && (
              <tr>
                <td colSpan={3} className="border-y border-line bg-ground px-3 py-3">
                  <LineTalk {...props} at={at} />
                </td>
              </tr>
            )}
          </React.Fragment>
        );
      })}
    </tbody>
  );
}
