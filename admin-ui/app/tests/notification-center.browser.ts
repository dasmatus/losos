/* The bell at the foot of the sidebar and the durable history behind it.
 *
 * The corner is covered by toasts.browser.ts: status and confirmation toasts
 * live top right, settle each other and leave. This file covers the other
 * half: the bell opens a list and nothing else, the list keeps the events
 * after reload, filters and restore never delete an entry, and Do not disturb
 * moves new events into that list instead of the corner. Both are driven
 * through the real bundle with the API stubbed, and the events come from a
 * real apply — not from calling the store from the test.
 *
 * Same arrangement as the other browser files: real dist/, page.route(),
 * one process per file. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { type Page, type Route } from 'playwright';

const TOKEN = 'a'.repeat(64);
const KEY = 'losos.notificationCentre.v1';
const { origin, close: closeServer } = await serve();
const browser = await launch();
const { check, finish } = runner();

const SETTINGS = {
  sharingMyStorage: false,
  hostName: 'mattbox',
  gpuEnable: false,
  proxyEnable: false,
  clusterEnable: false,
  shareCompute: false,
  computeWindowStart: '23:00',
  computeWindowEnd: '07:00',
  hardeningApparmor: false,
  hardeningMalloc: false,
  hardeningNosmt: false,
  hardeningUsbguard: false,
};
const STORAGE = { totalBytes: 480 * 1024 ** 3, usedBytes: 120 * 1024 ** 3, lentBytes: 0, reserveBytes: 110 * 1024 ** 3 };
const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Entry {
  id: string;
  title: string;
  description?: string;
  source: 'assistant' | 'person' | 'system';
  tone: 'info' | 'success' | 'error';
  at: number;
  read: boolean;
  dismissed: boolean;
  queued: boolean;
}
interface Stored {
  entries: Entry[];
  dnd: boolean;
}

const entry = (id: string, title: string, source: Entry['source'], at: number, flags: Partial<Entry> = {}): Entry => ({
  id,
  title,
  source,
  tone: 'info',
  at,
  read: false,
  dismissed: false,
  queued: false,
  ...flags,
});

/* A claimed box, signed in with the spare key. `stored` is written before
 * the app loads, as a reload of an existing browser would already have it. */
async function open({
  path = '/settings/network',
  stored = { entries: [], dnd: false },
  statuses = [
    { state: 'building', progress: 0, message: '', job: 'job-1' },
    { state: 'done', progress: 100, message: '', job: 'job-1' },
  ],
}: {
  path?: string;
  stored?: Stored;
  statuses?: Array<{ state: string; progress: number; message: string; job: string }>;
} = {}) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  const queue = [...statuses];
  const applies: (string | null)[] = [];

  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, SETTINGS));
  await page.route('**/api/storage', (route) => json(route, 200, STORAGE));
  await page.route('**/api/status', (route) => {
    if (applies.length === 0) return json(route, 200, { state: 'idle', progress: 0, message: '' });
    return json(route, 200, queue.length > 1 ? queue.shift() : queue[0]);
  });
  await page.route('**/api/apply', (route) => {
    applies.push(route.request().postData());
    return json(route, 200, { job: 'job-1' });
  });
  await page.addInitScript(
    ({ t, k, s }: { t: string; k: string; s: Stored }) => {
      window.sessionStorage.setItem('losos-token', t);
      // Seed only once: a reload must read the state the app wrote, not this.
      if (window.localStorage.getItem(k) === null) window.localStorage.setItem(k, JSON.stringify(s));
    },
    { t: TOKEN, k: KEY, s: stored },
  );
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return {
    page,
    errors,
    applies,
    // A reload asks /api/status again; give the next apply its own script.
    resetStatus: () => {
      queue.length = 0;
      queue.push(...statuses);
    },
  };
}

const bell = (page: Page) => page.getByTestId('notification-bell');
const panel = (page: Page) => page.getByTestId('notification-panel');
const corner = (page: Page) => page.locator('[data-sonner-toast], [data-toast]');
const recorded = async (page: Page): Promise<Stored> =>
  JSON.parse(await page.evaluate((k: string) => window.localStorage.getItem(k) ?? 'null', KEY)) as Stored;

async function applyARename(page: Page) {
  await page.getByLabel('This box is called').fill('fishbox');
  await page.getByRole('button', { name: 'Apply', exact: true }).click();
}

console.log('admin-ui notification centre checks');

await check('the bell opens a history beside the avatar, grouped by day, and raises no toast', async () => {
  const now = Date.now();
  const today = (() => {
    const date = new Date(now);
    date.setHours(0, 0, 0, 0);
    return date.getTime();
  })();
  const { page, errors } = await open({
    stored: {
      dnd: false,
      entries: [
        // Never before midnight: in the first half hour of a day, "half an
        // hour ago" is yesterday.
        entry('today-assistant', 'Assistant answered', 'assistant', Math.max(today, now - 10 * 60_000)),
        entry('today-person', 'New message', 'person', Math.max(today, now - 30 * 60_000), { description: 'Chat: matus: hello' }),
        entry('yesterday-system', 'Changes applied', 'system', today - 12 * 60 * 60_000, { read: true }),
        entry('earlier-system', 'Copied', 'system', today - 5 * 24 * 60 * 60_000, { read: true }),
      ],
    },
  });
  const trigger = bell(page);
  await trigger.waitFor();
  assert.equal(await corner(page).count(), 0, 'the history itself put something in the corner');
  assert.match((await trigger.getAttribute('aria-label')) ?? '', /2 unread notifications/);
  assert.equal(await page.getByTestId('notification-unread-count').innerText(), '2');

  const footer = await page.locator('aside, nav').last().innerText().catch(() => '');
  assert.ok(footer.length > 0, 'the sidebar did not render');
  await trigger.click();
  const box = panel(page);
  await box.waitFor();
  assert.equal(await corner(page).count(), 0, 'opening the bell raised a toast');
  for (const group of ['today', 'yesterday', 'earlier']) {
    assert.equal(await box.locator(`[data-notification-group="${group}"]`).count(), 1, `${group} is missing`);
  }
  assert.equal(await box.locator('[data-notification-entry]').count(), 4);
  assert.equal(await box.locator('[data-notification-entry][data-unread]').count(), 2);
  assert.match(await box.locator('[data-notification-entry="today-assistant"]').innerText(), /Assistant/);
  assert.match(await box.locator('[data-notification-entry="today-person"]').innerText(), /From a person/);

  // Above the bell, not over it, with a pointer at the bell.
  const triggerBox = await trigger.boundingBox();
  const boxBox = await box.boundingBox();
  assert.ok(triggerBox !== null && boxBox !== null, 'the bell or the panel has no box');
  assert.ok(boxBox.y + boxBox.height <= triggerBox.y + 2, 'the panel did not open above the bell');
  assert.equal(await box.locator(':scope > div[aria-hidden="true"]').count(), 1, 'no arrow at the bell');
  assert.deepEqual(errors, []);
  await page.close();
});

await check('filters, mark all read, dismiss and restore keep every entry and survive a reload', async () => {
  const now = Date.now();
  const { page, errors } = await open({
    stored: {
      dnd: false,
      entries: [
        entry('a', 'Changes applied', 'system', now - 1000),
        entry('b', 'Assistant answered', 'assistant', now - 2000),
        entry('c', 'New message', 'person', now - 3000),
        entry('d', 'Copied', 'system', now - 4000, { dismissed: true, read: true }),
      ],
    },
  });
  await bell(page).click();
  const box = panel(page);
  await box.waitFor();

  await box.locator('[data-notification-filter="unread"]').click();
  assert.equal(await box.locator('[data-notification-entry]').count(), 3);
  assert.equal(await box.locator('[data-notification-entry="d"]').count(), 0, 'a dismissed entry appeared under Unread');
  await box.locator('[data-notification-filter="dismissed"]').click();
  assert.equal(await box.locator('[data-notification-entry]').count(), 1);
  assert.match(await box.locator('[data-notification-entry="d"]').innerText(), /Dismissed/);

  // Restore brings the entry back unread; it was never deleted.
  await box.locator('[data-notification-entry="d"] [data-row-action="restore"]').click();
  assert.equal(await box.locator('[data-notification-entry]').count(), 0, 'the restored entry stayed under Dismissed');
  await box.locator('[data-notification-filter="all"]').click();
  assert.equal(await box.locator('[data-notification-entry]').count(), 4);
  assert.equal(await box.locator('[data-notification-entry="d"][data-unread]').count(), 1, 'restore did not make it unread');

  await box.locator('[data-action="mark-all-read"]').click();
  assert.equal(await page.getByTestId('notification-unread-count').count(), 0, 'the badge stayed after mark all read');
  assert.equal(await box.locator('[data-notification-entry][data-unread]').count(), 0);
  assert.equal(await box.locator('[data-notification-entry]').count(), 4, 'mark all read removed an entry');

  await page.reload({ waitUntil: 'networkidle' });
  assert.equal(await page.getByTestId('notification-unread-count').count(), 0, 'read state did not survive reload');
  await bell(page).click();
  await panel(page).waitFor();
  assert.equal(await panel(page).locator('[data-notification-entry]').count(), 4, 'history did not survive reload');
  assert.deepEqual(errors, []);
  await page.close();
});

await check('do not disturb queues a real apply in the history instead of the corner, and off restores the corner', async () => {
  const { page, errors, applies, resetStatus } = await open({ stored: { dnd: true, entries: [] } });
  await applyARename(page);
  assert.equal(applies.length, 1);
  // The outcome arrives on the next status poll, a little after the status.
  await page.waitForFunction(
    (k: string) => {
      const raw = window.localStorage.getItem(k);
      return raw !== null && (JSON.parse(raw) as Stored).entries.length === 2;
    },
    KEY,
    { timeout: 10000 },
  );
  assert.equal(await corner(page).count(), 0, 'a toast appeared while do not disturb was on');

  const box = panel(page);
  await bell(page).click();
  await box.waitFor();
  assert.equal(await box.locator('[data-notification-state="queued"]').count(), 2, 'both events should be queued');
  const stored = await recorded(page);
  assert.equal(stored.dnd, true);
  assert.equal(stored.entries.length, 2, 'the two apply events were not both kept');
  assert.ok(stored.entries.every((e) => e.queued), 'an event was not marked queued');
  const titles = stored.entries.map((e) => e.title);
  assert.ok(titles.includes('Applying your changes') && titles.includes('Changes applied'), `unexpected events: ${titles.join(', ')}`);

  // Switch it off in the same menu; the next apply uses the original corner.
  // React Aria puts the switch input under a visually hidden layer; the
  // label is the thing a person clicks.
  await page.getByTestId('notification-dnd').click();
  assert.equal((await recorded(page)).dnd, false);
  await page.reload({ waitUntil: 'networkidle' });
  assert.equal((await recorded(page)).dnd, false, 'do not disturb did not survive reload');
  resetStatus();

  await applyARename(page);
  const status = page.locator('[data-sonner-toast]').filter({ hasText: 'Applying your changes' });
  await status.waitFor();
  const done = page.locator('[data-toast]').filter({ hasText: 'Changes applied' });
  await done.waitFor({ timeout: 10000 });
  assert.equal(await done.getAttribute('data-tone'), 'success');
  const after = await recorded(page);
  assert.equal(after.entries.length, 4, 'the live apply was not recorded in the history');
  assert.ok(after.entries.slice(0, 2).every((e) => !e.queued), 'a new live event was marked queued');
  assert.deepEqual(errors, []);
  await page.close();
});

await browser.close();
await closeServer();
finish();
