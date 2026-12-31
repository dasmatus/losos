/* HTML and CSS in LosOS Repos' Markdown under the admin page's policy: the
 * README's own pictures and links, sizes, alignment and style, and the
 * scripts, forms, style sheets and covering boxes that stay out.
 *
 *   bun tests/repos-html.browser.ts */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { fixtureBase } from './repos-fixtures.ts';
import { fixturePlan, fixtureReadme } from './repos-html-text.ts';
import { answerRepos } from './repos-walk-box.ts';

declare global {
  interface Window {
    __owned?: unknown;
    __violations: string[];
  }
}

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const api = '**/repos/api/v1/repos/notshared/notes';
const raw = `/repos/api/v1/repos/notshared/notes/raw/${fixtureBase()}`;
const picture = `${import.meta.dir}/../src/assets/losos.png`;

function file(path: string, text: string) {
  return { type: 'file', name: path.split('/').at(-1), path, sha: 'c'.repeat(40), commit: fixtureBase(), size: text.length, binary: false, truncated: false, text };
}

async function open(address: string, colorScheme: 'light' | 'dark' = 'light', width = 1280): Promise<Page> {
  const page = await browser.newPage({ viewport: { width, height: 900 }, locale: 'en-US', colorScheme });
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (event) => window.__violations.push(`${event.violatedDirective} ${event.blockedURI}`));
  });
  await answerRepos(page, () => Promise.resolve());
  await page.route(`${api}/readme*`, (route) => route.fulfill({ json: file('README.md', fixtureReadme()) }));
  await page.route(`${api}/contents/docs/plan.md*`, (route) => route.fulfill({ json: file('docs/plan.md', fixturePlan()) }));
  await page.route('**/raw/**', (route) => (route.request().url().includes('missing') ? route.fulfill({ status: 404 }) : route.fulfill({ path: picture })));
  await page.goto(`${origin}/repos/notshared/notes${address}`);
  await page.locator('[data-markdown] h2').waitFor();
  return page;
}

function css(page: Page, selector: string, name: string): Promise<string> {
  return page.locator(`[data-markdown] ${selector}`).first().evaluate((el, asked) => getComputedStyle(el).getPropertyValue(asked), name);
}

async function clean(page: Page): Promise<void> {
  assert.deepEqual(await page.evaluate(() => window.__violations), [], 'the policy had something to refuse');
  assert.equal(await page.evaluate(() => window.__owned), undefined, 'a script of the text ran');
  await page.close();
}

await check('the logo comes from the repository and stands on the line of its heading', async () => {
  const page = await open('');
  const logo = page.locator('[data-markdown] h2 img');
  assert.equal(await logo.getAttribute('src'), `${raw}/art/salmon.png`);
  await page.waitForFunction(() => (document.querySelector('[data-markdown] h2 img') as HTMLImageElement | null)?.naturalWidth === 128);
  const box = (await logo.boundingBox())!;
  assert.deepEqual([box.width, box.height], [56, 56]);
  const heading = (await page.locator('[data-markdown] h2').boundingBox())!;
  assert.ok(heading.height < 70, `the heading is one line, not ${heading.height}px`);
  if (Bun.env.GIT_SHOTS) await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/readme.png`, fullPage: true });
  await clean(page);
});

await check('a picture follows the light and the dark theme', async () => {
  for (const scheme of ['light', 'dark'] as const) {
    const page = await open('', scheme);
    const beds = page.locator('[data-markdown] img[alt="The beds"]');
    assert.equal(await beds.getAttribute('src'), `${raw}/art/${scheme}.png`);
    assert.equal((await beds.boundingBox())!.width, 300);
    await clean(page);
  }
});

await check('elements, alignment and CSS look as they were written', async () => {
  const page = await open('');
  assert.ok(Number(await css(page, 'b#bold', 'font-weight')) >= 600);
  assert.equal(await css(page, 'i', 'font-style'), 'italic');
  assert.equal(await css(page, 'p:has(#bold)', 'text-align'), 'center');
  assert.equal(await css(page, 'div:text-is("In the middle")', 'text-align'), 'center');
  assert.equal(await css(page, '#cell', 'background-color'), 'rgb(0, 255, 0)');
  assert.equal(await css(page, '#card', 'color'), 'rgb(200, 0, 0)');
  assert.equal(await css(page, '#card', 'border-top-width'), '2px');
  await page.locator('[data-markdown] #card strong', { hasText: 'daily' }).waitFor();
  assert.equal(await page.locator('[data-markdown] dl dt').textContent(), 'Bed');
  await page.locator('[data-markdown] code', { hasText: '<b style="color: red">' }).waitFor();
  await clean(page);
});

await check('what would cover the page, fetch, run or post stays out', async () => {
  const page = await open('');
  assert.equal(await css(page, '#card', 'position'), 'static');
  assert.equal(await css(page, '#card', 'transform'), 'none');
  assert.equal(await css(page, '#card', 'z-index'), 'auto');
  assert.equal(await css(page, '#card', 'background-image'), 'none');
  await page.locator('[data-markdown] #hot').click();
  await page.locator('[data-markdown]', { hasText: 'Gone' }).waitFor();
  assert.equal(await page.locator('[data-markdown]').locator('form, button, input, iframe, style, script').count(), 0);
  assert.ok(!(await page.locator('[data-markdown]').innerText()).includes('display: none'), 'a style sheet is no text');
  await clean(page);
});

await check('links beside the file open its page, and one out of the repository is text', async () => {
  const page = await open('?ref=plant-earlier');
  const link = (name: string) => page.locator('[data-markdown] a', { hasText: name });
  assert.equal(await link('the pictures').getAttribute('href'), '/repos/notshared/notes/tree/art?ref=plant-earlier');
  assert.equal(await page.locator('[data-markdown] a', { hasText: /^out$/ }).count(), 0);
  assert.equal(await link('the plan').getAttribute('href'), '/repos/notshared/notes/blob/docs/plan.md?ref=plant-earlier#may');
  await link('the plan').click();
  await page.locator('[data-markdown] img[alt="North"]').waitFor();
  assert.equal(await page.locator('img[alt="North"]').getAttribute('src'), `${raw}/art/light.png`);
  assert.equal(await page.locator('img[alt="Top"]').getAttribute('src'), `${raw}/art/dark.png`);
  assert.equal(await link('home').getAttribute('href'), '/repos/notshared/notes/blob/README.md?ref=plant-earlier');
  await clean(page);
});

await check('something wide scrolls in the text, not the page', async () => {
  const page = await open('', 'light', 390);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.ok(wide <= 0, `the page scrolls sideways by ${wide}px`);
  await clean(page);
});

await browser.close();
await close();
finish();
