import * as React from "react";
import { presentingEvent, presentingSources, watchPresenting, type PresentingSource } from "@/lib/presenting";

/* The React side of presentation mode (lib/presenting.ts): the sources that
 * are on now, re-rendered whenever one changes. The joined string is the
 * snapshot, so an unchanged answer never re-renders. */
export function usePresenting(): readonly PresentingSource[] {
  const joined = React.useSyncExternalStore(
    (listener) => {
      watchPresenting();
      window.addEventListener(presentingEvent(), listener);
      return () => window.removeEventListener(presentingEvent(), listener);
    },
    () => presentingSources().join(" "),
    () => "",
  );
  return React.useMemo(() => (joined === "" ? [] : (joined.split(" ") as PresentingSource[])), [joined]);
}
