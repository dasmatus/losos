/* A local edge gateway's half of the handbook's pictures
 * (handbook-screens.ts): the Mesh page of a box that joined one, what the
 * gateway answers its own page, and the pages taken of it. */

import type { Page, Route } from 'playwright';

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

const url = 'http://edge.local:8443';

/** GET /api/edge on a box that joined `edge`'s gateway. */
const joined = (edge: object) => ({
  ...edge,
  path: { name: 'office edge', url, source: 'lan', tunnel: 'edge.local:2333' },
  manage: { candidate: { name: 'office edge', url }, refused: null, managedBy: url, active: true },
});

const boxes = {
  boxes: [
    { id: 'mattbox', hostname: 'mattbox', seenAgoSecs: 9, managed: true },
    { id: 'design-box', hostname: 'design-box', seenAgoSecs: 420, managed: true },
    { id: 'reception', hostname: 'reception', seenAgoSecs: 4, managed: false },
  ],
};

const steps = [
  { id: 'mattbox', state: 'inStep', message: null, own: true },
  { id: 'design-box', state: 'offline', message: null, own: false },
];

/** What the pictured gateway decided for every box, and for mattbox. */
const shared: Record<string, string> = { 'cloud.windows.enable': 'true', 'hardening.usbguard': 'true', 'chat.enable': 'true', 'cloud.trashDays': '30', 'updates.channel': '"weekly"' };
const own: Record<string, string> = { hostName: '"mattbox"' };

interface Option {
  name: string;
  [key: string]: unknown;
}

/** Answer the gateway's own API from the box's option document. */
export async function stubEdgePages(page: Page, document: Option[]): Promise<void> {
  const managed = document.filter((option) => option.managed === true);
  const rows = (decided: Record<string, string>) =>
    managed.map((option) => ({
      ...option,
      set: decided[option.name] ?? shared[option.name] ?? null,
      decided: option.name in decided,
      mixed: false,
    }));
  await page.route('**/manage/api/boxes', (route) => json(route, boxes));
  await page.route('**/manage/api/fleet', (route) => json(route, { options: rows(shared), boxes: steps }));
  await page.route('**/manage/api/fleet/**', (route) => json(route, { options: rows(own) }));
  await page.route('**/manage/api/gateway**', (route) =>
    route.fulfill({ status: 404, contentType: 'application/json', body: '{"error":"no such route"}' }),
  );
  // A page opened with ?new is a gateway's that nobody has set up.
  await page.route('**/manage/api/sign-in', (route) => {
    const fresh = new URL(page.url()).search === '?new';
    return json(route, { named: !fresh, setup: fresh });
  });
  await page.route('**/manage/api/statistics', (route) => json(route, { available: false }));
}

/** The pictures. `edge` is what a box near a local gateway answers. */
export const edgeShots = (edge: object, me: object) => [
  {
    name: 'mesh-manage',
    path: '/mesh',
    edge: joined(edge),
    me: { ...me, managedBy: { url, name: 'office edge' } },
    crop: { selector: '[data-testid="joined-gateway"]', pad: 16 },
    langs: true,
  },
  { name: 'edge-setup', path: '/manage/?new', signedIn: false, me: {}, langs: true },
  { name: 'edge-manage-boxes', path: '/manage/', full: true, langs: true },
  { name: 'edge-manage-settings', path: '/manage/settings', langs: true },
  { name: 'edge-manage-box', path: '/manage/boxes/mattbox', langs: true },
];
