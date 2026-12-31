/* One row of the grid, with the drawn columns in it. */

import * as React from "react";
import type { Helper } from "@/components/editor/helper";
import { cn, setCssVar } from "@/lib/utils";
import type { GridActions } from "./grid-actions";
import { GridCell } from "./grid-cell";
import type { Merges } from "./merges";
import type { Field, GridRow as RowData } from "./types";

enum Close {
  /** Columns on each side of the chosen cell with boxes to write in. */
  Columns = 2,
}

export interface GridRowProps {
  row: number;
  /** Its place in the grid. */
  index: number;
  data: RowData | undefined;
  drawn: readonly Field[];
  height: number;
  merges: Merges | null;
  /** The chosen cell's column, if the row is close to it; else -1. */
  near: number;
  chosen: boolean;
  /** The first and the last column of the range in this row; -1 is none. */
  from: number;
  to: number;
  drafts: Readonly<Record<string, string>>;
  source: string | undefined;
  sourceField: string | undefined;
  frozenRow: boolean;
  frozenColumn: boolean;
  helper: Helper;
  actions: GridActions;
  onDrawn: () => void;
}

export const GridRow = React.memo(function GridRow(props: GridRowProps) {
  const { row, index, data, drawn, height, merges, near, chosen, from, to, drafts, frozenRow, frozenColumn, actions, helper, onDrawn } = props;
  const line = React.useRef<HTMLTableRowElement>(null);
  React.useLayoutEffect(() => setCssVar(line.current, "--row", `${height}px`), [height]);
  return (
    <tr ref={line} className="h-(--row)" aria-rowindex={index + 2}>
      <th
        scope="row"
        className={cn(
          "sticky left-0 z-10 border-r border-b border-hair bg-sunk p-0 text-center text-[11px] font-normal text-ink tabular-nums",
          frozenRow && "top-10 z-[16]",
        )}
      >
        {row}
      </th>
      {drawn.map((field) => {
        const merge = merges?.at(row, field.position);
        if (merge !== undefined && (merge.row !== row || merge.column !== field.position)) return null;
        const column = field.position;
        return (
          <GridCell
            key={column}
            field={field}
            row={row}
            data={data?.cells[field.column]}
            near={near >= 0 && Math.abs(column - near) <= Close.Columns}
            chosen={chosen && column === near}
            ranged={from >= 0 && column >= from && column <= to}
            draft={drafts[`${row}:${field.id}`]}
            source={props.sourceField === field.id ? props.source : undefined}
            frozenRow={frozenRow}
            frozenColumn={frozenColumn && column === 0}
            rows={merge?.rows ?? 1}
            columns={merge?.columns ?? 1}
            helper={helper}
            actions={actions}
            onDrawn={onDrawn}
          />
        );
      })}
    </tr>
  );
});
