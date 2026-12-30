/* One way to write a phone number (src/lib/phone.ts). The numbers are made up. */

import assert from './assert.ts';
import { PhoneNumber } from '../src/lib/phone.ts';

const text = (typed: string, slovak = true): string => new PhoneNumber(typed, slovak).text();

for (const typed of ['+421905123456', '+421 905 123 456', '0905 123 456', '0905123456', '905 123 456', '905-123-456', '090-512-3456', '0905/123 456', '00421 905 123 456', '+421 (0)905 123 456', ' +421-905-123-456 '])
  assert.equal(text(typed), '+421 905 123 456', typed);

// Landlines by their area, freephone and Czech numbers in threes.
assert.equal(text('02/5555 0101'), '+421 2 5555 0101');
assert.equal(text('043 5550101'), '+421 43 555 0101');
assert.equal(text('0800 123 456'), '+421 800 123 456');
assert.equal(text('+420601123456'), '+420 601 123 456');

// Short numbers and what is not a number stay as they are.
for (const typed of ['112', '999', '555', '*100#', 'ask Eva', '+421 900 1']) assert.equal(text(typed), typed);

// Another country's numbers keep their own groups, with spaces between them.
assert.equal(text('+1 (555) 010-0123'), '+1 555 010 0123');
assert.equal(text('0664 1234567'), '0664 1234567');

// Nobody guesses a country code for a number that is not a Slovak one.
assert.equal(text('0905-123-456', false), '0905 123 456');

assert.equal(text('905 123 456', false), '905 123 456');

assert.equal(new PhoneNumber('090-512-3456', true).href(), 'tel:+421905123456');
assert.equal(new PhoneNumber('112', true).href(), 'tel:112');

for (const words of ['0905', '905 123', '+421905', '00421 905', '123-456']) assert.ok(new PhoneNumber('+421 905 123 456', true).matches(words), words);
for (const words of ['0906', 'eva', '', '1']) assert.ok(!new PhoneNumber('+421 905 123 456', true).matches(words), words);
