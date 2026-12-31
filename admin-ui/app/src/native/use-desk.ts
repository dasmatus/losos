import * as React from "react";

import { desk, type View } from "./desk";
import { inApp } from "./glue";

/** The desk before the app answered, or without an answer. */
const empty = (): View => ({ url: null, name: null, running: false, steps: [], tools: [], problem: null, straight: null });

/** What the app knows of the open box, asked again while it sets up. */
export function useDesk(): View | null {
  const [view, setView] = React.useState<View | null>(null);
  const [tick, setTick] = React.useState(0);

  React.useEffect(() => {
    if (!inApp()) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let gone = false;
    const again = () => {
      if (!gone) timer = setTimeout(() => setTick((n) => n + 1), 700);
    };
    desk.view().then(
      (seen) => {
        if (gone) return;
        setView(seen);
        if (seen.name !== null) again();
      },
      () => {
        if (!gone) setView((held) => held ?? empty());
      },
    );
    return () => {
      gone = true;
      clearTimeout(timer);
    };
  }, [tick]);

  return view;
}
