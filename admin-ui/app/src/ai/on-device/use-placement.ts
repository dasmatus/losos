/* React's view of the per-device preference (placement.ts), for
 * useSyncExternalStore. Separate from placement.ts so that stays testable
 * without React. */

import * as React from "react";
import { type Placement } from "./route";
import { readPlacement, subscribePlacement, writePlacement } from "./placement";

export function usePlacement(): [Placement, (placement: Placement) => void] {
  const placement = React.useSyncExternalStore(subscribePlacement, readPlacement, (): Placement => "auto");
  const set = React.useCallback((next: Placement) => writePlacement(next), []);
  return [placement, set];
}
