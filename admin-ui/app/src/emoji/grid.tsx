/* The picker's grid: sections of emoji under their headings, eight to a
 * row. One cell at a time takes Tab; the arrow keys walk the rows (Up and
 * Down keep the column across a heading), Home and End jump to the ends,
 * and Enter or Space picks. Up from the first row hands focus back to the
 * search field. */

import * as React from "react";
import { cn } from "@/lib/utils";

export interface Cell {
  emoji: string;
  name: string;
}

export interface Section {
  id: string;
  label: string;
  cells: Cell[];
}

enum Layout {
  Columns = 8,
}

/** Each row as the flat indexes of its cells, rows breaking at a heading. */
function rowsOf(sections: readonly Section[]): number[][] {
  const rows: number[][] = [];
  let index = 0;
  for (const section of sections) {
    for (let start = 0; start < section.cells.length; start += Layout.Columns) {
      const count = Math.min(Layout.Columns, section.cells.length - start);
      rows.push(Array.from({ length: count }, (_, offset) => index + offset));
      index += count;
    }
  }
  return rows;
}

/** Where an arrow key goes from `at`, or null to leave the grid upwards. */
function moveFrom(rows: number[][], at: number, key: string): number | null | undefined {
  const row = rows.findIndex((cells) => cells.includes(at));
  const column = rows[row]?.indexOf(at) ?? 0;
  const last = rows.at(-1)?.at(-1) ?? 0;
  const pick = (target: number[] | undefined): number | undefined => target?.[Math.min(column, target.length - 1)];
  switch (key) {
    case "ArrowRight":
      return Math.min(at + 1, last);
    case "ArrowLeft":
      return Math.max(at - 1, 0);
    case "ArrowDown":
      return pick(rows[row + 1]) ?? at;
    case "ArrowUp":
      return row === 0 ? null : pick(rows[row - 1]);
    case "Home":
      return 0;
    case "End":
      return last;
    default:
      return undefined;
  }
}

export interface GridHandle {
  focusFirst(): void;
}

export interface GridProps {
  sections: readonly Section[];
  label: string;
  onPick: (emoji: string) => void;
  onShow: (cell: Cell | null) => void;
  onLeave: () => void;
  onScroll: (top: number) => void;
}

export const EmojiGrid = React.forwardRef<GridHandle, GridProps>(function EmojiGrid({ sections, label, onPick, onShow, onLeave, onScroll }, ref) {
  const [active, setActive] = React.useState(0);
  const root = React.useRef<HTMLDivElement>(null);
  const rows = React.useMemo(() => rowsOf(sections), [sections]);
  React.useEffect(() => setActive(0), [sections]);
  const focus = (index: number): void => {
    setActive(index);
    root.current?.querySelector<HTMLButtonElement>(`[data-index="${index}"]`)?.focus();
  };
  React.useImperativeHandle(ref, () => ({ focusFirst: () => focus(0) }));
  let index = -1;
  return (
    <div
      ref={root}
      role="group"
      aria-label={label}
      data-slot="emoji-grid"
      className="h-64 overflow-y-auto overscroll-contain px-2 pb-2"
      onScroll={(event) => onScroll(event.currentTarget.scrollTop)}
      onKeyDown={(event) => {
        const next = moveFrom(rows, active, event.key);
        if (next === undefined) return;
        event.preventDefault();
        if (next === null) onLeave();
        else focus(next);
      }}
    >
      {sections.map((section) => (
        <section key={section.id} data-section={section.id} aria-label={section.label}>
          <h3 className="sticky top-0 z-10 bg-surface py-1.5 text-[12px] font-medium text-ink">{section.label}</h3>
          <div className="grid grid-cols-8">
            {section.cells.map((cell) => {
              index += 1;
              const at = index;
              return (
                <button
                  key={`${section.id}-${cell.emoji}`}
                  type="button"
                  data-index={at}
                  tabIndex={at === active ? 0 : -1}
                  aria-label={cell.name}
                  className={cn(
                    "grid size-9 place-items-center rounded-control text-[22px] leading-none outline-none",
                    "hover:bg-sunk focus-visible:bg-accent-wash focus-visible:ring-2 focus-visible:ring-accent/35",
                  )}
                  onClick={() => onPick(cell.emoji)}
                  onFocus={() => {
                    setActive(at);
                    onShow(cell);
                  }}
                  onPointerEnter={() => onShow(cell)}
                >
                  {cell.emoji}
                </button>
              );
            })}
          </div>
        </section>
      ))}
    </div>
  );
});
