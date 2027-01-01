/* Text fields that suggest values (src/components/ui/suggest-input.tsx): the
 * pronouns in Settings › Your account and the setting names of a Store
 * service. The list is ours, stands under its field, and any other text can
 * still be typed. */

import { Glob } from 'bun';
import type { Locator, Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';
import { openStore, rowOf } from './store-page.ts';
import { toursSeen } from './tours-seen.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const eva = { name: 'eva', displayName: 'Eva', groups: ['losos-admins'], admin: true, spareKey: false, sections: ['account'], shared: [], standalone: true, locked: [] };
const profile = { name: 'eva', displayName: 'Eva', pronouns: '', about: '', accent: 'teal', accentChosen: true, picture: null, banner: null };
const account = {
  name: 'eva', displayName: 'Eva', email: 'eva@mattbox.local', factors: { app: false, passkeys: [] },
  passwordSetAt: 1, passwordExpiresAt: null, rules: { twoFactor: false, passwordDays: 0 }, locked: [],
};

const settings = {
  sharingMyStorage: true, sharingLocally: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false,
  clusterEnable: true, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00',
  hardeningMalloc: false, hardeningNosmt: false, hardeningUsbguard: false,
};
const answers = {
  account, settings, 'profiles/eva': profile,
  state: { mode: 'local', sharing: false }, status: { state: 'idle', progress: 0, message: '' },
};

async function openAccount(width: number): Promise<{ page: Page; field: Locator; clean: () => Promise<void> }> {
  const page = await browser.newPage({ viewport: { width, height: 900 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  page.setDefaultTimeout(10_000);
  await toursSeen(page);
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (event) => window.__violations.push(event.violatedDirective));
  });
  await shellRoutes(page, eva);
  for (const [path, body] of Object.entries(answers)) {
    await page.route(`**/api/${path}`, (route) => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) }));
  }
  await page.route('**/cloud/api/**', (route) => route.fulfill({ status: 404, body: 'no cloud' }));
  await page.goto(`${origin}/settings/account`, { waitUntil: 'networkidle' });
  const clean = async (): Promise<void> => {
    assert.deepEqual(errors, [], 'page errors');
    assert.deepEqual(await page.evaluate(() => window.__violations), [], 'CSP violations');
    await page.close();
  };
  return { page, field: page.getByTestId('profile-pronouns'), clean };
}

/* A list that fades out is still in the page beside the next one. */
const listOf = (page: Page) => page.locator('[data-slot=suggest-input-list][data-open]');
const offered = (page: Page): Promise<(string | null)[]> =>
  listOf(page).getByRole('option').evaluateAll((rows) => rows.map((row) => row.getAttribute('data-value')));

/** The list touches its field, is as wide, and takes a press at its middle. */
async function under(page: Page, field: Locator): Promise<void> {
  await page.waitForFunction((node) => getComputedStyle(node!).opacity === '1', await listOf(page).elementHandle());
  const [list, from] = [(await listOf(page).boundingBox())!, (await field.boundingBox())!];
  const gap = Math.min(Math.abs(list.y - from.y - from.height), Math.abs(from.y - list.y - list.height));
  assert.ok(gap <= 8, `the list stands ${gap}px from its field`);
  assert.ok(Math.abs(list.x - from.x) <= 1 && Math.abs(list.width - from.width) <= 1, 'the list is not as wide as its field');
  assert.ok(await listOf(page).evaluate((node) => {
    const box = node.getBoundingClientRect();
    return node.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
  }), 'the list is covered');
}

async function shoot(page: Page, name: string): Promise<void> {
  if (Bun.env.SCREENSHOTS !== undefined) await page.screenshot({ path: `${Bun.env.SCREENSHOTS}/${name}.png` });
}

for (const width of [1280, 390]) {
  await check(`${width}px: the pronouns open under their field, and a press takes one`, async () => {
    const { page, field, clean } = await openAccount(width);
    await field.click();
    await listOf(page).waitFor();
    assert.deepEqual(await offered(page), ['she/her', 'he/him', 'they/them']);
    await under(page, field);
    await shoot(page, `pronouns-${width}`);
    await listOf(page).getByText('they/them').click();
    await listOf(page).waitFor({ state: 'detached' });
    assert.equal(await field.inputValue(), 'they/them');
    await clean();
  });
}

await check('the keyboard picks a suggestion, and any other text stays as typed', async () => {
  const { page, field, clean } = await openAccount(1280);
  await field.click();
  await page.keyboard.type('he/');
  await page.waitForFunction(() => document.querySelectorAll('[data-slot=suggest-input-list] [role=option]').length === 2);
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  assert.equal(await field.inputValue(), 'she/her');
  await field.fill('xe/xem');
  await listOf(page).waitFor({ state: 'hidden' });
  await page.keyboard.press('Escape');
  await page.keyboard.press('Escape');
  assert.equal(await field.inputValue(), 'xe/xem', 'Escape emptied the field');
  await page.keyboard.press('Tab');
  assert.equal(await field.inputValue(), 'xe/xem', 'leaving the field changed it');
  await page.locator('[data-testid=profile-save]:not([disabled])').waitFor();
  await clean();
});

await check('a Store setting opens over the dialog, and Escape closes the list before the dialog', async () => {
  const { page, clean } = await openStore({ browser, origin }, { view: 'services' });
  await rowOf(page, 'DocuSeal').getByTestId('store-install').click();
  await page.getByTestId('store-service-config-add').click();
  const field = page.getByTestId('store-service-config-key');
  await field.click();
  await listOf(page).waitFor();
  await under(page, field);
  await shoot(page, 'store-setting');
  await page.keyboard.press('Escape');
  await listOf(page).waitFor({ state: 'detached' });
  assert.equal(await field.isVisible(), true, 'Escape in the list closed the dialog too');
  await field.click();
  await listOf(page).getByText('TZ', { exact: true }).click();
  assert.equal(await field.inputValue(), 'TZ');
  await page.getByTestId('store-service-config-add').click();
  await field.nth(1).click();
  await listOf(page).waitFor();
  assert.equal((await offered(page)).includes('TZ'), false, 'a setting already written is offered again');
  await page.keyboard.press('Escape');
  await listOf(page).waitFor({ state: 'detached' });
  await page.keyboard.press('Escape');
  await field.first().waitFor({ state: 'hidden' });
  await clean();
});

await check('no page uses the list the browser draws', async () => {
  const native: string[] = [];
  for await (const file of new Glob('src/**/*.tsx').scan(`${import.meta.dir}/..`)) {
    if (/<datalist[\s>]/.test((await Bun.file(`${import.meta.dir}/../${file}`).text()).replace(/\/\*[\s\S]*?\*\//g, ''))) native.push(file);
  }
  assert.deepEqual(native, [], 'use SuggestInput (src/components/ui/suggest-input.tsx)');
});

await browser.close();
await closeServer();
finish();
