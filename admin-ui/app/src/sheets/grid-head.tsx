/* The letters over the grid. A column nobody has named shows its letter
 * alone; a named one adds the name, the kind and the menu. */

import { MoreVertical } from "@keyline-icons/react";
import * as React from "react";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { columnLetter, isLettered, isStored } from "./columns";
import type { GridActions } from "./grid-actions";
import type { Field } from "./types";

/** How wide a column is. The classes say the same in `<col>`. */
export enum ColumnWidth {
  Lettered = 112,
  Named = 176,
  Mdx = 320,
}

const widthClasses: Record<ColumnWidth, string> = {
  [ColumnWidth.Lettered]: "w-28",
  [ColumnWidth.Named]: "w-44",
  [ColumnWidth.Mdx]: "w-80",
};

export function widthOfColumn(field: Field): ColumnWidth {
  if (field.kind === "mdx") return ColumnWidth.Mdx;
  return isLettered(field) ? ColumnWidth.Lettered : ColumnWidth.Named;
}

interface GridHeadProps {
  /** The columns that are drawn, from the left. */
  drawn: readonly Field[];
  frozenColumn: boolean;
  actions: GridActions;
}

export const GridColumns = React.memo(function GridColumns({ drawn }: { drawn: readonly Field[] }) {
  return (
    <colgroup>
      <col className="w-12" />
      {drawn.map((field) => <col key={field.position} className={widthClasses[widthOfColumn(field)]} />)}
    </colgroup>
  );
});

export const GridHead = React.memo(function GridHead({ drawn, frozenColumn, actions }: GridHeadProps) {
  const t = useT();
  return (
    <thead className="sticky top-0 z-20 bg-surface">
      <tr aria-rowindex={1}>
        <th scope="col" className="sticky left-0 z-30 h-10 border-r border-b border-line bg-sunk p-0" aria-label={t("sheets.sheets")} />
        {drawn.map((field) => (
          <ColumnHead key={field.position} field={field} frozen={frozenColumn && field.position === 0} actions={actions} />
        ))}
      </tr>
    </thead>
  );
});

const ColumnHead = React.memo(function ColumnHead({ field, frozen, actions }: { field: Field; frozen: boolean; actions: GridActions }) {
  const t = useT();
  const sortable = isStored(field) && field.kind !== "formula" && field.kind !== "mdx";
  return (
    <th
      scope="col"
      aria-colindex={field.position + 2}
      className={cn("group h-10 border-r border-b border-line bg-sunk px-2 py-0 text-left font-medium", frozen && "sticky left-12 z-30")}
    >
      <div className="flex items-center gap-1">
        <div className="min-w-0 flex-1">
          <span className="block text-[11px] leading-tight">{columnLetter(field.position)}</span>
          {!isLettered(field) && (
            <span className="block truncate text-[12px] leading-tight">{field.name} <span className="font-normal">({field.kind})</span></span>
          )}
        </div>
        <DropdownMenu>
          <DropdownMenuTrigger
            render={
              <Button
                variant="ghost"
                size="icon-sm"
                className={cn("size-6 shrink-0", !isStored(field) && "opacity-0 group-hover:opacity-100 focus-visible:opacity-100 data-[popup-open]:opacity-100")}
                aria-label={`${field.name} ${t("sheets.menu")}`}
                onMouseDown={(event) => event.preventDefault()}
              />
            }
          >
            <KeylineIcon icon={MoreVertical} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          </DropdownMenuTrigger>
          <DropdownMenuContent align="start">
            <DropdownMenuItem onClick={() => actions.rename(field)}>{t("sheets.renameColumn")}</DropdownMenuItem>
            <DropdownMenuItem onClick={() => actions.sort("asc")} disabled={!sortable}>{t("sheets.sortAsc")}</DropdownMenuItem>
            <DropdownMenuItem onClick={() => actions.sort("desc")} disabled={!sortable}>{t("sheets.sortDesc")}</DropdownMenuItem>
            <DropdownMenuSeparator />
            <DropdownMenuItem onClick={() => actions.remove(field)} disabled={!isStored(field)}>{t("sheets.deleteColumn")}</DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
    </th>
  );
});
