import * as React from "react";
import { PaletteOption } from "./option";
import type { PaletteRow, RowGroup } from "./row";

/** The DOM id of a row's option, which the input's aria-activedescendant names. */
export function optionId(listId: string, row: PaletteRow): string {
  return `${listId}-${row.id}`;
}

/** One heading of the palette, its rows and its note. */
export function PaletteGroup<Row extends PaletteRow>({
  listId,
  group,
  active,
  menu,
  onHover,
  onChoose,
}: {
  listId: string;
  group: RowGroup<Row>;
  active: Row | null;
  menu?: (row: Row) => React.Ref<HTMLDivElement>;
  onHover: (id: string) => void;
  onChoose: (row: Row, newTab: boolean) => void;
}) {
  return (
    <div role="group" aria-labelledby={`${listId}-g-${group.id}`} className="pb-1">
      <div
        id={`${listId}-g-${group.id}`}
        role="presentation"
        className="px-2.5 pt-2 pb-1 text-[11.5px] font-medium tracking-wide text-faint"
      >
        {group.title}
      </div>
      {group.items.map((row) => (
        <PaletteOption
          key={row.id}
          id={optionId(listId, row)}
          row={row}
          selected={row === active}
          menu={menu?.(row)}
          onHover={() => onHover(row.id)}
          onChoose={(newTab) => onChoose(row, newTab)}
        />
      ))}
      {group.note !== null && (
        <p role="presentation" className="px-2.5 py-1.5 text-[12.5px] leading-snug text-muted">
          {group.note.text}
        </p>
      )}
    </div>
  );
}
