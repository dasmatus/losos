/* A file open in LosOS Cloud's text editor, live over a room, for the checks
 * of what the editor helps with (yaml-help, settings-help). */

import type { Browser, Route } from 'playwright';
import { routeWebSocket } from './harness.ts';
import { yroom } from './yroom.ts';

interface Ground {
  browser: Browser;
  origin: string;
}

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

export async function openCloudFile({ browser, origin }: Ground, name: string, text: string) {
  const room = yroom(text);
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  page.setDefaultTimeout(10_000);
  const me = { name: 'Eva', address: 'eva@kitchen.local' };
  await routeWebSocket(page, /\/cloud\/api\/collab\/ws/, (socket) => room.connect(socket, 'eva'));
  await page.route('**/cloud/api/**', (route) => {
    const asked = new URL(route.request().url()).pathname;
    if (asked.endsWith('/me')) return json(route, { login: 'eva', name: 'Eva', email: '', used: 1, free: 9, product: 'LosOS Cloud' });
    if (asked.endsWith('/collab/doc')) return json(route, { name, owner: 'eva', box: 'kitchen.local', perm: 'edit', remote: false, me });
    return json(route, {});
  });
  await page.goto(`${origin}/cloud/edit/7`);
  await page.locator('.cm-content').getByText(text.split('\n')[0]!).first().waitFor();
  return { page, room };
}
