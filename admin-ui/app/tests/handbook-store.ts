/* The Store's half of the handbook's pictures (handbook-screens.ts): what the
 * box answers for it, and the pages taken of it. */

import type { Page, Route } from 'playwright';
import type { StoreItem, StoreList } from '../src/store/types.ts';
import { deployedApp, deployedService } from './deployed-fixtures.ts';
import { stubStoreApi } from './store-stub.ts';

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

/** GET /api/services: an app and a service that run. */
const deployed = () => ({
  services: [deployedApp('vaultwarden', { name: 'Vaultwarden', frontPort: 30000 }), deployedService('installed-2', 'Jellyfin')],
});

/** GET /api/user-apps: one app the owner made. */
const madeApps = () => ({
  apps: [{ id: 'u1', name: 'Shopping', summary: 'A list of things to buy.', createdAt: 1791451800, updatedAt: 1791451800 }],
  limits: { apps: 24, nameChars: 40, sourceBytes: 65536, dataBytes: 1048576 },
});

const service = (name: string, category: string, summary: string): StoreItem => {
  const slug = name.toLowerCase().replaceAll(' ', '-');
  return {
    id: `service-${slug}`,
    kind: 'service',
    name,
    summary,
    source: 'awesome-selfhosted',
    publisher: slug,
    category,
    installRef: `${slug}/${slug}:latest`,
  };
};

const more = (): StoreItem[] => [
  service('Audiobookshelf', 'media', 'Stream your own audiobooks and podcasts.'),
  service('FreshRSS', 'reading', 'Read the feeds of the sites you follow.'),
  service('Navidrome', 'media', 'Stream your own music collection.'),
  service('changedetection.io', 'automation', 'Watch web pages and tell you what changed.'),
];

const template = (slug: string, category: string, name: string, summary: string, country: string): StoreItem => ({
  id: `template:losos:${slug}`,
  kind: 'template',
  name,
  summary,
  source: 'LosOS',
  publisher: country,
  verified: true,
  category,
  installRef: `losos:${slug}`,
});

const templates = (): StoreItem[] => [
  template('din-5008-b', 'letters', 'Letter, DIN 5008 Form B', 'A4, letterhead 45 mm, with fold marks.', 'Deutschland'),
  template('stn-01-6910', 'letters', 'Úradný list, STN 01 6910', 'List úradu alebo firmy, zarovnaný do bloku.', 'Slovensko'),
  template('oenorm-a-1080', 'letters', 'Letter, ÖNORM A 1080', 'A4, letterhead 25 mm, date on the right.', 'Österreich'),
  template('stn-iso-7144', 'academic', 'Záverečná práca, STN ISO 7144', 'Titulná strana, číslované kapitoly, zdroje.', 'Slovensko'),
  template('invoice-sk', 'company', 'Faktúra', 'Údaje, ktoré žiada zákon o DPH.', 'Slovensko'),
];

const list = (path: string, answer: StoreList): StoreList => {
  if (path === 'templates') return { ...answer, items: templates(), total: templates().length };
  if (path !== 'services') return answer;
  const items = [...answer.items, ...more()];
  return { ...answer, items, total: items.length };
};

/** Answers every request the Store's pages make. */
export async function stubStorePages(page: Page): Promise<void> {
  await page.route('**/api/services', (route) => json(route, deployed()));
  await page.route('**/api/user-apps', (route) => json(route, madeApps()));
  await stubStoreApi(page, { list });
}

/** The pages the handbook shows, in the shape of handbook-screens.ts. */
export const storeShots = () => [
  { name: 'apps', path: '/apps', langs: true },
  { name: 'store-services', path: '/apps?view=services', langs: true },
  { name: 'store-templates', path: '/apps?view=templates', langs: true },
];
