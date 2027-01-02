/* Which ends of an arrow have a head, as one choice: what the bar over the
 * selection and the properties panel both offer. */

import type { MessageKey } from "@/lib/i18n";
import type { IconComponent } from "@/lib/icon";
import { ArrowLeft, ArrowLeftRight, ArrowRight, Minus } from "@keyline-icons/react";
import type { ArrowEdge, ArrowPatch } from "../core";

export type Direction = "to" | "from" | "both" | "none";

/** The choices in the order they are listed. */
export function directions(): { value: Direction; label: MessageKey; icon: IconComponent }[] {
  return [
    { value: "to", label: "dg.ends.to", icon: ArrowRight },
    { value: "from", label: "dg.ends.from", icon: ArrowLeft },
    { value: "both", label: "dg.ends.both", icon: ArrowLeftRight },
    { value: "none", label: "dg.ends.none", icon: Minus },
  ];
}

/** JSON Canvas: with nothing written, only the far end has a head. */
export function directionOf(e: ArrowEdge): Direction {
  const to = (e.toEnd ?? "arrow") === "arrow";
  const from = e.fromEnd === "arrow";
  return to && from ? "both" : to ? "to" : from ? "from" : "none";
}

export function directionPatch(direction: string): ArrowPatch {
  return {
    toEnd: direction === "to" || direction === "both" ? "arrow" : "none",
    fromEnd: direction === "from" || direction === "both" ? "arrow" : "none",
  };
}

/** The value all the arrows share, or "mixed". */
export function shared(arrows: readonly ArrowEdge[], read: (e: ArrowEdge) => string): string {
  const all = new Set(arrows.map(read));
  return all.size === 1 ? [...all][0]! : "mixed";
}
