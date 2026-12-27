/* Settings › Security › Open the disk only at home
 * (src/screens/settings/unlock-server-section.tsx), over /api/unlock-server.
 *
 * What is checked: the form sends what was typed, and the row then says the
 * box has to restart; a server the box refuses names the reason and keeps
 * what was typed; a server in use can be turned off; a server from the
 * install is shown with nothing to change; a box without a TPM has no
 * section; and unsaved edits on the pane hold the buttons.
 *
 * LOSOS_SHOTS=<dir> saves the section there, for the PR. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Page, Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const shots: string | undefined = Bun.env.LOSOS_SHOTS;

enum Server {
  Url = 'http://192.168.1.1:7500',
  Thumbprint = 'x3ZDsT7uAzTcJiJ9qZ7f0wJ8Kq0pEJ2O5b5b7l7XyZk',
}

interface View {
  available: boolean;
  installed: string[];
  url: string | null;
  thumbprint: string | null;
  inUse: boolean;
}

/** What the box answers before anybody chose a server. */
function off(): View {
  return { available: true, installed: [], url: null, thumbprint: null, inUse: false };
}

function settings() {
  return { sharingMyStorage: false, hostName: 'attic', computeWindowStart: '23:00', computeWindowEnd: '07:00', hardeningUsbguard: false };
}

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

async function open(first: View, refusal?: string) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 1200 }, locale: 'en-US' });
  const page = await context.newPage();
  const sent: unknown[] = [];
  let view = first;
  let job: string | undefined;
  let polls = 0;
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, 200, { name: 'eva', displayName: 'Eva', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], standalone: true }),
  );
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, settings()));
  await page.route('**/api/status', (route) => {
    if (job !== undefined) polls += 1;
    const state = job === undefined ? 'idle' : polls < 2 ? 'building' : 'done';
    return json(route, 200, { state, job, progress: 100, message: '' });
  });
  await page.route('**/api/unlock-server', (route) => {
    const method = route.request().method();
    if (method === 'GET') return json(route, 200, view);
    sent.push(method === 'POST' ? route.request().postDataJSON() : method);
    if (refusal !== undefined) return json(route, 400, { error: refusal });
    view = method === 'POST' ? { ...off(), url: Server.Url, thumbprint: Server.Thumbprint } : off();
    job = 'job-1';
    return json(route, 200, { job, commit: null });
  });
  await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
  await page.goto(origin + '/settings/security', { waitUntil: 'networkidle' });
  return { page, context, sent, section: page.getByTestId('unlock-server') };
}

async function shoot(page: Page, name: string): Promise<void> {
  if (shots) await page.getByTestId('unlock-server').screenshot({ path: `${shots}/${name}.png` });
}

async function fill(page: Page): Promise<void> {
  await page.getByLabel('Server address').fill(` ${Server.Url} `);
  await page.getByLabel('Thumbprint').fill(Server.Thumbprint);
}

await check('a server is sent as typed, and waits for a restart', async () => {
  const { page, context, sent, section } = await open(off());
  const button = section.getByRole('button', { name: 'Turn on' });
  assert.ok(await button.isDisabled(), 'on with nothing typed');
  assert.match(await section.innerText(), /recovery code/);
  await shoot(page, 'unlock-server-off');
  await fill(page);
  await button.click();
  const chosen = section.getByTestId('unlock-server-chosen');
  await chosen.waitFor({ timeout: 15_000 });
  assert.deepEqual(sent, [{ url: Server.Url, thumbprint: Server.Thumbprint }]);
  assert.match(await chosen.innerText(), /Restart needed/);
  await shoot(page, 'unlock-server-waiting');
  await context.close();
});

await check('a refused server names the reason and keeps what was typed', async () => {
  const why = 'no Tang server with that thumbprint answered at http://192.168.1.1:7500';
  const { page, context, section } = await open(off(), why);
  await fill(page);
  await section.getByRole('button', { name: 'Turn on' }).click();
  await page.getByText(why).first().waitFor();
  assert.equal(await page.getByLabel('Thumbprint').inputValue(), Server.Thumbprint);
  await context.close();
});

await check('a server in use says so and can be turned off', async () => {
  const { page, context, sent, section } = await open({ ...off(), url: Server.Url, thumbprint: Server.Thumbprint, inUse: true });
  await section.getByText('The disk opens only with this server').waitFor();
  await shoot(page, 'unlock-server-on');
  await section.getByRole('button', { name: 'Turn off' }).click();
  await section.getByTestId('unlock-server-form').waitFor({ timeout: 15_000 });
  assert.deepEqual(sent, ['DELETE']);
  await context.close();
});

await check('a server from the install is shown with nothing to change', async () => {
  const { context, section } = await open({ ...off(), installed: ['http://tang.lan:7500'] });
  await section.getByText('http://tang.lan:7500').waitFor();
  assert.equal(await section.getByRole('button', { name: /Turn/ }).count(), 0);
  await context.close();
});

await check('a box without a TPM has no section', async () => {
  const { page, context, section } = await open({ ...off(), available: false });
  await page.getByText('Ignore USB devices plugged in later').waitFor();
  assert.equal(await section.count(), 0);
  await context.close();
});

await check('unsaved edits hold the button', async () => {
  const { page, context, section } = await open(off());
  await fill(page);
  await page.getByRole('switch', { name: /Ignore USB/ }).press('Space');
  await section.getByText('Apply or discard your other changes first.').waitFor();
  assert.ok(await section.getByRole('button', { name: 'Turn on' }).isDisabled());
  await context.close();
});

await browser.close();
await closeServer();
finish();
