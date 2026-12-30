/* The cells over the setup's page, and the one rule about them: what is
 * under them changes only while they fill the window. */

import * as React from "react";
import { flushSync } from "react-dom";
import { wipe } from "./cells";

export interface PageWipe {
  canvas: React.RefObject<HTMLCanvasElement | null>;
  /** Fills the window, runs `swap`, waits for `ready`, then clears. While
   *  another change is still covering, runs `busy` at once instead. */
  change: (swap: () => void, busy: () => void, ready?: () => Promise<void>) => void;
  /** Runs `swap` under the cells already filling the window, or after the
   *  ones still clearing, under a wipe of its own. */
  arrive: (swap: () => void) => void;
}

export function useWipe(): PageWipe {
  const canvas = React.useRef<HTMLCanvasElement>(null);
  const covering = React.useRef(false);
  const clearing = React.useRef(new AbortController());
  const last = React.useRef(Promise.resolve());
  const change = React.useCallback<PageWipe["change"]>((swap, busy, ready) => {
    if (covering.current) return busy();
    covering.current = true;
    clearing.current.abort();
    clearing.current = new AbortController();
    const turn = async (): Promise<void> => {
      flushSync(swap);
      window.scrollTo(0, 0);
      await ready?.();
      covering.current = false;
    };
    last.current = wipe(canvas.current, turn, clearing.current.signal);
  }, []);
  const arrive = React.useCallback((swap: () => void): void => {
    const now = (): void => flushSync(swap);
    if (covering.current) return now();
    void last.current.then(() => change(swap, now));
  }, [change]);
  return { canvas, change, arrive };
}
