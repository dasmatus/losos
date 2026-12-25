/* Where the actions stand among the answers. */

import type { GroupId, Item } from "./items";
import { score } from "./match";
import type { PaletteRow } from "./row";

enum Match {
  /** A word of the title starts with what was typed (`score`). */
  Strong = 2,
}

function best(items: readonly Item[], query: string): number {
  return items.reduce((top, item) => Math.max(top, score(item, query) ?? 0), 0);
}

/** Moves the actions up when they are what was asked for: over the pages
 *  when they match better, else right under them, before what the box has
 *  to look up. Otherwise they stay last. */
export function raiseActions<G extends { id: GroupId; items: Item[] }>(groups: readonly G[], query: string): G[] {
  const actions = groups.find((group) => group.id === "actions");
  if (actions === undefined || query === "") return [...groups];
  const found = best(actions.items, query);
  if (found < Match.Strong) return [...groups];
  const rest = groups.filter((group) => group !== actions);
  const pages = rest.findIndex((group) => group.id === "pages");
  const ahead = pages >= 0 && best(rest[pages]?.items ?? [], query) >= found;
  const at = ahead ? pages + 1 : rest.filter((group) => group.id === "here" || group.id === "pins").length;
  return [...rest.slice(0, at), actions, ...rest.slice(at)];
}

/** The row Enter takes: the one the person moved to, else the first that
 *  neither deletes nor switches anything. */
export function rowForEnter<Row extends PaletteRow>(options: readonly Row[], picked: string | null): Row | null {
  return options.find((item) => item.id === picked) ?? options.find((item) => item.careful !== true) ?? null;
}
