import * as React from "react";
import { KbdGroup } from "@/components/ui/kbd";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import type { PaletteRow } from "./row";

/** The one line under a row's title: its snippet, else its detail. */
function Under({ row }: { row: PaletteRow }) {
  if (row.snippet !== undefined) {
    return (
      <span className="block truncate text-[12px] leading-tight text-muted">
        {row.snippet.map((run, index) =>
          index % 2 === 1 ? (
            <mark key={index} className="bg-transparent font-semibold text-ink">
              {run}
            </mark>
          ) : (
            <React.Fragment key={index}>{run}</React.Fragment>
          ),
        )}
      </span>
    );
  }
  if (row.detail === undefined || row.detail === null || row.detail.length === 0) return null;
  return <span className="block truncate text-[12px] leading-tight text-muted">{row.detail}</span>;
}

/** A row of the palette. */
export function PaletteOption({
  id,
  row,
  selected,
  menu,
  onHover,
  onChoose,
}: {
  id: string;
  row: PaletteRow;
  selected: boolean;
  /** Gives the row its right-click menu. */
  menu?: React.Ref<HTMLDivElement>;
  onHover: () => void;
  onChoose: (newTab: boolean) => void;
}) {
  return (
    <div
      ref={menu}
      id={id}
      role="option"
      aria-selected={selected}
      data-group={row.group}
      // The input keeps focus; a press here must not take it away first.
      onMouseDown={(event) => event.preventDefault()}
      onMouseMove={selected ? undefined : onHover}
      onClick={(event) => onChoose(event.ctrlKey || event.metaKey)}
      className={cn(
        "flex cursor-default items-center gap-3 rounded-control px-2.5 py-2",
        selected ? "bg-accent-wash text-ink" : "text-ink",
      )}
    >
      <span
        className={cn(
          "flex size-7 shrink-0 items-center justify-center rounded-control border border-line bg-sunk",
          selected ? "text-accent" : "text-muted",
        )}
      >
        <KeylineIcon icon={row.icon} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </span>
      <span className="min-w-0 flex-1">
        <span className="flex min-w-0 items-baseline gap-2">
          <span className="truncate text-[13.5px] leading-tight font-medium">{row.title}</span>
          {row.location !== undefined && (
            <span className="min-w-0 shrink truncate text-[12px] leading-tight text-faint">{row.location}</span>
          )}
        </span>
        <Under row={row} />
      </span>
      {row.keys !== undefined && <KbdGroup keys={row.keys} className="shrink-0" />}
    </div>
  );
}
