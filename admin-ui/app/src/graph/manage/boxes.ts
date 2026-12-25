/* Made by scripts/graph.ts from edge/graph/graphql-manage/boxes.graphql: change that. */

import { manage, type AskOptions } from "../manage";
import type { ManagedBoxes, Statistics } from "./boxes-types";

/** Every box this edge routes, the last one heard from first. */
export function boxes<T = ManagedBoxes>(options: AskOptions = {}): Promise<T> {
  return manage.ask("boxes", "query boxes { boxes { boxes { id hostname seenAgoSecs managed } } }", {}, options);
}

/** What the edge's Traefik counted. */
export function statistics<T = Statistics>(options: AskOptions = {}): Promise<T> {
  return manage.ask("statistics", "query statistics { statistics { available reason since totals { requests clientErrors serverErrors bytesIn bytesOut openConnections } codes protocols perMinute { at requests serverErrors bytesOut p95Ms } routes { name host requests serverErrors bytesOut p95Ms } } }", {}, options);
}
