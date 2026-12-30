import { deployedHref, stateKey, type Deployed } from "@/lib/deployed";
import { t } from "@/lib/i18n";
import { pinOf } from "@/lib/pin-view";
import { Package } from "@keyline-icons/react";
import type { Item } from "./items";

/** The box's apps and services, each opening its page, or the Store while
 *  it has none to open. The ones that are pinned are listed as pins. */
export function deployedItems(rows: readonly Deployed[] | null, pinned: readonly string[]): Item[] {
  return (rows ?? []).filter((row) => !pinned.includes(row.key)).map((row) => {
    const href = deployedHref(row);
    return {
      id: `deployed-${row.key}`,
      group: "apps" as const,
      title: row.name,
      detail: t(stateKey(row.state)),
      icon: Package,
      words: row.id,
      target: href === null ? { kind: "route" as const, to: "/apps" } : { kind: "href" as const, href, newTab: true },
      pin: pinOf(row),
    };
  });
}
