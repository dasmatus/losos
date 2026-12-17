/* Checks that are not about the first-run tour: mark every tour seen, so
 * neither the owner's (`losos-tour`) nor a member's (`losos-tour:<name>`,
 * src/tour/store.ts) opens over the page. A member's tour is owed by name,
 * so seeding one key would miss whoever the check signs in next; instead
 * every unset tour key reads as "seen". tests/tour*.browser.ts, which are
 * about the tour, leave this out. */

import type { BrowserContext, Page } from 'playwright';

export async function toursSeen<T extends BrowserContext | Page>(target: T): Promise<T> {
  await target.addInitScript(() => {
    const read = Storage.prototype.getItem;
    Storage.prototype.getItem = function (this: Storage, key: string) {
      const value = read.call(this, key);
      const tour = key === 'losos-tour' || key.startsWith('losos-tour:');
      return value === null && tour ? 'seen' : value;
    };
  });
  return target;
}
