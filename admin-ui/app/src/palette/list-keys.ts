import type * as React from "react";
import type { PaletteRow } from "./row";
import { closePalette } from "./store";

/** The keys of the palette's input: the arrows move the highlighted row,
 * Enter opens it, Escape closes the palette. */
export function useListKeys<Row extends PaletteRow>({
  options,
  active,
  setActiveId,
  onChoose,
}: {
  options: Row[];
  active: Row | null;
  setActiveId: (id: string | null) => void;
  onChoose: (row: Row, newTab: boolean) => void;
}): (event: React.KeyboardEvent<HTMLInputElement>) => void {
  const move = (by: number): void => {
    if (options.length === 0) return;
    const at = active === null ? -1 : options.indexOf(active);
    const next = options[(at + by + options.length) % options.length];
    if (next !== undefined) setActiveId(next.id);
  };

  return (event) => {
    switch (event.key) {
      case "ArrowDown":
        event.preventDefault();
        move(1);
        break;
      case "ArrowUp":
        event.preventDefault();
        move(-1);
        break;
      case "Home":
      case "End":
        if (!event.ctrlKey) return;
        event.preventDefault();
        setActiveId((event.key === "Home" ? options[0] : options[options.length - 1])?.id ?? null);
        break;
      case "Enter":
        event.preventDefault();
        if (active !== null) onChoose(active, event.ctrlKey || event.metaKey);
        break;
      case "Escape":
        // Also the dialog's cancel, which a reopened dialog can miss; an open menu takes its own.
        if (event.defaultPrevented || document.querySelector('[role="menu"]') !== null) return;
        event.preventDefault();
        closePalette();
        break;
    }
  };
}
