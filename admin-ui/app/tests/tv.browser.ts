/* The television: a set gets the 10-foot view, a desk does not, and the
 * arrows, Back and Home move a ring you can see. Against dist/, like the
 * other browser checks.
 *
 *   bun run build && bun tests/tv.browser.ts
 *
 * Set TV_ARTIFACTS=1 to also write 1080p, 4K and a short remote recording
 * under /tmp/losos-tv-artifacts.
 */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { stub } from './tv-fixtures.ts';

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

const { origin, close: closeServer } = await serve();
const browser = await launch();
const { check, finish } = runner();
const ARTIFACTS = '/tmp/losos-tv-artifacts';

async function openTv(width: number, height: number, signedIn = true) {
  const page = await browser.newPage({ viewport: { width, height }, deviceScaleFactor: 1 });
  await page.addInitScript(() => {
    (globalThis as { __LOSOS_FORCE_PLATFORM__?: string }).__LOSOS_FORCE_PLATFORM__ = 'tv';
  });
  await stub(page, signedIn);
  await page.goto(origin + '/', { waitUntil: 'networkidle' });
  await page.getByTestId('tv-view').waitFor();
  await page.locator('[data-tv-item="health"]').waitFor();
  return page;
}

await check('a desk stays a desk', async () => {
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 } });
  await stub(page);
  await page.goto(origin + '/', { waitUntil: 'networkidle' });
  await page.getByTestId('desktop').waitFor();
  assert.equal(await page.getByTestId('tv-view').count(), 0);
  if (Bun.env.TV_ARTIFACTS === '1') {
    await Bun.$`mkdir -p ${ARTIFACTS}`;
    await page.screenshot({ path: `${ARTIFACTS}/before-1080p.png` });
  }
  await page.close();
});

await check('a set opens the television by itself', async () => {
  const context = await browser.newContext({
    viewport: { width: 1920, height: 1080 },
    userAgent: 'Mozilla/5.0 (SMART-TV; Linux; Tizen 6.5) AppleWebKit/537.36 Chrome/120.0.0.0',
  });
  const page = await context.newPage();
  await stub(page);
  await page.goto(origin + '/', { waitUntil: 'networkidle' });
  await page.getByTestId('tv-view').waitFor();
  assert.equal(await page.getByTestId('desktop').count(), 0);
  assert.equal(await page.locator('[data-slot="sidebar"]').count(), 0);
  await context.close();
});

await check('Off keeps the desk even on a set', async () => {
  const context = await browser.newContext({
    viewport: { width: 1920, height: 1080 },
    userAgent: 'Mozilla/5.0 (SMART-TV; Linux; Tizen 6.5) AppleWebKit/537.36 Chrome/120.0.0.0',
  });
  const page = await context.newPage();
  await page.addInitScript(() => window.localStorage.setItem('losos-tv', 'off'));
  await stub(page);
  await page.goto(origin + '/', { waitUntil: 'networkidle' });
  await page.getByTestId('desktop').waitFor();
  assert.equal(await page.getByTestId('tv-view').count(), 0);
  await context.close();
});

await check('the ring is visible and the arrows, Back and Home move it', async () => {
  const page = await openTv(1920, 1080);
  const health = page.locator('[data-tv-item="health"]');
  await health.focus();
  const outline = await health.evaluate((el) => getComputedStyle(el).outlineWidth);
  assert.equal(outline, '4px', `the focus ring is ${outline}`);
  const pad = await page.locator('.tv-root').evaluate((el) => parseFloat(getComputedStyle(el).paddingTop));
  assert.ok(pad >= 48, `overscan padding ${pad}px`);
  await page.keyboard.press('ArrowRight');
  assert.equal(await page.evaluate(() => document.activeElement?.getAttribute('data-tv-item')), 'storage');
  await page.keyboard.press('Enter');
  await page.getByTestId('tv-detail').waitFor();
  await page.keyboard.press('Escape');
  await page.getByTestId('tv-home').waitFor();
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('Enter');
  await page.getByTestId('tv-detail').waitFor();
  await page.keyboard.press('Home');
  await page.getByTestId('tv-home').waitFor();
  assert.equal(await page.locator('[data-slot="sidebar"]').count(), 0);
  if (Bun.env.TV_ARTIFACTS === '1') {
    await health.focus();
    await page.screenshot({ path: `${ARTIFACTS}/after-1080p.png` });
  }
  await page.close();
});

await check('4K draws larger type than 1080p, still inside the overscan', async () => {
  const hd = await openTv(1920, 1080);
  const hdSize = await hd.locator('.tv-title').evaluate((el) => parseFloat(getComputedStyle(el).fontSize));
  const hdPad = await hd.locator('.tv-root').evaluate((el) => parseFloat(getComputedStyle(el).paddingLeft));
  await hd.close();
  const uhd = await openTv(3840, 2160);
  const uhdSize = await uhd.locator('.tv-title').evaluate((el) => parseFloat(getComputedStyle(el).fontSize));
  const uhdPad = await uhd.locator('.tv-root').evaluate((el) => parseFloat(getComputedStyle(el).paddingLeft));
  assert.ok(uhdSize > hdSize * 1.5, `4K title ${uhdSize}px should dwarf 1080p ${hdSize}px`);
  assert.ok(uhdPad >= 64, `4K side margin ${uhdPad}px`);
  assert.ok(hdPad >= 64, `1080p side margin ${hdPad}px`);
  if (Bun.env.TV_ARTIFACTS === '1') {
    await uhd.locator('[data-tv-item="health"]').focus();
    await uhd.screenshot({ path: `${ARTIFACTS}/after-4k.png` });
  }
  await uhd.close();
});

await check('Back from sign-in returns home, and a typed character is not Back', async () => {
  const page = await openTv(1920, 1080, false);
  await page.locator('[data-tv-item="storage"]').focus();
  await page.keyboard.press('Enter');
  await page.getByTestId('tv-signin').waitFor();
  const name = page.locator('[data-tv-item="signin-name"]');
  await name.fill('matus');
  await name.press('Backspace');
  await page.getByTestId('tv-signin').waitFor();
  assert.equal(await name.inputValue(), 'matu');
  await name.fill('');
  await page.keyboard.press('Escape');
  await page.getByTestId('tv-home').waitFor();
  await page.close();
});

/* ── The five app screens ────────────────────────────────────────────────── */

const TILES = [
  { id: 'files', test: 'tv-app-files', content: '[data-tv-item^="file-"]' },
  { id: 'photos', test: 'tv-app-photos', content: '[data-tv-item^="photo-"]' },
  { id: 'code', test: 'tv-app-code', content: '[data-tv-item^="repo-"]' },
  { id: 'issues', test: 'tv-app-issues', content: '[data-tv-issue]' },
  { id: 'settings', test: 'tv-app-settings', content: '[data-tv-item^="setting-"]' },
] as const;

/* The screen test id and [data-tv-initial] are both present on the loading
 * panel, so wait for the rows the fetch produced as well: a screen stuck in
 * "Reading from this box…" must fail this check. */
async function waitForContent(page: Page, content: string, app: string): Promise<void> {
  await page.locator(content).first().waitFor();
  const showing = page.locator('.tv-showing').first();
  await showing.waitFor();
  const line = (await showing.textContent()) ?? '';
  const count = Number(line.match(/\d+/)?.[0] ?? '0');
  assert.ok(count > 0, `the ${app} showing line has a positive count: ${line}`);
}

for (const tile of TILES) {
  await check(`the ${tile.id} tile opens an in-shell screen`, async () => {
    const page = await openTv(1920, 1080);
    const open = async () => {
      await page.locator(`[data-tv-item="app-${tile.id}"]`).focus();
      await page.keyboard.press('Enter');
      await page.getByTestId(tile.test).waitFor();
      await waitForContent(page, tile.content, tile.id);
    };
    await open();
    assert.equal(await page.locator('[data-tv-initial]').count(), 1, 'exactly one initial focus target');
    assert.equal(await page.getByTestId('tv-view').count(), 1, 'the shell did not navigate away');
    assert.equal(await page.locator('[data-slot="sidebar"]').count(), 0, 'no desk sidebar');
    if (Bun.env.TV_ARTIFACTS === '1' && (tile.id === 'files' || tile.id === 'issues')) {
      await Bun.$`mkdir -p ${ARTIFACTS}`;
      await page.screenshot({ path: `${ARTIFACTS}/after-${tile.id}-1080p.png` });
    }
    await page.keyboard.press('Escape');
    await page.getByTestId('tv-home').waitFor();
    await open();
    await page.keyboard.press('Home');
    await page.getByTestId('tv-home').waitFor();
    await page.close();
  });
}

await check('the issue board is Jira-like and read only', async () => {
  const page = await openTv(1920, 1080);
  const writes: string[] = [];
  page.on('request', (request) => {
    const url = request.url();
    if (url.includes('/repos/api/v1/tracker') && request.method() !== 'GET') writes.push(`${request.method()} ${url}`);
  });
  await page.locator('[data-tv-item="app-issues"]').focus();
  await page.keyboard.press('Enter');
  await page.getByTestId('tv-app-issues').waitFor();
  const columns = page.locator('[data-tv-column]');
  await columns.first().waitFor();

  const names = await page.locator('.tv-column-title').allTextContents();
  for (const name of ['Todo', 'In Progress', 'Done', 'Canceled']) {
    assert.ok(names.includes(name), `the board names the ${name} column: ${names.join(' | ')}`);
  }
  const cards = page.locator('[data-tv-issue]');
  assert.ok((await cards.count()) >= 4, 'one card per issue');
  const texts = await cards.allTextContents();
  const joined = texts.join(' | ');
  for (const expected of [
    'LOS-1',
    'LOS-2',
    'Restore one folder at a time',
    'Warn when the disk is nearly full',
    'Matus Test',
    'bug',
    'docs',
  ]) {
    assert.ok(joined.includes(expected), `a card shows ${expected}: ${joined}`);
  }
  /* The set's browser picks the locale, so accept any of the three carried
   * translations (src/i18n/tracker.ts) while still insisting they are present. */
  assert.match(joined, /No one|Nikto|Niemand/, 'the unassigned card names a person value');
  assert.match(joined, /Urgent|Naliehavá|Dringend/, 'a priority is translated');
  assert.match(joined, /No priority|Bez priority|Keine Priorität/, 'priority 0 is translated');
  assert.equal(await page.locator('[draggable]').count(), 0, 'nothing can be dragged');
  assert.equal(await page.locator('input').count(), 0, 'no inputs on a read-only board');
  assert.equal(await page.getByRole('button', { name: /new issue/i }).count(), 0, 'no create button');
  assert.deepEqual(writes, [], 'no write went to the tracker');
  await page.close();
});

await check('a board without workflow states falls back to translated categories', async () => {
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: 1 });
  await page.addInitScript(() => {
    (globalThis as { __LOSOS_FORCE_PLATFORM__?: string }).__LOSOS_FORCE_PLATFORM__ = 'tv';
  });
  await stub(page);
  // Registered last: no project carries states, so the model's category
  // fallback names the columns from the existing CATEGORY_NAME map.
  await page.route('**/repos/api/v1/tracker', (route) =>
    json(route, 200, { me: 'matus', projects: [], views: [], people: [], ai: false }),
  );
  await page.goto(origin + '/', { waitUntil: 'networkidle' });
  await page.getByTestId('tv-home').waitFor();
  await page.locator('[data-tv-item="app-issues"]').focus();
  await page.keyboard.press('Enter');
  await page.getByTestId('tv-app-issues').waitFor();
  // The screen shows before the board's tracker answer is drawn: wait for
  // the last column rather than reading the titles at once.
  await page.locator('.tv-column-title').nth(4).waitFor();
  const names = await page.locator('.tv-column-title').allTextContents();
  assert.equal(names.length, 5, 'all five category buckets are on the board');
  assert.match(names[0] ?? '', /Backlog|Zásobník/);
  assert.match(names[1] ?? '', /To do|Zu erledigen|Na rade/);
  assert.match(names[2] ?? '', /In progress|In Arbeit|Rozpracované/);
  assert.match(names[3] ?? '', /Done|Erledigt|Hotové/);
  assert.match(names[4] ?? '', /Canceled|Abgebrochen|Zrušené/);
  await page.close();
});

await check('a signed-out visitor gets a panel, not a reload or a second form', async () => {
  const page = await openTv(1920, 1080, false);
  await page.locator('[data-tv-item="app-files"]').focus();
  await page.keyboard.press('Enter');
  await page.getByTestId('tv-app-signedout').waitFor();
  assert.equal(await page.getByTestId('tv-view').count(), 1, 'the shell stayed mounted');
  assert.equal(await page.locator('form').count(), 0, 'no second sign-in form');
  await page.keyboard.press('Escape');
  await page.getByTestId('tv-home').waitFor();
  await page.locator('[data-tv-item="app-files"]').focus();
  await page.keyboard.press('Enter');
  await page.getByTestId('tv-app-signedout').waitFor();
  await page.keyboard.press('Home');
  await page.getByTestId('tv-home').waitFor();
  await page.close();
});

if (Bun.env.TV_ARTIFACTS === '1') {
  await check('record a remote moving the ring', async () => {
    const context = await browser.newContext({
      viewport: { width: 1920, height: 1080 },
      recordVideo: { dir: ARTIFACTS, size: { width: 1280, height: 720 } },
    });
    const page = await context.newPage();
    await page.addInitScript(() => {
      (globalThis as { __LOSOS_FORCE_PLATFORM__?: string }).__LOSOS_FORCE_PLATFORM__ = 'tv';
    });
    await stub(page);
    await page.goto(origin + '/', { waitUntil: 'networkidle' });
    await page.locator('[data-tv-item="health"]').focus();
    await page.waitForTimeout(800);
    await page.keyboard.press('ArrowRight');
    await page.waitForTimeout(800);
    await page.keyboard.press('Enter');
    await page.getByTestId('tv-detail').waitFor();
    await page.waitForTimeout(900);
    await page.keyboard.press('Escape');
    await page.getByTestId('tv-home').waitFor();
    await page.waitForTimeout(600);
    await page.keyboard.press('ArrowDown');
    await page.waitForTimeout(700);
    await page.keyboard.press('ArrowRight');
    await page.waitForTimeout(800);
    await page.keyboard.press('Home');
    await page.waitForTimeout(700);
    const video = page.video();
    await page.close();
    await context.close();
    const saved = await video?.path();
    if (saved) await Bun.write(`${ARTIFACTS}/remote.webm`, Bun.file(saved));
  });
}

finish();
await browser.close();
await closeServer();
