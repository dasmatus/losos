/* Made by scripts/graph.ts from backend/graphql-cloud/calendar.graphql: change that. */

export interface Calendars {
  calendars: Calendar[];
}

export interface Calendar {
  uri: string;
  name: string;
  color: string | null;
  /** How many events it has. */
  count: number;
  /** Its events change only in the feed. */
  readOnly: boolean;
  feed: CalendarFeed | null;
  /** Its public address on this box, while it is published. */
  published: string | null;
}

export interface CalendarFeed {
  url: string;
  /** Seconds between reads. */
  refresh: number;
  /** When it was last tried, in Unix milliseconds. */
  fetched: number | null;
  /** When it was last read, in Unix milliseconds. */
  ok: number | null;
  /** Why the last read failed; empty when it did not. */
  error: string;
}

export interface CalendarRead {
  calendar: Calendar;
  report: CalendarReport;
}

export interface CalendarReport {
  added: number;
  updated: number;
  removed: number;
  skipped: number;
  leftOut: number;
}

export interface CalendarRemoved {
  /** What was removed: a calendar's uri or an event's id. */
  removed: string;
}

export interface CalendarInput {
  name?: string | null;
  color?: string | null;
  /** Subscriptions: seconds between reads. */
  refresh?: number | null;
}

export interface CalendarSubscribeInput {
  url: string;
  name?: string | null;
  color?: string | null;
  refresh?: number | null;
}
