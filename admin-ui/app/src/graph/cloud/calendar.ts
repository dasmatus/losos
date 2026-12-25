/* Made by scripts/graph.ts from backend/graphql-cloud/calendar.graphql: change that. */

import { cloud, type AskOptions } from "../cloud";
import type { Calendar, CalendarInput, CalendarRead, CalendarRemoved, CalendarSubscribeInput, Calendars } from "./calendar-types";
import type { Event, EventInput, Events, Invitation, InvitationAnswerInput, InvitationAnswered } from "./calendar-events-types";

/** The person's calendars and subscriptions. */
export function calendars<T = Calendars>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("calendars", "query calendars { calendars { calendars { uri name color count readOnly feed { url refresh fetched ok error } published } } }", {}, options);
}

/** Every occurrence from the day `from` up to the day `to`. */
export function events<T = Events>(given: { from: string; to: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("events", "query events($from: String!, $to: String!) { events(from: $from, to: $to) { events { id calendar uid summary location description start end zone allDay repeat { freq interval until count days } repeats occurrence status organizer { email name status matrix } attendees { email name status matrix } alarms call url readOnly etag } } }", given, options);
}

/** One event, as it repeats. */
export function event<T = Event>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("event", "query event($id: String!) { event(id: $id) { id calendar uid summary location description start end zone allDay repeat { freq interval until count days } repeats occurrence status organizer { email name status matrix } attendees { email name status matrix } alarms call url readOnly etag } }", given, options);
}

/** An event's invitation as an .ics text, to mail to its guests. */
export function eventInvite<T = string>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("eventInvite", "query eventInvite($id: String!) { eventInvite(id: $id) }", given, options);
}

/** Makes a calendar. */
export function calendarCreate<T = Calendar>(given: { input: CalendarInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("calendarCreate", "mutation calendarCreate($input: CalendarInput!) { calendarCreate(input: $input) { uri name color count readOnly feed { url refresh fetched ok error } published } }", given, options);
}

/** Changes a calendar's name or colour, or how often a subscription is read. */
export function calendarUpdate<T = Calendar>(given: { uri: string; input: CalendarInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("calendarUpdate", "mutation calendarUpdate($uri: String!, $input: CalendarInput!) { calendarUpdate(uri: $uri, input: $input) { uri name color count readOnly feed { url refresh fetched ok error } published } }", given, options);
}

/** Deletes a calendar with its events. */
export function calendarRemove<T = CalendarRemoved>(given: { uri: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("calendarRemove", "mutation calendarRemove($uri: String!) { calendarRemove(uri: $uri) { removed } }", given, options);
}

/** Gives a calendar an address that any calendar app can read. */
export function calendarPublish<T = Calendar>(given: { uri: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("calendarPublish", "mutation calendarPublish($uri: String!) { calendarPublish(uri: $uri) { uri name color count readOnly feed { url refresh fetched ok error } published } }", given, options);
}

/** Takes that address back. */
export function calendarUnpublish<T = Calendar>(given: { uri: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("calendarUnpublish", "mutation calendarUnpublish($uri: String!) { calendarUnpublish(uri: $uri) { uri name color count readOnly feed { url refresh fetched ok error } published } }", given, options);
}

/** Reads a subscription now. */
export function calendarRefresh<T = CalendarRead>(given: { uri: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("calendarRefresh", "mutation calendarRefresh($uri: String!) { calendarRefresh(uri: $uri) { calendar { uri name color count readOnly feed { url refresh fetched ok error } published } report { added updated removed skipped leftOut } } }", given, options);
}

/** Subscribes to a calendar on the internet. */
export function calendarSubscribe<T = CalendarRead>(given: { input: CalendarSubscribeInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("calendarSubscribe", "mutation calendarSubscribe($input: CalendarSubscribeInput!) { calendarSubscribe(input: $input) { calendar { uri name color count readOnly feed { url refresh fetched ok error } published } report { added updated removed skipped leftOut } } }", given, options);
}

/** Makes an event. */
export function eventCreate<T = Event>(given: { input: EventInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("eventCreate", "mutation eventCreate($input: EventInput!) { eventCreate(input: $input) { id calendar uid summary location description start end zone allDay repeat { freq interval until count days } repeats occurrence status organizer { email name status matrix } attendees { email name status matrix } alarms call url readOnly etag } }", given, options);
}

/** Changes an event. With `ifMatch`, only while it still has that etag. */
export function eventUpdate<T = Event>(given: { id: string; ifMatch?: string | null; input: EventInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("eventUpdate", "mutation eventUpdate($id: String!, $ifMatch: String, $input: EventInput!) { eventUpdate(id: $id, ifMatch: $ifMatch, input: $input) { id calendar uid summary location description start end zone allDay repeat { freq interval until count days } repeats occurrence status organizer { email name status matrix } attendees { email name status matrix } alarms call url readOnly etag } }", given, options);
}

/** Deletes an event, or one occurrence of it by its start. */
export function eventRemove<T = CalendarRemoved>(given: { id: string; occurrence?: string | null }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("eventRemove", "mutation eventRemove($id: String!, $occurrence: String) { eventRemove(id: $id, occurrence: $occurrence) { removed } }", given, options);
}

/** What the .ics in a message asks of the person at `email`. */
export function invitationRead<T = Invitation>(given: { email: string; text: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("invitationRead", "mutation invitationRead($email: String!, $text: String!) { invitationRead(email: $email, text: $text) { method summary start end zone allDay repeats location organizer { email name status matrix } attendees { email name status matrix } stored { id calendar uid summary location description start end zone allDay repeat { freq interval until count days } repeats occurrence status organizer { email name status matrix } attendees { email name status matrix } alarms call url readOnly etag } status } }", given, options);
}

/** Answers an invitation. The event goes into the person's calendar. */
export function invitationAnswer<T = InvitationAnswered>(given: { input: InvitationAnswerInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("invitationAnswer", "mutation invitationAnswer($input: InvitationAnswerInput!) { invitationAnswer(input: $input) { reply to subject event { id calendar uid summary location description start end zone allDay repeat { freq interval until count days } repeats occurrence status organizer { email name status matrix } attendees { email name status matrix } alarms call url readOnly etag } } }", given, options);
}

/** Takes a guest's reply, or an organizer's cancellation, into the calendar. */
export function invitationApply<T = Event>(given: { text: string }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("invitationApply", "mutation invitationApply($text: String!) { invitationApply(text: $text) { id calendar uid summary location description start end zone allDay repeat { freq interval until count days } repeats occurrence status organizer { email name status matrix } attendees { email name status matrix } alarms call url readOnly etag } }", given, options);
}
