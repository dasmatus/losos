/* What LosOS Calendar and LosOS Contacts send to LosOS Cloud's GraphQL API,
 * and what becomes of its answers. No browser: fetch is answered here.
 *
 *   bun tests/calendar-contacts.unit.ts */

import { CloudError } from '../src/cloud/error.ts';
import { getCalendars, readInvitation, saveCalendarEvent } from '../src/lib/calendar-api.ts';
import type { CalendarEventFields } from '../src/lib/calendar-types.ts';
import { saveContact } from '../src/lib/contacts-api.ts';
import type { Contact } from '../src/lib/contacts-types.ts';
import { noteSession, Session } from '../src/lib/session.ts';
import assert from './assert.ts';

interface Sent {
  query: string;
  variables: Record<string, unknown>;
}

/** Answers the next request with `answer`, and hands over what was sent. */
async function sentBy(answer: Response, ask: () => Promise<unknown>): Promise<{ sent: Sent; got: unknown }> {
  let sent: Sent | null = null;
  globalThis.fetch = Object.assign(async (address: RequestInfo | URL, init?: RequestInit) => {
    // A quiet question is a GET, with its document in the address.
    const { searchParams } = new URL(String(address), 'http://box.test');
    const asked = { query: searchParams.get('query'), variables: JSON.parse(searchParams.get('variables') ?? '{}') as unknown };
    sent = (init?.body === undefined ? asked : JSON.parse(String(init.body))) as Sent;
    return answer;
  }, globalThis.fetch);
  const got = await ask().catch((error: unknown) => error);
  assert.ok(sent !== null, 'nothing was sent');
  return { sent, got };
}

// A quiet question is only asked for someone LosOS Login knows.
noteSession(Session.Someone);

const ada: Contact = { id: 'ada', name: 'Ada', book: 'Contacts', photo: '/cloud/api/contacts/ada/photo?v=1', updated: 5, tags: ['Work'] };
const nulls = { ...ada, org: null, photo: null, n: null, emails: [{ value: 'ada@example.com', label: '' }] };
const contact = await sentBy(Response.json({ data: { contactUpdate: nulls } }), () => saveContact('ada', ada));
assert.deepEqual(contact.sent.variables, { id: 'ada', input: { name: 'Ada', tags: ['Work'] } }, 'only fields the box saves are sent');
assert.deepEqual(contact.got, { id: 'ada', name: 'Ada', book: 'Contacts', updated: 5, tags: ['Work'], emails: nulls.emails });

const fields: CalendarEventFields = {
  calendar: 'personal',
  summary: 'Tea',
  location: '',
  description: '',
  start: '2026-10-22',
  end: '2026-10-23',
  attendees: [],
  alarms: [],
  call: '',
};
const changed = () => Response.json({ data: null, errors: [{ message: 'changed', extensions: { status: 412, code: 'changed' } }] });
const event = await sentBy(changed(), () => saveCalendarEvent('tea', fields, 'abc'));
assert.deepEqual(event.sent.variables, { id: 'tea', ifMatch: 'abc', input: fields });
assert.ok(event.got instanceof CloudError && event.got.status === 412, 'an event a phone changed is a 412');

const made = await sentBy(changed(), () => saveCalendarEvent(null, fields));
assert.ok(made.sent.query.startsWith('mutation eventCreate('), made.sent.query);

const invitation = await sentBy(Response.json({ data: { invitationRead: { method: 'REQUEST', stored: null } } }), () =>
  readInvitation('BEGIN:VCALENDAR', 'ada@example.com'),
);
assert.deepEqual(invitation.sent.variables, { email: 'ada@example.com', text: 'BEGIN:VCALENDAR' });
assert.deepEqual(invitation.got, { method: 'REQUEST' });

// There is no window to reload here, so a call that tried would throw another error.
const signedOut = await sentBy(Response.json({}, { status: 401 }), () => getCalendars());
assert.ok(signedOut.got instanceof CloudError && signedOut.got.status === 401, 'signed out, the page is left alone');
console.log('calendar and contacts: ok');
