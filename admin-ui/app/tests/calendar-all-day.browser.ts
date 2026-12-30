/* An all-day event in Calendar's week, one of them a video call: each is
 * drawn above the hours by its name, and the page raises no error. */
import type { Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, SHELL_ME, shellRoutes } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

const allDay = (id: string, summary: string, call?: string) => ({
  id, calendar: 'personal', uid: `${id}@test`, summary, start: '2026-10-22', end: '2026-10-23',
  zone: 'Europe/Bratislava', allDay: true, repeats: false, attendees: [], alarms: [], readOnly: false, etag: `"${id}"`, call,
});

await check('the week draws all-day events, a video call among them', async () => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, timezoneId: 'Europe/Bratislava', locale: 'en-US' });
  await context.clock.setFixedTime(new Date('2026-10-22T09:30:00+02:00'));
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await shellRoutes(page, { ...SHELL_ME, shared: ['contacts', 'calendar', 'chat'] });
  await page.route('**/cloud/api/calendar/**', (route) =>
    new URL(route.request().url()).pathname.endsWith('/calendars')
      ? json(route, 200, { calendars: [{ uri: 'personal', name: 'Personal', color: '#2563eb', count: 2, readOnly: false }] })
      : json(route, 200, { events: [allDay('a1', 'School holiday'), allDay('a2', 'Open house', 'video')] }));
  await page.goto(`${origin}/calendar`, { waitUntil: 'networkidle' });
  const call = page.getByRole('button', { name: /Open house, video call/ });
  await call.waitFor({ timeout: 5000 });
  await call.locator('svg').waitFor({ timeout: 5000 });
  await page.getByRole('button', { name: /School holiday/ }).getByText('School holiday', { exact: true }).first().waitFor();
  assert.deepEqual(errors, [], 'uncaught errors on the calendar page');
  await context.close();
});

await browser.close();
await close();
finish();
