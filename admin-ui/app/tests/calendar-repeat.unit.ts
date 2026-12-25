/* Editing a repeating event keeps what the event form has no field for.
 *
 *   bun tests/calendar-repeat.unit.ts */

import { repeatOf } from '../src/calendar/repeat.ts';
import type { CalendarRepeat } from '../src/lib/calendar-types.ts';
import assert from './assert.ts';

const before: CalendarRepeat = { freq: 'weekly', interval: 2, count: 10, days: ['TU'] };
const asked = { freq: 'weekly' as const, days: ['TU'], until: '', startDay: '2026-10-20' };

assert.deepEqual(repeatOf(asked, before), before, 'an untouched repeat is saved as it was');
assert.deepEqual(repeatOf({ ...asked, days: ['TU', 'TH'] }, before), { ...before, days: ['TU', 'TH'] }, 'other days keep the interval and the count');

const ended = repeatOf({ ...asked, until: '2026-12-31' }, before);
assert.equal(ended?.interval, 2, 'a last day keeps the interval');
assert.equal(ended?.until, '2026-12-31');
assert.equal(ended?.count, undefined, 'a last day replaces the count');

assert.deepEqual(repeatOf({ ...asked, freq: 'monthly' }, before), { freq: 'monthly', interval: 1 }, 'another frequency starts afresh');
assert.equal(repeatOf({ ...asked, freq: 'none' }, before), undefined, 'no repeat is no repeat');
assert.deepEqual(repeatOf({ ...asked, days: [] }, undefined), { freq: 'weekly', interval: 1, days: ['TU'] }, 'a new weekly event repeats on its own day');
console.log('calendar-repeat: ok');
