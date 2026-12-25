/* Made by scripts/graph.ts from backend/graphql-cloud/calendar-events.graphql: change that. */

export interface Events {
  events: Event[];
}

export interface Event {
  id: string;
  calendar: string;
  uid: string;
  summary: string;
  location: string | null;
  description: string | null;
  /** `2026-10-22` or `2026-10-22T08:00:00`, in `zone`. */
  start: string;
  end: string;
  /** `UTC`, a zone's name, or null for the reader's own and for whole days. */
  zone: string | null;
  allDay: boolean;
  /** How it repeats, if the page can edit that. */
  repeat: EventRepeat | null;
  repeats: boolean;
  /** The start of this occurrence, for an event that repeats. */
  occurrence: string | null;
  status: string | null;
  organizer: EventPerson | null;
  attendees: EventPerson[];
  /** Reminders, in minutes before the start. */
  alarms: number[];
  /** `video` or `voice`, for an event with a call. */
  call: string | null;
  url: string | null;
  readOnly: boolean;
  etag: string;
}

export interface EventRepeat {
  freq: string;
  interval: number;
  /** The last day. */
  until: string | null;
  count: number | null;
  /** `MO`, `TU` and so on, for a weekly repeat. */
  days: string[] | null;
}

export interface EventPerson {
  email: string;
  name: string | null;
  /** `NEEDS-ACTION`, `ACCEPTED`, `DECLINED`, `TENTATIVE` or `DELEGATED`. */
  status: string | null;
  matrix: string | null;
}

export interface Invitation {
  /** `REQUEST`, `REPLY`, `CANCEL` or `PUBLISH`. */
  method: string;
  summary: string;
  start: string;
  end: string;
  zone: string | null;
  allDay: boolean;
  repeats: boolean;
  location: string | null;
  organizer: EventPerson | null;
  attendees: EventPerson[];
  /** The event, if it is already in one of the calendars. */
  stored: Event | null;
  status: string | null;
}

export interface InvitationAnswered {
  /** The reply as an .ics text, to mail to the organizer. */
  reply: string;
  to: string;
  subject: string;
  event: Event | null;
}

export interface EventInput {
  /** Where it goes; empty for the first calendar of the person's own. */
  calendar?: string | null;
  summary?: string | null;
  location?: string | null;
  description?: string | null;
  start?: string | null;
  end?: string | null;
  zone?: string | null;
  repeat?: EventRepeatInput | null;
  organizer?: EventPersonInput | null;
  attendees?: EventPersonInput[] | null;
  alarms?: number[] | null;
  call?: string | null;
  /** Without `repeat`: keep the repeat the event has. */
  keepRepeat?: boolean | null;
}

export interface EventRepeatInput {
  freq: string;
  interval?: number | null;
  until?: string | null;
  count?: number | null;
  days?: string[] | null;
  /** The zone's offset from UTC on the last day, in minutes. */
  offset?: number | null;
}

export interface EventPersonInput {
  email: string;
  name?: string | null;
  status?: string | null;
  matrix?: string | null;
}

export interface InvitationAnswerInput {
  /** The invitation as it came. */
  ics: string;
  /** The person's own address, as the invitation names them. */
  email: string;
  /** `ACCEPTED`, `TENTATIVE` or `DECLINED`. */
  status: string;
  calendar?: string | null;
}
