import * as React from "react";
import { Hint } from "@/components/hint";
import { KbdGroup } from "@/components/ui/kbd";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import type { PaletteRow } from "./row";

/** The line under a row's title: the text that matched. */
function Snippet({ runs }: { runs: readonly string[] }) {
  return (
    <span className="block truncate text-[12px] leading-tight text-ink">
      {runs.map((run, index) =>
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

/** The row's name, its detail in a tooltip and read out after it. */
function Title({ row }: { row: PaletteRow }) {
  const name = <span className="truncate text-[13.5px] leading-tight font-medium">{row.title}</span>;
  if (row.detail === undefined || row.detail === null || row.detail === "") return name;
  return (
    <>
      <Hint text={row.detail} focusable={false} silent>
        {name}
      </Hint>
      <span className="sr-only">{row.detail}</span>
    </>
  );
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
        "text-ink",
        selected && "bg-accent-wash",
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
          <Title row={row} />
          {row.location !== undefined && row.location !== "" && (
            <span className="min-w-0 shrink truncate text-[12px] leading-tight text-ink">{row.location}</span>
          )}
        </span>
        {row.snippet !== undefined && <Snippet runs={row.snippet} />}
      </span>
      {row.keys !== undefined && <KbdGroup keys={row.keys} className="shrink-0" />}
    </div>
  );
}
