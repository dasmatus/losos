/* Which part of the sheet is drawn, and where it stands.
 *
 * The scrolled box holds one frame that stays in view, and the frame holds
 * only the cells of the part one looks at. The browser may move the box long
 * before the page hears of it, but it never moves the frame. So the cells and
 * their new place are drawn in one step, and a hard scroll shows the old part
 * or the new one, whole, and never a gap that cells jump into. */

import * as React from "react";
import { flushSync } from "react-dom";
import { setCssVar } from "@/lib/utils";
import { type Axis, drawn } from "./axis";
import type { Merges } from "./merges";
import type { Rows } from "./rows";

export enum Frame {
  Head = 40,
  Side = 48,
  Row = 36,
}

/** The window is moved by whole blocks of rows and columns. */
enum Block {
  Rows = 4,
  Columns = 2,
}

enum Near {
  /** Empty rows are added when this few are left. */
  End = 20,
}

export interface Layout {
  rowAxis: Axis;
  columnAxis: Axis;
  rows: Rows;
  merges: Merges;
  frozenRow: boolean;
  frozenColumn: boolean;
  /** The chosen cell stays drawn, or the cursor would be lost. */
  chosenRow: number;
  chosenColumn: number;
}

interface View {
  top: number;
  left: number;
  width: number;
  height: number;
}

interface Window {
  rows: [number, number];
  columns: [number, number];
}

const same = (a: Window, b: Window) =>
  a.rows[0] === b.rows[0] && a.rows[1] === b.rows[1] && a.columns[0] === b.columns[0] && a.columns[1] === b.columns[1];

function windowOf(view: View, layout: Layout): Window {
  return {
    rows: layout.rowAxis.span(view.top, view.height - Frame.Head, Block.Rows),
    columns: layout.columnAxis.span(view.left, view.width - Frame.Side, Block.Columns),
  };
}

/** Everything to draw: the window, what is frozen, the chosen cell, and all
 *  of each merged cell that reaches in. */
function partOf(window: Window, layout: Layout): { rows: number[]; columns: number[] } {
  const rows = new Set(layout.rowAxis.count > 0 && layout.chosenRow >= 0 ? [layout.chosenRow] : []);
  const columns = new Set(layout.chosenColumn >= 0 ? [layout.chosenColumn] : []);
  if (layout.frozenRow && layout.rowAxis.count > 0) rows.add(0);
  if (layout.frozenColumn) columns.add(0);
  if (!layout.rows.filtered) {
    const numbers: [number, number] = [window.rows[0] + 1, window.rows[1] + 1];
    for (const merge of layout.merges.within(numbers, window.columns)) {
      for (let row = 0; row < merge.rows; row++) rows.add(merge.row - 1 + row);
      for (let column = 0; column < merge.columns; column++) columns.add(merge.column + column);
    }
  }
  const inside = (count: number) => (index: number) => index < count;
  return {
    rows: drawn(window.rows, rows).filter(inside(layout.rowAxis.count)),
    columns: drawn(window.columns, columns).filter(inside(layout.columnAxis.count)),
  };
}

export interface Viewport {
  outer: React.RefObject<HTMLDivElement | null>;
  sizer: React.RefObject<HTMLDivElement | null>;
  frame: React.RefObject<HTMLDivElement | null>;
  rows: number[];
  columns: number[];
  onScroll: () => void;
  /** The browser moved the frame by itself, to a box with the cursor. */
  onFrameScroll: () => void;
  /** Scrolls so that a cell is in view. */
  reveal: (row: number, column: number) => void;
  /** Keeps what is in view in its place while rows above change height. */
  settle: (before: Axis, after: Axis) => void;
}

export function useViewport(layout: Layout, onEnd: () => void): Viewport {
  const outer = React.useRef<HTMLDivElement>(null);
  const sizer = React.useRef<HTMLDivElement>(null);
  const frame = React.useRef<HTMLDivElement>(null);
  const [view, setView] = React.useState<View>({ top: 0, left: 0, width: 1280, height: 800 });
  /** Where the frame was put last. */
  const placed = React.useRef({ top: 0, left: 0 });
  /** What the rows above grew by, until the box is high enough to scroll. */
  const owed = React.useRef(0);

  const window = windowOf(view, layout);
  const part = partOf(window, layout);

  const read = (): View => {
    const box = outer.current!;
    return { top: box.scrollTop, left: box.scrollLeft, width: box.clientWidth, height: box.clientHeight };
  };

  /** Puts the drawn part where the box is scrolled to. */
  const place = () => {
    const box = outer.current!;
    const top = box.scrollTop - layout.rowAxis.skipped(window.rows[0], part.rows);
    const left = box.scrollLeft - layout.columnAxis.skipped(window.columns[0], part.columns);
    frame.current!.scrollTop = top;
    frame.current!.scrollLeft = left;
    placed.current = { top: frame.current!.scrollTop, left: frame.current!.scrollLeft };
  };

  React.useLayoutEffect(() => {
    const now = read();
    setCssVar(sizer.current, "--rows", `${layout.rowAxis.total + Frame.Head}px`);
    setCssVar(sizer.current, "--columns", `${layout.columnAxis.total + Frame.Side}px`);
    setCssVar(sizer.current, "--high", `${now.height}px`);
    setCssVar(sizer.current, "--wide", `${now.width}px`);
    setCssVar(sizer.current, "--drawn", `${part.columns.reduce((sum, index) => sum + layout.columnAxis.sizeOf(index), Frame.Side)}px`);
    if (owed.current !== 0) {
      outer.current!.scrollTop += owed.current;
      owed.current = 0;
    }
    // Drawn again before anything is painted.
    const after = read();
    if (!same(windowOf(after, layout), window)) setView(after);
    else place();
  });

  React.useEffect(() => {
    const watch = new ResizeObserver(() => setView(read()));
    watch.observe(outer.current!);
    return () => watch.disconnect();
  }, []);

  const follow = (draw: (then: () => void) => void) => {
    const next = read();
    if (same(windowOf(next, layout), window)) place();
    else draw(() => setView(next));
    if (!layout.rows.filtered && layout.rowAxis.count - window.rows[1] < Near.End) onEnd();
  };

  /** Within the very event, so the browser never paints the old part at the
   *  new place. */
  const onScroll = () => follow((then) => flushSync(then));

  const onFrameScroll = () => {
    const top = frame.current!.scrollTop - placed.current.top;
    const left = frame.current!.scrollLeft - placed.current.left;
    if (Math.abs(top) <= 1 && Math.abs(left) <= 1) return;
    outer.current!.scrollTop += top;
    outer.current!.scrollLeft += left;
    onScroll();
  };

  const reveal = (row: number, column: number) => {
    const box = outer.current!;
    const into = (axis: Axis, index: number, scrolled: number, length: number, frozen: boolean) => {
      const ahead = frozen && axis.count > 0 ? axis.sizeOf(0) : 0;
      if (index < 0 || (frozen && index === 0)) return scrolled;
      const start = axis.offset(index);
      if (start < scrolled + ahead) return start - ahead;
      return Math.max(scrolled, Math.min(start + axis.sizeOf(index) - length, start - ahead));
    };
    const top = into(layout.rowAxis, row, box.scrollTop, box.clientHeight - Frame.Head, layout.frozenRow);
    const left = into(layout.columnAxis, column, box.scrollLeft, box.clientWidth - Frame.Side, layout.frozenColumn);
    if (top === box.scrollTop && left === box.scrollLeft) return;
    box.scrollTop = top;
    box.scrollLeft = left;
    // Asked for while React draws, which then draws again before the paint.
    follow((then) => then());
  };

  const settle = (before: Axis, after: Axis) => {
    const first = before.at(outer.current!.scrollTop);
    owed.current += after.offset(first) - before.offset(first);
  };

  return { outer, sizer, frame, rows: part.rows, columns: part.columns, onScroll, onFrameScroll, reveal, settle };
}
