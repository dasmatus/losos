/* The boxes the app can offer by name: the open one's, the saved ones and
 * those that answer on this network. */

import * as React from "react";

import { glue, type Edge, type Found, type Host } from "./glue";

export interface Known {
  url: string;
  /** Saved on this device, rather than only heard on the network. */
  saved: boolean;
  version: string | null;
}

/** What people call a box: `tidy-losos` for `https://tidy-losos.local`. */
export function called(url: string): string {
  return url
    .trim()
    .replace(/^https?:\/\//, "")
    .replace(/\/+$/, "")
    .replace(/\.local$/, "");
}

/** Each box once, the last one opened first and saved ones before found. */
export function ordered(last: string | null, saved: Host[], found: Found[]): Known[] {
  const boxes = new Map<string, Known>();
  for (const host of saved) boxes.set(host.url, { url: host.url, saved: true, version: null });
  for (const box of found) {
    if (!boxes.has(box.url)) boxes.set(box.url, { url: box.url, saved: false, version: box.version });
  }
  const all = [...boxes.values()];
  return [...all.filter((box) => box.url === last), ...all.filter((box) => box.url !== last)];
}

/** The boxes that answered without those `edge` stands for: the person says
 *  who they are, and the edge says which box. */
function beside(edge: Edge | null, found: Found[]): Found[] {
  return found.filter((box) => edge === null || !edge.boxes.includes(called(box.url)));
}

/** `found` is null while the network is being asked. */
export function useBoxes(last: string | null) {
  const [saved, setSaved] = React.useState<Host[]>([]);
  const [found, setFound] = React.useState<Found[] | null>(null);
  const [edge, setEdge] = React.useState<Edge | null>(null);
  const look = React.useCallback(() => {
    setFound(null);
    // Both at once, so a list of boxes never turns into an edge.
    void Promise.all([glue.discover().catch(() => []), glue.edges().catch(() => [])]).then(([boxes, edges]) => {
      const first = edges[0] ?? null;
      setEdge(first);
      setFound(beside(first, boxes));
    });
  }, []);
  React.useEffect(() => {
    glue.hosts().then((hosts) => setSaved(hosts.filter((host) => host.kind === "box")), () => {});
    look();
  }, [look]);
  return { boxes: ordered(last, saved, found ?? []), fresh: saved.length === 0, edge, looking: found === null, look };
}
