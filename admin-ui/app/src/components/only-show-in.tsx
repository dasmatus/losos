import type { ReactNode } from "react";
import { onlyShowIn, type Tag } from "@/lib/only-show-in";

/** Part of a page, or a whole route, that waits for `release`. `otherwise`
 *  is drawn until then: a route gives the page for an unknown address. */
export function OnlyShowIn({ release, otherwise = null, children }: { release: Tag; otherwise?: ReactNode; children: ReactNode }) {
  return onlyShowIn(release) ? children : otherwise;
}
