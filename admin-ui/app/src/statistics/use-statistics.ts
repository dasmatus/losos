import { failed, pageRead, useLooseRead, type BoxRead, type Failed } from "@/screens/settings/box-read";
import { readStatistics, type Statistics } from "./types";

export type StatisticsState = Failed | { kind: "ready"; stats: Statistics };

enum Pace {
  /** Traefik's counters move every request; the per-minute ring moves once a
   *  minute. */
  Refresh = 15_000,
}

/** `load` is the place's own fetch (the box's /api/statistics, the edge's
 *  /manage/api/statistics). */
export function statisticsRead(key: string, load: () => Promise<unknown>): BoxRead<StatisticsState> {
  return pageRead<StatisticsState>(key, {
    ask: async () => ({ kind: "ready", stats: readStatistics(await load()) }),
    // Keep the last good figures on screen through one failed poll.
    refused: (error, last) => (last?.kind === "ready" ? { ...last } : failed(error)),
    next: () => Pace.Refresh,
  });
}

/** For a tile or another page's card; null until the first answer. */
export function useStatistics(read: BoxRead<StatisticsState>): StatisticsState | null {
  return useLooseRead(read).state;
}
