/* The editors of settings values: the Advanced pane as text, a job's
 * command, a JSON file and the settings of a Store service, over the real document of
 * options (tests/fixtures/options.json) and under the real CSP. The answers
 * themselves are held by backend/settings-help-core.
 *
 *   bun tests/settings-help.browser.ts */

import type { Locator, Page, Route } from 'playwright';
import assert from './assert.ts';
import { openCloudFile } from './cloud-file.ts';
import { launch, runner, serve, SHELL_ME } from './harness.ts';
import { openStore, rowOf } from './store-page.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const doc = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();
const box = { node: 'n1', name: 'kitchen', ready: true, vcpus: 4, memory_mib: 8192 };
const answers: Record<string, unknown> = {
  'setup/claim': { claimed: true },
  me: SHELL_ME,
  state: { mode: 'local', sharing: false },
  status: { state: 'idle', progress: 0, message: '' },
  settings: {
    sharingMyStorage: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false, clusterEnable: false, shareCompute: false,
    computeWindowStart: '23:00', computeWindowEnd: '07:00', hardeningMalloc: false, hardeningNosmt: false, hardeningUsbguard: false,
  },
  options: { ...doc, available: true, stray: [], options: doc.options.map((option: object) => ({ ...option, set: null })) },
  jobs: { boxes: [box], jobs: [] },
  'market/jobs': { available: false },
};

interface Opened {
  page: Page;
  applied: string[];
  clean: () => Promise<void>;
}

async function open(path: string): Promise<Opened> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const applied: string[] = [];
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (event) => window.__violations.push(event.violatedDirective));
    window.localStorage.setItem('losos-tour', 'seen');
    window.localStorage.setItem('losos-settings-folds', 'open');
  });
  await page.route('**/api/**', (route: Route) => {
    const asked = new URL(route.request().url()).pathname.replace(/^\/api\//, '');
    if (asked === 'apply') applied.push(route.request().postData() ?? '');
    return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(answers[asked] ?? {}) });
  });
  page.setDefaultTimeout(10_000);
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  const clean = async (): Promise<void> => {
    assert.deepEqual(errors, [], 'page errors');
    assert.deepEqual(await page.evaluate(() => window.__violations), [], 'CSP violations');
    await page.close();
  };
  return { page, applied, clean };
}

const editor = (page: Page) => page.locator('.cm-content');
const list = (page: Page) => page.locator('.cm-tooltip-autocomplete');
const row = (page: Page, name: string): Locator =>
  list(page).locator('li').filter({ has: page.locator('.cm-completionLabel').getByText(name, { exact: true }) });
const shot = async (page: Page, name: string): Promise<void> => {
  if (Bun.env.SCREENSHOTS !== undefined) await page.screenshot({ path: `${Bun.env.SCREENSHOTS}/${name}.png` });
};

async function asText(): Promise<Opened> {
  const opened = await open('/settings/advanced');
  await opened.page.getByRole('radio', { name: 'Text', exact: true }).click();
  await editor(opened.page).getByText('losos.hostName').waitFor();
  return opened;
}

/** Puts the cursor on a new line after the box's name. */
async function newLine(page: Page): Promise<void> {
  await editor(page).locator('.cm-line').filter({ hasText: 'losos.hostName' }).click();
  await page.keyboard.press('End');
  await page.keyboard.press('Enter');
}

console.log('admin-ui settings help checks');

await check('the settings as text offer every option by name, and Apply sends what was written', async () => {
  const { page, applied, clean } = await asText();
  await newLine(page);
  await page.keyboard.type('losos.logs.jour', { delay: 15 });
  await row(page, 'losos.logs.journalMaxUse').waitFor();
  await shot(page, 'advanced-text');
  await row(page, 'losos.logs.journalMaxUse').click();
  await page.keyboard.type('2G');
  await shot(page, 'advanced-text-written');
  await page.getByTestId('advanced-text-take').click();
  await page.locator('[data-option="logs.journalMaxUse"]').waitFor();
  await page.getByRole('button', { name: 'Apply', exact: true }).click();
  await page.waitForTimeout(300);
  assert.equal(applied.length, 1);
  assert.match(applied[0]!, /losos\.logs\.journalMaxUse = "2G";/);
  await clean();
});

await check('a value the box would refuse is underlined and cannot be taken over', async () => {
  const { page, clean } = await asText();
  await newLine(page);
  await page.keyboard.type('losos.gpu.enable = 3;', { delay: 5 });
  await editor(page).locator('.cm-flaw').first().waitFor();
  assert.equal(await page.getByTestId('advanced-text-take').isDisabled(), true);
  await clean();
});

await check('the command of a job offers the programs of a shell and marks an open quote', async () => {
  const { page, clean } = await open('/settings/mesh');
  await page.getByRole('button', { name: 'Run a job', exact: true }).click();
  await page.getByRole('dialog').getByLabel('Command').click();
  await page.keyboard.type('ls /etc | gre', { delay: 15 });
  await row(page, 'grep').waitFor();
  await shot(page, 'job-command');
  const listed = (await list(page).boundingBox())!;
  assert.ok(await page.evaluate(([x, y]) => {
    const deep = (root: Document | ShadowRoot): Element | null => {
      const hit = root.elementFromPoint(x!, y!);
      return hit?.shadowRoot && hit.shadowRoot !== root ? deep(hit.shadowRoot) : hit;
    };
    return deep(document)?.closest('.cm-tooltip-autocomplete') !== null;
  }, [listed.x + listed.width - 8, listed.y + listed.height - 12]), 'the dialog cuts the list');
  await row(page, 'grep').click();
  await page.keyboard.type(' "root');
  await page.keyboard.press('Delete');
  await editor(page).locator('.cm-flaw').first().waitFor();
  await clean();
});

await check('a Store service suggests its own settings and says which it cannot take', async () => {
  const { page, clean } = await openStore({ browser, origin }, { view: 'services' });
  await rowOf(page, 'Syncthing').getByTestId('store-install').click();
  await page.getByTestId('store-service-config-add').click();
  const key = page.getByTestId('store-service-config-key');
  const known = page.locator(`datalist[id="${await key.getAttribute('list')}"] option`);
  const names = await known.evaluateAll((options) => options.map((option) => (option as HTMLOptionElement).value));
  assert.ok(names.includes('port') && names.includes('TZ'), names.join());
  await key.fill('port');
  await page.getByTestId('store-service-config-value').fill('99999');
  await page.getByText('Must be a number from 1 to 65535.').waitFor();
  await shot(page, 'store-service');
  await clean();
});

await check('a JSON file in LosOS Cloud offers the names its other entries have, and marks a missing comma', async () => {
  const { page, room } = await openCloudFile(
    { browser, origin },
    'boxes.json',
    '[\n  { "name": "kitchen", "address": "10.0.0.4" },\n  { "name": "loft" }\n]\n',
  );
  await page.locator('.cm-lineNumbers').waitFor();
  await editor(page).getByText('"loft"').click();
  await page.keyboard.press('End');
  for (const _ of ' }') await page.keyboard.press('ArrowLeft');
  await page.keyboard.type(', "add', { delay: 15 });
  await row(page, 'address').waitFor();
  await shot(page, 'cloud-json');
  await page.keyboard.press('Escape');
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.type('{"a": 1 "b": 2', { delay: 10 });
  await editor(page).locator('.cm-flaw').first().waitFor();
  await page.close();
  room.close();
});

await browser.close();
await closeServer();
finish();
