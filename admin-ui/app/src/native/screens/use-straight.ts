import * as React from "react";

import type { useConnect } from "./use-connect";
import type { Entering } from "./use-enter";

/** At a start, the way to the box opened last without a question. The box
 *  while the app is on it; null once it needs the person after all. */
export function useStraight(url: string | null, connecting: ReturnType<typeof useConnect>, entering: Entering): string | null {
  const [begun, setBegun] = React.useState(url === null);
  const { connect, asking, step } = connecting;
  React.useEffect(() => {
    if (begun || url === null) return;
    setBegun(true);
    void connect(url, entering.reenter);
  }, [begun, url, connect, entering]);
  if (url === null || step.kind !== "start") return null;
  const waiting = !begun || asking === url || entering.stage?.kind === "signing";
  return waiting ? url : null;
}
