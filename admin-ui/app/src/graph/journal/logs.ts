/* Made by scripts/graph.ts from backend/src/logs/logs.graphql: change that. */

import { journal, type AskOptions } from "../journal";
import type { Logs } from "./logs-types";

/** A page of the journal of the box's services, for administrators. Passwords, keys and tokens are hidden in it, and a search does not find them. */
export function logs<T = Logs>(given: { unit?: string | null; priority?: number | null; span?: string | null; q?: string | null; before?: string | null; after?: string | null; limit?: number | null } = {}, options: AskOptions = {}): Promise<T> {
  return journal.ask("logs", "query logs($unit: String, $priority: Int, $span: String, $q: String, $before: String, $after: String, $limit: Int) { logs(unit: $unit, priority: $priority, span: $span, q: $q, before: $before, after: $after, limit: $limit) { sources unit lines { cursor date time stamp unit pid priority message } older newer error } }", given, options);
}
