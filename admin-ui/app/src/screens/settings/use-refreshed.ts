import * as React from "react";

import { isAbort } from "@/lib/api";

/** What `read` answers, asked again `millis` after each answer: a slow one
 * is waited for, never dropped. Null until the first; a first read that
 * fails gives `empty`, a later one keeps the last. `again` asks now. */
export function useRefreshed<Value>(
  read: (signal: AbortSignal) => Promise<Value>,
  empty: Value,
  millis: number,
): [Value | null, () => void] {
  const [value, setValue] = React.useState<Value | null>(null);
  const [round, setRound] = React.useState(0);
  const first = React.useRef(empty);

  React.useEffect(() => {
    const ctl = new AbortController();
    let timer: number | undefined;
    const ask = async (): Promise<void> => {
      try {
        const answer = await read(ctl.signal);
        if (!ctl.signal.aborted) setValue(answer);
      } catch (error: unknown) {
        if (isAbort(error) || ctl.signal.aborted) return;
        setValue((last) => last ?? first.current);
      }
      if (!ctl.signal.aborted) timer = window.setTimeout(() => void ask(), millis);
    };
    void ask();
    return () => {
      ctl.abort();
      window.clearTimeout(timer);
    };
  }, [read, millis, round]);

  return [value, React.useCallback(() => setRound((count) => count + 1), [])];
}
