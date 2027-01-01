/* /stats.json (common's crates/ghcr-cache-core/src/counters.rs), read into what the
 * page draws. */
import type { StatisticsMinute } from "@/statistics/types";

export enum Count {
  Info = "cache_info",
  Hit = "narinfo_hit",
  Miss = "narinfo_miss",
  Error = "narinfo_error",
  Upstream = "narinfo_upstream",
  Served = "nar_hit",
  NoDownload = "nar_miss",
  FailedDownload = "nar_error",
  Other = "not_found",
  Answered = "pull_ok",
  Failed = "pull_fail",
  Refused = "pull_refused",
  Uptime = "uptime",
  Known = "cached",
  Total = "total",
}

export interface Totals {
  counts: Record<Count, number>;
  repository: string;
  minutes: StatisticsMinute[];
  /** When the counting began, null from a proxy that does not say. */
  since: string | null;
  /** When the numbers were read. */
  at: string;
}

function number(value: unknown): number {
  return typeof value === "number" && Number.isFinite(value) && value >= 0 ? value : 0;
}

/** The proxy sends `[requests, failed]` a minute, oldest first. */
function minutes(value: unknown, now: number): StatisticsMinute[] {
  const list: unknown[] = Array.isArray(value) ? value : [];
  return list.map((entry, place) => {
    const [requests, failed]: unknown[] = Array.isArray(entry) ? entry : [];
    return {
      at: new Date(now - (list.length - 1 - place) * 60_000).toISOString(),
      requests: number(requests),
      serverErrors: number(failed),
      bytesOut: 0,
      p95Ms: null,
    };
  });
}

export function readTotals(json: Record<string, unknown>, now: number): Totals {
  const counts = Object.values(Count).map((name) => [name, number(json[name])]);
  return {
    counts: Object.fromEntries(counts) as Record<Count, number>,
    repository: typeof json["repository"] === "string" ? json["repository"] : "",
    minutes: minutes(json["minutes"], now),
    since: number(json["since"]) > 0 ? new Date(number(json["since"]) * 1000).toISOString() : null,
    at: new Date(now).toISOString(),
  };
}

/** The share found of the paths only this cache could have, null before the
 * first. What cache.nixos.org has is neither found here nor missing. */
export function shareFound(totals: Totals): number | null {
  const found = totals.counts[Count.Hit];
  const asked = found + totals.counts[Count.Miss];
  return asked > 0 ? found / asked : null;
}
