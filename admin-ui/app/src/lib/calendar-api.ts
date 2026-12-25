/* The person's calendars in LosOS Cloud (backend/src/cloud/calendar.rs), the
 * same ones phones sync over CalDAV, plus subscriptions to other calendars'
 * addresses and calendars published as a feed. A page that looks for them
 * shows its own sign-in note, so no call reloads the page. */

import * as graph from "@/graph/cloud/calendar";
import { call, type RequestOptions } from "./api";
import type {
  CalendarAnswered,
  CalendarEvent,
  CalendarEventFields,
  CalendarInfo,
  CalendarInvitation,
  CalendarRead,
} from "./calendar-types";
import { present } from "@/graph/present";

const quiet = { quiet: true };

export async function getCalendars({ signal }: RequestOptions = {}): Promise<CalendarInfo[]> {
  return present(await graph.calendars<{ calendars: CalendarInfo[] }>({ signal, quiet: true })).calendars;
}

/** A new calendar of the person's own. */
export async function createCalendar(input: { name: string; color?: string }): Promise<CalendarInfo> {
  return present(await graph.calendarCreate<CalendarInfo>({ input }, quiet));
}

/** Its name, its colour, or how often a subscription is read. */
export async function changeCalendar(uri: string, input: { name?: string; color?: string; refresh?: number }): Promise<CalendarInfo> {
  return present(await graph.calendarUpdate<CalendarInfo>({ uri, input }, quiet));
}

export function deleteCalendar(uri: string): Promise<{ removed: string }> {
  return graph.calendarRemove({ uri }, quiet);
}

/** Gives the calendar an address any calendar app can read, or takes it back. */
export async function publishCalendar(uri: string, on: boolean): Promise<CalendarInfo> {
  const change = on ? graph.calendarPublish<CalendarInfo> : graph.calendarUnpublish<CalendarInfo>;
  return present(await change({ uri }, quiet));
}

/** Reads a subscription now. */
export async function refreshCalendar(uri: string): Promise<CalendarRead> {
  return present(await graph.calendarRefresh<CalendarRead>({ uri }, quiet));
}

/** Subscribes to a webcal:// or https address; the box reads it once before
 *  keeping it. */
export async function subscribeCalendar(input: { url: string; name?: string; color?: string; refresh?: number }): Promise<CalendarRead> {
  return present(await graph.calendarSubscribe<CalendarRead>({ input }, quiet));
}

/** POST /cloud/api/calendar/import: an .ics file into a calendar, or a new one. */
export function importCalendar(file: Blob, calendar?: string, name?: string): Promise<CalendarRead> {
  const params = new URLSearchParams(calendar ? { calendar } : name ? { name } : {});
  const path = `/cloud/api/calendar/import${params.size > 0 ? `?${params.toString()}` : ""}`;
  return call<CalendarRead>(path, { method: "POST", contentType: "text/calendar", body: file, anonymous: true });
}

/** Every occurrence in [from, to), days, give or take a day the page trims. */
export async function getCalendarEvents(from: string, to: string, { signal }: RequestOptions = {}): Promise<CalendarEvent[]> {
  return present(await graph.events<{ events: CalendarEvent[] }>({ from, to }, { signal, quiet: true })).events;
}

/** One event, as it repeats. */
export async function getCalendarEvent(id: string): Promise<CalendarEvent> {
  return present(await graph.event<CalendarEvent>({ id }, quiet));
}

/** A new event without an `id`. With `etag` it is refused with a 412 when a
 *  phone changed the event since it was read. */
export async function saveCalendarEvent(id: string | null, input: CalendarEventFields, etag?: string): Promise<CalendarEvent> {
  const saved =
    id === null
      ? graph.eventCreate<CalendarEvent>({ input }, quiet)
      : graph.eventUpdate<CalendarEvent>({ id, ifMatch: etag, input }, quiet);
  return present(await saved);
}

/** The whole event, or one occurrence of a repeat. */
export function deleteCalendarEvent(id: string, occurrence?: string): Promise<{ removed: string }> {
  return graph.eventRemove({ id, occurrence }, quiet);
}

/** The METHOD:REQUEST to mail to the guests. */
export function calendarInvite(id: string): Promise<string> {
  return graph.eventInvite({ id }, quiet);
}

/** What an .ics in a message asks of the person at `email`. */
export async function readInvitation(ics: string, email: string): Promise<CalendarInvitation> {
  return present(await graph.invitationRead<CalendarInvitation>({ email, text: ics }, quiet));
}

/** Yes, maybe or no: the event lands in the person's calendar and the reply
 *  comes back to mail. */
export async function answerInvitation(input: { ics: string; email: string; status: string; calendar?: string }): Promise<CalendarAnswered> {
  return present(await graph.invitationAnswer<CalendarAnswered>({ input }, quiet));
}

/** A guest's reply or an organizer's cancellation, onto the person's own copy. */
export async function applyInvitation(ics: string): Promise<CalendarEvent> {
  return present(await graph.invitationApply<CalendarEvent>({ text: ics }, quiet));
}
