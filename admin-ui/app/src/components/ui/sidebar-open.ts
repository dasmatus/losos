import * as React from "react";

enum Kept {
  Key = "losos-sidebar",
}

function readStored(fallback: boolean): boolean {
  try {
    const value = window.localStorage.getItem(Kept.Key);
    return value === null ? fallback : value === "expanded";
  } catch {
    return fallback;
  }
}

/** Nothing outside this page changes the choice while it is open. */
const unchanging = (): (() => void) => () => undefined;

/** Whether the sidebar is open, as this browser last left it. The handbook
 * is rendered ahead of time, with no storage to read, so while React takes
 * over that page the answer is `fallback`, which is what the HTML shows. */
export function useStoredOpen(fallback: boolean): [boolean, (next: boolean) => void] {
  const stored = React.useSyncExternalStore(
    unchanging,
    () => readStored(fallback),
    () => fallback,
  );
  const [chosen, setChosen] = React.useState<boolean | null>(null);
  const setOpen = React.useCallback((next: boolean) => {
    setChosen(next);
    try {
      window.localStorage.setItem(Kept.Key, next ? "expanded" : "collapsed");
    } catch {
      // Storage refused: the choice lasts as long as the page.
    }
  }, []);
  return [chosen ?? stored, setOpen];
}
