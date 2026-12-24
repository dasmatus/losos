/* Made by scripts/graph.ts from backend/graphql/statistics.graphql: change that. */

export interface Statistics {
  available: boolean;
  /** Why available is false, in words for the owner. */
  reason: string | null;
  /** RFC 3339: when the counters started. */
  since: string | null;
  totals: StatisticsTotals | null;
  /** Requests by class: 1xx to 5xx. */
  codes: unknown;
  /** Requests by HTTP version. */
  protocols: unknown;
  perMinute: StatisticsMinute[] | null;
  routes: StatisticsRoute[] | null;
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
  /** RFC 3339, the start of the minute. */
  at: string;
  requests: number;
  serverErrors: number;
  bytesOut: number;
  p95Ms: number | null;
}

export interface StatisticsRoute {
  name: string;
  host: string | null;
  port: number | null;
  requests: number;
  serverErrors: number;
  bytesOut: number;
  p95Ms: number | null;
}
