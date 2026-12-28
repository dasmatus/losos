/* Made by scripts/graph.ts from backend/src/logs/logs.graphql: change that. */

export interface Logs {
  /** The groups of units to choose from, in order. */
  sources: string[];
  /** The unit these lines are from. */
  unit: string;
  /** Oldest first. */
  lines: LogLine[];
  /** Ask with `before` for older lines, when there are any. */
  older: string | null;
  /** Ask with `after` for the lines that came since. */
  newer: string | null;
  /** Why the journal could not be read. */
  error: string | null;
}

export interface LogLine {
  cursor: string;
  /** In the box's own time zone: `2026-10-29`. */
  date: string;
  /** In the box's own time zone: `12:00:01`. */
  time: string;
  /** RFC 3339. */
  stamp: string;
  unit: string;
  pid: number | null;
  /** 0 (emergency) to 7 (debug). */
  priority: number;
  message: string;
}
