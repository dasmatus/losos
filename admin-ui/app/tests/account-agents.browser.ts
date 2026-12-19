/* Your account › AI tools (src/screens/settings/agents-section.tsx): what
 * the person's AI tools may do through the LosOS companion.
 *
 * What is checked: the section shows the person's grants from
 * `GET /api/agents/grants` and sends each switch as its own change; the
 * administrator row is there only for an administrator; the spare key,
 * which has no grants, sees no section; a refused change says so. The real
 * dist/ bundle under the real policy, the routes stubbed with page.route(). */

import type { Locator, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { toursSeen } from './tours-seen';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const settingsDoc = {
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

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/* React Aria's switch keeps its input under the label: click the label. */
const flip = (scope: Locator, name: string) =>
  scope.locator('[data-slot="switch"]').filter({ has: scope.page().getByRole('switch', { name, exact: true }) }).click();

/* Wait for a switch to read `on`. */
async function reads(scope: Locator, name: string, on: boolean) {
  for (let tries = 0; tries < 50; tries += 1) {
    if ((await scope.getByRole('switch', { name, exact: true }).isChecked()) === on) return;
    await scope.page().waitForTimeout(100);
  }
  assert.fail(`${name} never read ${on}`);
}

interface OpenOptions {
  admin?: boolean;
  spareKey?: boolean;
  refuse?: boolean;
}

/* Eva on her Account pane; `admin` makes her an administrator, `spareKey`
 * signs in with the spare key, `refuse` has the box turn every change down. */
async function open({ admin = false, spareKey = false, refuse = false }: OpenOptions = {}) {
  const context = await toursSeen(await browser.newContext({ viewport: { width: 1280, height: 900 } }));
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  const grants = { write: false, admin: false, secure: false };
  const posts: unknown[] = [];

  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(
      route,
      200,
      spareKey
        ? { admin: true, spareKey: true, sections: [], standalone: true }
        : { name: 'eva', displayName: 'Eva Novak', groups: ['losos-account'], admin, spareKey: false, sections: ['account'], standalone: true, locked: [] },
    ),
  );
  await page.route('**/api/account', (route) =>
    spareKey
      ? json(route, 409, { error: 'the spare key has no account of its own' })
      : json(route, 200, {
          name: 'eva',
          displayName: 'Eva Novak',
          email: 'eva@mattbox.local',
          factors: { app: false, passkeys: [] },
          passwordSetAt: null,
          passwordExpiresAt: null,
          rules: { twoFactor: false, passwordDays: 0 },
          locked: [],
        }),
  );
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, settingsDoc));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/profiles/eva', (route) =>
    json(route, 200, { name: 'eva', displayName: 'Eva Novak', pronouns: '', about: '', accent: 'violet', accentChosen: false, picture: null, banner: null }),
  );
  await page.route('**/api/agents/grants', (route) => {
    if (spareKey) return json(route, 403, { error: 'only a person grants their AI tools' });
    if (route.request().method() === 'GET') return json(route, 200, grants);
    const change = JSON.parse(route.request().postData() ?? '{}') as Partial<typeof grants>;
    posts.push(change);
    if (refuse) return json(route, 500, { error: 'the grants were not kept' });
    Object.assign(grants, change);
    return json(route, 200, grants);
  });
  await page.goto(origin + '/settings/account', { waitUntil: 'networkidle' });
  return { page, context, errors, posts, grants };
}

await check('each switch sends its own change, and the box keeps it', async () => {
  const { page, context, errors, posts, grants } = await open();
  const section = page.getByTestId('account-agents');
  await section.waitFor();
  assert.equal(await section.locator('[data-option="agents-admin"]').count(), 0);
  await reads(section, 'Let AI tools change things', false);
  await flip(section, 'Let AI tools change things');
  await reads(section, 'Let AI tools change things', true);
  await flip(section, 'Let AI tools into SDSMM');
  await reads(section, 'Let AI tools into SDSMM', true);
  assert.deepEqual(posts, [{ write: true }, { secure: true }]);
  assert.deepEqual(grants, { write: true, admin: false, secure: true });
  assert.deepEqual(errors, []);
  await context.close();
});

await check('an administrator gets the administrator row', async () => {
  const { page, context } = await open({ admin: true });
  const section = page.getByTestId('account-agents');
  await section.waitFor();
  await flip(section, 'Let AI tools use administrator pages');
  await reads(section, 'Let AI tools use administrator pages', true);
  await context.close();
});

await check('a refused change says so', async () => {
  const { page, context } = await open({ refuse: true });
  const section = page.getByTestId('account-agents');
  await flip(section, 'Let AI tools change things');
  await section.getByText('The box did not keep that. Try again.').waitFor();
  await context.close();
});

await check('the spare key has no grants and no section', async () => {
  const { page, context } = await open({ spareKey: true });
  await page.waitForTimeout(500);
  assert.equal(await page.getByTestId('account-agents').count(), 0);
  await context.close();
});

await browser.close();
await closeServer();
finish();
