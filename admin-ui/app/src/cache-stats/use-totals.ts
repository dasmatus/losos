import * as React from "react";
import { readTotals, type Totals } from "./totals";

enum Every {
  Refresh = 10_000,
}

export interface TotalsState {
  totals: Totals | null;
  /** The last request failed, so `totals` is older than it should be. */
  silent: boolean;
}

async function load(): Promise<Totals> {
  const answer = await fetch("/stats.json", { cache: "no-store" });
  if (!answer.ok) throw new Error(`${answer.status}`);
  return readTotals((await answer.json()) as Record<string, unknown>, Date.now());
}

/** The proxy's totals, read again every ten seconds while the tab shows. */
export function useTotals(): TotalsState {
  const [state, setState] = React.useState<TotalsState>({ totals: null, silent: false });
  React.useEffect(() => {
    const refresh = async () => {
      if (document.hidden) return;
      try {
        const totals = await load();
        setState({ totals, silent: false });
      } catch {
        setState((before) => ({ ...before, silent: true }));
      }
    };
    void refresh();
    const timer = setInterval(() => void refresh(), Every.Refresh);
    const onShow = () => void refresh();
    document.addEventListener("visibilitychange", onShow);
    return () => {
      clearInterval(timer);
      document.removeEventListener("visibilitychange", onShow);
    };
  }, []);
  return state;
}
