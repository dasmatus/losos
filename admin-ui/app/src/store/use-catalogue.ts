import * as React from "react";
import type { RequestOptions } from "@/lib/api";
import type { StoreItem, StoreList } from "./types";

/* One catalogue of the Store. The box answers at once with what it has read
 * so far and goes on reading in the background (`refreshing`), so this asks
 * again until everything is in; a source that did not load is named in
 * `unread` and everything else is shown without waiting for it. */

enum Again {
  AfterMs = 1_500,
}

export type LoadCatalogue = (options: RequestOptions & { again?: boolean }) => Promise<StoreList>;

export interface Catalogue {
  /** Null until there is something to show, or nothing left to wait for. */
  items: readonly StoreItem[] | null;
  answer: StoreList | null;
  /** The box did not answer at all. */
  failed: boolean;
  /** The sources that did not load. */
  unread: readonly string[];
  refreshing: boolean;
  /** Reads the sources that failed once more. */
  retry: () => void;
}

/** `load` null: not signed in yet, or not this person's to see. */
export function useCatalogue(load: LoadCatalogue | null): Catalogue {
  const [answer, setAnswer] = React.useState<StoreList | null>(null);
  const [failed, setFailed] = React.useState(false);
  const [asked, setAsked] = React.useState({ again: false });

  React.useEffect(() => {
    if (load === null) return;
    const controller = new AbortController();
    let timer = 0;
    const read = async (again: boolean): Promise<void> => {
      try {
        const list = await load({ signal: controller.signal, again });
        if (controller.signal.aborted) return;
        if (!Array.isArray(list.items)) throw new Error("no list");
        setAnswer(list);
        setFailed(false);
        if (list.refreshing === true) timer = window.setTimeout(() => void read(false), Again.AfterMs);
      } catch {
        if (!controller.signal.aborted) setFailed(true);
      }
    };
    void read(asked.again);
    return () => {
      controller.abort();
      window.clearTimeout(timer);
    };
  }, [load, asked]);

  const refreshing = answer?.refreshing === true;
  const waiting = answer === null || (refreshing && answer.items.length === 0);
  return {
    items: waiting ? null : answer.items,
    answer,
    failed,
    unread: answer?.unread ?? [],
    refreshing,
    retry: React.useCallback(() => {
      setFailed(false);
      setAsked({ again: true });
    }, []),
  };
}
