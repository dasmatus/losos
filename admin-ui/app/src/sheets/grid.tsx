/* The grid of a sheet. It draws only the cells in view, with boxes to write
 * in around the chosen cell and plain text further away, so a sheet costs the
 * same however long and wide it is. The scrolling is in viewport.ts. */

import * as React from "react";
import type { Helper } from "@/components/editor/helper";
import { Axis } from "./axis";
import type { GridActions } from "./grid-actions";
import { ColumnWidth, GridColumns, GridHead, widthOfColumn } from "./grid-head";
import { GridRow } from "./grid-row";
import type { Merges } from "./merges";
import type { Rows } from "./rows";
import { TallRows } from "./tall-rows";
import type { CellRef, Field } from "./types";
import { Frame, useViewport } from "./viewport";

enum Close {
  /** Rows above and below the chosen cell with boxes to write in. */
  Rows = 4,
}

/** The chosen range: row numbers and column places, both ends included. */
export interface Range {
  top: number;
  bottom: number;
  left: number;
  right: number;
}

export interface GridHandle {
  /** Scrolls a cell into view and gives it the keyboard; with `edit`, the
   *  box in it. */
  focus: (ref: CellRef, edit: boolean) => void;
}

interface GridProps extends Pick<React.ComponentProps<"div">, "onKeyDown" | "onCopy" | "onCut" | "onPaste"> {
  handle: React.Ref<GridHandle>;
  fields: readonly Field[];
  rows: Rows;
  merges: Merges;
  chosen: CellRef | null;
  range: Range;
  drafts: Readonly<Record<string, string>>;
  mdx: { row: number; field: string; source: string } | null;
  frozenRow: boolean;
  frozenColumn: boolean;
  helper: Helper;
  actions: GridActions;
}

const noDrafts: Readonly<Record<string, string>> = {};

export function Grid(props: GridProps) {
  const { handle, fields, rows, merges, chosen, range, drafts, mdx, frozenRow, frozenColumn, helper, actions, ...keys } = props;
  const [tall, setTall] = React.useState(() => new TallRows());
  const rowAxis = React.useMemo(() => new Axis(rows.count, Frame.Row, tall.heights(rows, Frame.Row)), [rows, tall]);
  const columnAxis = React.useMemo(() => new Axis(fields.length, ColumnWidth.Lettered, new Map(fields.map((field) => [field.position, widthOfColumn(field)]))), [fields]);
  const chosenRow = chosen === null ? -1 : rows.index(chosen.row);
  const chosenColumn = chosen === null ? -1 : fields.findIndex((field) => field.id === chosen.fieldId);

  const view = useViewport({ rowAxis, columnAxis, rows, merges, frozenRow, frozenColumn, chosenRow, chosenColumn }, actions.further);
  // The same list while the columns in view are the same.
  const places = view.columns.join();
  const drawn = React.useMemo(() => places.split(",").flatMap((place) => fields[Number(place)] ?? []), [places, fields]);

  /** Rows with MDX get their height before they are painted. */
  const measure = () => {
    const next = tall.measured(view.frame.current!);
    if (next === tall) return;
    view.settle(rowAxis, new Axis(rows.count, Frame.Row, next.heights(rows, Frame.Row)));
    setTall(next);
  };
  React.useLayoutEffect(measure);
  // A cell of MDX drawn by itself, once the renderer is here, is measured too.
  const [, again] = React.useReducer((times: number) => times + 1, 0);

  React.useImperativeHandle(handle, () => ({
    focus: ({ row, fieldId }, edit) => {
      view.reveal(rows.index(row), fields.findIndex((field) => field.id === fieldId));
      const cell = view.frame.current!.querySelector<HTMLElement>(`[data-cell="${row}:${fieldId}"]`);
      const box = edit ? cell?.querySelector<HTMLElement>(":is(input, textarea, [data-code-line])") : null;
      (box ?? cell ?? view.outer.current!).focus({ preventScroll: true });
      if (box instanceof HTMLInputElement) box.setSelectionRange(box.value.length, box.value.length);
    },
  }));

  const drafted = new Set(Object.keys(drafts).map((key) => Number(key.slice(0, key.indexOf(":")))));
  return (
    <div
      ref={view.outer}
      className="min-h-0 flex-1 overflow-auto bg-surface outline-none"
      data-testid="sheets-grid"
      tabIndex={0}
      onScroll={view.onScroll}
      {...keys}
    >
      <div ref={view.sizer} className="h-(--rows) min-h-full w-(--columns) min-w-full">
        <div ref={view.frame} className="sticky top-0 left-0 h-(--high) w-(--wide) overflow-hidden" onScroll={view.onFrameScroll}>
          <table
            className="w-(--drawn) table-fixed border-separate border-spacing-0 text-[13px]"
            aria-rowcount={rows.count + 1}
            aria-colcount={fields.length + 1}
          >
            <GridColumns drawn={drawn} />
            <GridHead drawn={drawn} frozenColumn={frozenColumn} actions={actions} />
            <tbody>
              {view.rows.map((index) => {
                const row = rows.number(index);
                const ranged = row >= range.top && row <= range.bottom;
                const near = chosenRow >= 0 && Math.abs(index - chosenRow) <= Close.Rows;
                return (
                  <GridRow
                    key={row}
                    row={row}
                    index={index}
                    data={rows.stored(row)}
                    drawn={drawn}
                    height={rowAxis.sizeOf(index)}
                    merges={rows.filtered || merges.none ? null : merges}
                    near={near ? chosenColumn : -1}
                    chosen={index === chosenRow}
                    from={ranged ? range.left : -1}
                    to={ranged ? range.right : -1}
                    drafts={drafted.has(row) ? drafts : noDrafts}
                    source={mdx?.row === row ? mdx.source : undefined}
                    sourceField={mdx?.row === row ? mdx.field : undefined}
                    frozenRow={frozenRow && index === 0}
                    frozenColumn={frozenColumn}
                    helper={helper}
                    actions={actions}
                    onDrawn={again}
                  />
                );
              })}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
