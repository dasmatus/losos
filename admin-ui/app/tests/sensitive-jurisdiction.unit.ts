/* Whose law the confidentiality notice names, from the person's time zone,
 * and that every key it can pick exists in all three languages.
 *   bun tests/sensitive-jurisdiction.unit.ts */

import assert from './assert.ts';
import { Jurisdiction, LawOf } from '../src/chat/sensitive/jurisdiction.ts';
import { CATEGORY_NAMES } from '../src/chat/sensitive/grounds.ts';
import { MESSAGES as messages } from '../src/i18n/index.ts';

/* Slovakia, the rest of the EEA, and everyone else. */
assert.equal(LawOf.zone("Europe/Bratislava"), Jurisdiction.Slovakia);
for (const zone of ["Europe/Berlin", "Europe/Vienna", "Europe/Oslo", "Atlantic/Reykjavik", "Europe/Vaduz", "Atlantic/Canary", "Indian/Reunion", "Asia/Nicosia"]) {
  assert.equal(LawOf.zone(zone), Jurisdiction.Eea, zone);
}
for (const zone of ["Europe/Zurich", "Europe/London", "Europe/Kyiv", "America/New_York", "Asia/Tokyo", "UTC", "", "Europe/Berlinx"]) {
  assert.equal(LawOf.zone(zone), Jurisdiction.Elsewhere, zone);
}

/* Only Slovakia's wording names Slovak acts; elsewhere names no statute. */
const keys = Object.keys(messages);
for (const law of [Jurisdiction.Slovakia, Jurisdiction.Eea, Jurisdiction.Elsewhere]) {
  assert.ok(keys.includes(LawOf.titleKey(law)), `title for ${law}`);
  for (const category of CATEGORY_NAMES) {
    const key = LawOf.reasonKey(category, law);
    assert.ok(keys.includes(key), `${key} exists`);
    const en = String((messages as Record<string, { en: unknown }>)[key]?.en);
    if (law !== Jurisdiction.Slovakia) assert.ok(!/Slovak|Coll\./.test(en), `${key} names no Slovak act`);
    if (law === Jurisdiction.Elsewhere) assert.ok(!/GDPR|Art\.|Act No|Directive|Regulation/.test(en), `${key} names no statute`);
  }
}

console.log("sensitive-jurisdiction: ok");
