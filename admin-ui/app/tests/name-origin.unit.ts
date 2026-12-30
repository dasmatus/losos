/* Whether a name reads as Slovak (src/lib/name-origin.ts). None of these full
 * names is in the examples it learns from. */

import assert from './assert.ts';
import { NameOrigin } from '../src/lib/name-origin.ts';

const slovak = ['Marcela Hudcovičová', 'Rastislav Mikušiak', 'Radka Sýkorová', 'Zuzana Hrubá', 'Matej Nemcok', 'Michal Kovacik', 'Lucka', 'Mišo', 'Maťo škola', 'p. Vargova', 'MUDr. Kubíková', 'Laco Autoservis'];
const foreign = ['Daniel Johnson', 'Pierre Lefèvre', 'Hans Zimmer', 'Andreas Becker', 'Andriy Shevchenko', 'Wei Zhang', 'Mario Rossi', 'Thomas Müller', 'Oleksandr Honchar', 'Antoine Moreau'];

for (const home of [true, false]) {
  for (const name of slovak) assert.equal(NameOrigin.slovak(name, home), true, `${name}, home ${home}`);
  for (const name of foreign) assert.equal(NameOrigin.slovak(name, home), false, `${name}, home ${home}`);
}

// A name that tells nothing leaves it to where the reader is.
for (const name of ['', '42', 'Martin', 'Robert']) {
  assert.equal(NameOrigin.slovak(name, true), true, name);
  assert.equal(NameOrigin.slovak(name, false), false, name);
}

// Accents typed as separate marks are the same name.
assert.equal(NameOrigin.lead('Kováčová'.normalize('NFD')), NameOrigin.lead('Kováčová'));
