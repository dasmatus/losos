/* What LosOS Calendar shows: the person's calendars, their events and the
 * invitations in their mail (backend/graphql-cloud/calendar.graphql). A field
 * the calendar has nothing for is left out. */

export interface CalendarFeed {
  url: string;
  /** Seconds between reads. */
  refresh: number;
  /** The last read, and the last good one, in milliseconds since the epoch. */
  fetched?: number;
  ok?: number;
  /** Why the last read failed; empty when it did not. */
  error: string;
}

export interface CalendarInfo {
  uri: string;
  name: string;
  color?: string;
  count: number;
  /** A subscription: its events change only in the feed. */
  readOnly: boolean;
  feed?: CalendarFeed;
  /** `/cloud/feed/<token>.ics` while the calendar is published. */
  published?: string;
}

export interface CalendarPerson {
  email: string;
  name?: string;
  /** NEEDS-ACTION, ACCEPTED, DECLINED, TENTATIVE. */
  status?: string;
  /** Their Matrix ID, for a chat or a call with them. */
  matrix?: string;
}

export type CalendarFreq = "daily" | "weekly" | "monthly" | "yearly";

export interface CalendarRepeat {
  freq: CalendarFreq;
  interval?: number;
  /** The last day, `2026-12-31`. */
  until?: string;
  count?: number;
  /** MO, TU, …, for a weekly repeat. */
  days?: string[];
  /** The zone's offset on the last day, minutes east: UNTIL is UTC. */
  offset?: number;
}

export interface CalendarEvent {
  id: string;
  calendar: string;
  uid: string;
  summary: string;
  location?: string;
  description?: string;
  /** `2026-10-22` (all day) or `2026-10-22T08:00:00`, in `zone`. */
  start: string;
  end: string;
  /** `UTC`, an IANA zone, or none: the reader's own. */
  zone?: string;
  allDay: boolean;
  repeat?: CalendarRepeat;
  /** It repeats, perhaps in a way the editor cannot show. */
  repeats: boolean;
  /** This occurrence's start, for a repeat. */
  occurrence?: string;
  status?: string;
  organizer?: CalendarPerson;
  attendees: CalendarPerson[];
  /** Reminders, minutes before the start. */
  alarms: number[];
  /** `video`, `voice` or none: the event is a call in LosOS Chat. */
  call?: string;
  url?: string;
  readOnly: boolean;
  etag: string;
}

export interface CalendarEventFields {
  calendar: string;
  summary: string;
  location: string;
  description: string;
  start: string;
  end: string;
  zone?: string;
  repeat?: CalendarRepeat;
  organizer?: CalendarPerson;
  attendees: CalendarPerson[];
  alarms: number[];
  call: string;
}

export interface CalendarReport {
  added: number;
  updated: number;
  removed: number;
  skipped: number;
  leftOut: number;
}

export interface CalendarInvitation {
  /** REQUEST, REPLY, CANCEL, PUBLISH. */
  method: string;
  summary: string;
  start: string;
  end: string;
  zone?: string;
  allDay: boolean;
  repeats: boolean;
  location?: string;
  organizer?: CalendarPerson;
  attendees: CalendarPerson[];
  /** The event already in one of the person's calendars. */
  stored?: CalendarEvent;
  /** The person's answer so far. */
  status?: string;
}

export interface CalendarAnswered {
  /** The METHOD:REPLY to mail the organizer. */
  reply: string;
  to: string;
  subject: string;
  event?: CalendarEvent;
}

/** A calendar after a read or an import, and what that changed. */
export interface CalendarRead {
  calendar: CalendarInfo;
  report: CalendarReport;
}
