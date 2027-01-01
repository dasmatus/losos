/* The binary cache's stats page (src/cache-stats/), built the way the proxy
 * serves it: the numbers of /stats.json, no grey text, no CSP violation, and
 * an answer that never comes. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { greyText } from './install-watch-grey.ts';

const folder = `${Bun.env['TMPDIR'] ?? '/tmp'}/losos-cache-stats`;
await Bun.$`bun scripts/build-cache-stats.ts --outdir ${folder}/stats`.quiet();
const { origin, close } = await serve({ csp: true, dist: folder });
const browser = await launch();
const { check, finish } = runner();

const totals = {
  uptime: 7_500, cached: 41, total: 2_690, cache_info: 400, narinfo_hit: 750, narinfo_miss: 250, narinfo_error: 5, narinfo_upstream: 1_250,
  nar_hit: 30, nar_miss: 1, nar_error: 0, not_found: 4, pull_ok: 900, pull_fail: 6, pull_refused: 2,
  repository: 'ghcr.io/example/nix-cache', minutes: [[10, 0], [0, 0], [1_030, 5]],
  since: Date.UTC(2026, 11, 24, 12) / 1000,
};

async function open(answers: (page: Page) => Promise<void>, width = 1280) {
  const page = await browser.newPage({ viewport: { width, height: 900 }, locale: 'en-GB' });
  const problems: string[] = [];
  page.on('pageerror', (error) => problems.push(error.message));
  page.on('console', (line) => { if (/Content Security Policy/.test(line.text())) problems.push(line.text()); });
  await answers(page);
  await page.goto(`${origin}/stats/index.html`);
  return { page, problems };
}

const answered = (page: Page) => page.route('**/stats.json', (route) => route.fulfill({ json: totals }));

await check('the page draws the totals, without grey text', async () => {
  const { page, problems } = await open(answered);
  await page.getByText('75.0%').first().waitFor();
  await page.getByText('ghcr.io/example/nix-cache').waitFor();
  const upstream = page.getByText('On cache.nixos.org').locator('xpath=ancestor::*[contains(., "1,250")][1]');
  await upstream.waitFor();
  await page.getByText('2,690', { exact: true }).waitFor();
  await page.getByText(/Counted since .*24/).waitFor();
  assert.equal(await page.getByText('Missing', { exact: true }).count(), 2, 'one name for both kinds of missing');
  assert.equal(await page.locator('svg[role="img"] g').count(), 3, 'one bar for each minute sent');
  assert.equal(await page.locator('header img').evaluate((image: HTMLImageElement) => image.naturalWidth > 0), true);
  const grey = await greyText(page);
  assert.equal(grey.length, 0, `grey text: ${grey.join(' | ')}`);
  assert.deepEqual(problems, []);
  await page.close();
});

await check('a phone does not scroll sideways', async () => {
  const { page } = await open(answered, 390);
  await page.getByText('75.0%').first().waitFor();
  assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
  await page.close();
});

await check('a proxy that does not answer is named', async () => {
  const { page } = await open((page) => page.route('**/stats.json', (route) => route.abort()));
  await page.getByText('The proxy did not answer.').waitFor();
  await page.close();
});

await browser.close();
await close();
await finish();
