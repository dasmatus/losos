/* Settings → Storage → Add a disk: only blank disks can be picked, the
 * warning is on screen, the button stays off until the disk's name is typed
 * back exactly, and the box's refusal is shown rather than swallowed. Same
 * arrangement as advanced.browser.ts: dist/ bundle, API stubbed, admin CSP. */

import { type Page, type Route } from 'playwright';

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const TOKEN = 'a'.repeat(64);
const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const SETTINGS = {
  sharingMyStorage: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false,
  clusterEnable: false, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00',
  hardeningApparmor: false, hardeningMalloc: false, hardeningNosmt: false, hardeningUsbguard: false,
};

const DISKS = [
  { path: '/dev/vdb', name: 'vdb', sizeBytes: 500_107_862_016, model: 'Samsung SSD 870', serial: 'S1', blank: true, reason: null },
  { path: '/dev/vdc', name: 'vdc', sizeBytes: 250_059_350_016, model: 'WD Blue', serial: 'S2', blank: false, reason: 'It has a filesystem on it (ext4), so it is not blank.' },
  { path: '/dev/vda', name: 'vda', sizeBytes: 1_000_204_886_016, model: 'System disk', serial: 'S0', blank: false, reason: 'The system lives on this disk.' },
];

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

async function open(disks = DISKS, refuse: string | null = null, locale = 'en-US') {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  const adds: unknown[] = [];
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, SETTINGS));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/storage', (route) =>
    json(route, 200, { totalBytes: 500_363_689_984, usedBytes: 140_660_178_944, reserveBytes: 0 }),
  );
  await page.route('**/api/storage/disks', (route) => {
    if (route.request().method() === 'GET') return json(route, 200, { disks });
    adds.push(JSON.parse(route.request().postData() ?? '{}'));
    if (refuse !== null) return json(route, 400, { error: refuse });
    return json(route, 200, {
      added: '/dev/vdb',
      grow: { grew: true, beforeBytes: 500_363_689_984, afterBytes: 1_000_471_552_000, claimedBytes: 500_107_862_016 },
    });
  });
  await page.addInitScript((t: string) => window.sessionStorage.setItem('losos-token', t), TOKEN);
  await page.goto(origin + '/settings/storage', { waitUntil: 'networkidle' });
  return { page, errors, adds };
}

const dialog = (page: Page) => page.getByRole('dialog');
const launcher = (page: Page) => page.getByRole('button', { name: 'Add a disk…' });

console.log('admin-ui add disk browser checks');

await check('only blank disks can be picked; the others say why they are not offered', async () => {
  const { page, errors } = await open();
  await launcher(page).click();
  await dialog(page).getByTestId('add-disk-warning').getByText('Everything on the disk you pick is erased').waitFor();
  const blank = dialog(page).getByTestId('add-disk-blank');
  await blank.waitFor();
  assert.equal(await blank.locator('input[type=radio]').count(), 1, 'exactly the blank disk is a choice');
  assert.ok((await blank.innerText()).includes('vdb'));
  const others = await dialog(page).getByTestId('add-disk-others').innerText();
  assert.ok(others.includes('filesystem on it') && others.includes('The system lives on this disk.'), others);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('the button stays off until the disk name is typed exactly, then one POST is sent', async () => {
  const { page, adds } = await open();
  await launcher(page).click();
  const confirm = dialog(page).getByRole('button', { name: 'Erase and add disk' });
  assert.ok(await confirm.isDisabled(), 'on before a disk is picked');
  await dialog(page).getByRole('radio').check();
  assert.ok(await confirm.isDisabled(), 'on before the name is typed');
  const field = dialog(page).getByRole('textbox');
  await field.fill('vd');
  assert.ok(await confirm.isDisabled(), 'on for part of the name');
  await field.fill('VDB');
  assert.ok(await confirm.isDisabled(), 'on for the wrong case');
  await field.fill('vdb');
  assert.ok(!(await confirm.isDisabled()));
  await confirm.click();
  await page.getByText('Storage grown').first().waitFor({ timeout: 5000 }).catch(() => undefined);
  await page.waitForTimeout(300);
  assert.deepEqual(adds, [{ path: '/dev/vdb', confirm: 'vdb' }]);
  assert.equal(await dialog(page).count(), 0, 'the dialog closes after a success');
  await page.close();
});

await check("the box's refusal is shown and the dialog stays open", async () => {
  const sentence = 'That disk changed since the list was made, so it was not touched.';
  const { page } = await open(DISKS, sentence);
  await launcher(page).click();
  await dialog(page).getByRole('radio').check();
  await dialog(page).getByRole('textbox').fill('vdb');
  await dialog(page).getByRole('button', { name: 'Erase and add disk' }).click();
  await dialog(page).getByTestId('add-disk-refusal').getByText(sentence).waitFor();
  await page.close();
});

await check('with no blank disk it says so and offers nothing to pick', async () => {
  const { page } = await open(DISKS.filter((d) => !d.blank));
  await launcher(page).click();
  await dialog(page).getByTestId('add-disk-none').waitFor();
  assert.equal(await dialog(page).getByRole('radio').count(), 0);
  assert.ok(await dialog(page).getByRole('button', { name: 'Erase and add disk' }).isDisabled());
  await page.close();
});

for (const locale of ['sk-SK', 'de-DE']) {
  await check(`the dialog opens in ${locale} without errors`, async () => {
    const { page, errors } = await open(DISKS, null, locale);
    await page.locator('main button', { hasText: /…$/ }).last().click();
    await dialog(page).getByTestId('add-disk-warning').waitFor();
    assert.deepEqual(errors, []);
    await page.close();
  });
}

await browser.close();
await closeServer();
finish();
