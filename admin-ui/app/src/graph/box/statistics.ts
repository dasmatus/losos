/* Made by scripts/graph.ts from backend/graphql/statistics.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Statistics } from "./statistics-types";

/** Traffic per app over the last minutes. */
export function statistics<T = Statistics>(options: AskOptions = {}): Promise<T> {
  return box.ask("statistics", "query statistics { statistics { available reason since totals { requests clientErrors serverErrors bytesIn bytesOut openConnections } codes protocols perMinute { at requests serverErrors bytesOut p95Ms } routes { name host port requests serverErrors bytesOut p95Ms } } }", {}, options);
}
