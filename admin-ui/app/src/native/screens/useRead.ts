import * as React from "react";

import { read } from "../glue";

export type Read =
  | { kind: "loading" }
  | { kind: "failed"; reason: string }
  | { kind: "done"; data: Record<string, unknown> };

/** One read of one route, fresh when the screen opens (the companion's
 *  useRead, over the glue instead of fetch). */
export function useRead(url: string, path: string): Read {
  const [state, setState] = React.useState<Read>({ kind: "loading" });
  React.useEffect(() => {
    let live = true;
    setState({ kind: "loading" });
    read(url, path)
      .then((data) => live && setState({ kind: "done", data }))
      .catch((e: unknown) => live && setState({ kind: "failed", reason: e instanceof Error ? e.message : String(e) }));
    return () => {
      live = false;
    };
  }, [url, path]);
  return state;
}

export function num(d: Record<string, unknown>, key: string): number | null {
  const v = d[key];
  return typeof v === "number" && Number.isFinite(v) ? v : null;
}
