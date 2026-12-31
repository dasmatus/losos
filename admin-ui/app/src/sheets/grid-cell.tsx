/* One cell of the grid: its frame, what the mouse does to it, and the handle
 * that fills. Drawn again only when something of its own changes. */

import * as React from "react";
import { flushSync } from "react-dom";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { CellBox, type CellBoxProps } from "./cell-box";
import { styleClasses } from "./looks";
import type { CellRef } from "./types";

export interface GridCellProps extends CellBoxProps {
  ranged: boolean;
  frozenRow: boolean;
  frozenColumn: boolean;
  /** How many rows and columns a merged cell covers. */
  rows: number;
  columns: number;
}

export const GridCell = React.memo(function GridCell(props: GridCellProps) {
  const { field, row, data, near, chosen, ranged, frozenRow, frozenColumn, rows, columns, source, actions } = props;
  const ref: CellRef = { row, fieldId: field.id };
  const merged = rows > 1 || columns > 1;
  const frozen = frozenRow || frozenColumn;
  return (
    <td
      data-cell={`${row}:${field.id}`}
      data-merge={merged ? `${rows}x${columns}` : undefined}
      rowSpan={rows > 1 ? rows : undefined}
      colSpan={columns > 1 ? columns : undefined}
      aria-colindex={field.position + 2}
      tabIndex={-1}
      aria-selected={chosen}
      data-in-range={ranged && !chosen ? true : undefined}
      onClick={(event) => actions.click(ref, event.shiftKey)}
      onDoubleClick={() => actions.begin(ref)}
      onMouseDown={(event) => {
        if (near || field.kind === "mdx" || event.button !== 0) return actions.press(ref, event.shiftKey);
        // The box to write in is drawn within this very press.
        event.preventDefault();
        flushSync(() => actions.press(ref, event.shiftKey));
        event.currentTarget.querySelector("input")?.focus({ preventScroll: true });
      }}
      onMouseEnter={() => actions.enter(ref)}
      className={cn(
        "h-9 border-r border-b border-hair p-0 align-top outline-none focus-within:z-30",
        frozen && "sticky bg-surface",
        frozenColumn && "left-12 z-10",
        frozenRow && "top-10 z-[15]",
        frozenRow && frozenColumn && "z-[16]",
        chosen && "outline-solid outline-2 -outline-offset-2 outline-accent",
        chosen && !frozen && "relative z-10",
        ranged && !chosen && "bg-accent-wash",
        styleClasses(data?.style),
      )}
    >
      <CellBox {...props} />
      {data?.error !== undefined && <span data-tall={`${row}:${field.id}!`} className="block px-2 text-[11px] text-crit">{data.error}</span>}
      {chosen && source === undefined && <FillHandle onPress={() => actions.fill(ref)} />}
    </td>
  );
});

function FillHandle({ onPress }: { onPress: () => void }) {
  const t = useT();
  return (
    <button
      type="button"
      aria-label={t("sheets.fillHint")}
      data-action="fill-handle"
      title={t("sheets.fillHint")}
      className="absolute -right-1 -bottom-1 z-20 size-2 border border-accent bg-surface hover:bg-accent"
      onMouseDown={(event) => {
        event.preventDefault();
        event.stopPropagation();
        onPress();
      }}
      onClick={(event) => event.stopPropagation()}
    />
  );
}
