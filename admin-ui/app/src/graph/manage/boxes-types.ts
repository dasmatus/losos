/* Made by scripts/graph.ts from edge/graph/graphql-manage/boxes.graphql: change that. */

export interface ManagedBoxes {
  boxes: ManagedBox[];
}

export interface ManagedBox {
  id: string;
  hostname: string;
  /** Seconds since the box's last heartbeat. */
  seenAgoSecs: number;
  /** Whether this gateway manages it: the box is joined to it and on its network. */
  managed: boolean;
}

export interface Statistics {
  /** Whether Traefik's counters could be read. */
  available: boolean;
  /** Why not, in words for the reader. */
  reason: string | null;
  /** When Traefik started counting, RFC 3339. */
  since: string | null;
  totals: StatisticsTotals;
  /** Answers by class: `2xx`, `3xx`, `4xx` and `5xx`, each with its count. */
  codes: unknown;
  /** Requests by HTTP version; empty, because Traefik does not count them. */
  protocols: unknown;
  /** The last hour, oldest minute first. */
  perMinute: StatisticsMinute[];
  /** One row per box, tenant or machine the edge routes. */
  routes: StatisticsRoute[];
}

export interface StatisticsTotals {
  requests: number | null;
  clientErrors: number | null;
  serverErrors: number | null;
  bytesIn: number | null;
  bytesOut: number | null;
  openConnections: number | null;
}

export interface StatisticsMinute {
  /** The start of the minute, RFC 3339. */
  at: string;
  requests: number;
  serverErrors: number;
  bytesOut: number;
  /** The 95th percentile answer time; nothing when nobody asked. */
  p95Ms: number | null;
}

export interface StatisticsRoute {
  name: string;
  host: string | null;
  requests: number;
  serverErrors: number;
  bytesOut: number;
  /** The 95th percentile answer time of the last hour. */
  p95Ms: number | null;
}
