/* The pull request list of LosOS Repos: what a row says, the counts, the
 * search, the filters and the sort with the address that keeps them, a
 * phone, and the stack on a pull request's page. GIT_SHOTS=<folder> keeps
 * pictures, light and dark. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { answerPulls, openPulls, type StandInPull } from './repos-pulls-fixtures.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, body: unknown, status = 200) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Options {
  locale?: string;
  width?: number;
  dark?: boolean;
  more?: StandInPull[];
}

async function open(path: string, { locale = 'en-US', width = 1280, dark = false, more = [] }: Options = {}) {
  const context = await browser.newContext({ locale, viewport: { width, height: 900 }, deviceScaleFactor: 2, colorScheme: dark ? 'dark' : 'light' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.route('**/api/**', (route) => json(route, {}));
  await page.route('**/api/me', (route) => json(route, { name: 'matus', displayName: 'Matus', admin: true, sections: [], shared: [] }));
  await page.route('**/api/profiles', (route) => {
    const face = { pronouns: '', about: '', accentChosen: true, picture: null, banner: null };
    return json(route, { people: [{ ...face, name: 'eva', displayName: 'Eva', accent: 'rose' }, { ...face, name: 'matus', displayName: 'Matus', accent: 'teal' }] });
  });
  await page.route('**/repos/api/v1/**', (route) => {
    const url = new URL(route.request().url());
    const body = answerPulls(url.pathname.slice('/repos/api/v1'.length), url.searchParams, more);
    return body === undefined ? json(route, { message: 'no stand-in' }, 404) : json(route, body);
  });
  await page.goto(`${origin}/repos/notshared/notes${path}`);
  await page.waitForLoadState('networkidle');
  const done = async () => {
    assert.deepEqual(errors, [], `page errors: ${errors.join('\n')}`);
    await context.close();
  };
  return { page, done };
}

const row = (page: Page, number: number) => page.locator(`[data-pull="${number}"]`);
const numbers = (page: Page) => page.locator('[data-pull]').evaluateAll((all) => all.map((x) => Number(x.getAttribute('data-pull'))));
const query = (page: Page) => new URL(page.url()).search;

async function shot(page: Page, name: string): Promise<void> {
  if (!Bun.env.GIT_SHOTS) return;
  await page.waitForTimeout(500);
  await page.screenshot({ path: `${Bun.env.GIT_SHOTS}/${name}.png` });
}

await check('a row says number, author, age, stack, checks, review and what hangs on it', async () => {
  const { page, done } = await open('/pulls');
  const one = row(page, 21);
  await one.getByRole('link', { name: 'keep the page on screen' }).waitFor();
  const text = (await one.innerText()).replace(/\s+/g, ' ');
  for (const part of ['#21 · Matus', 'opened 3 hours ago', '1/3', '30/38', 'Changes requested', 'admin-ui']) {
    assert.ok(text.includes(part), `${part} in: ${text}`);
  }
  assert.equal((await one.locator('[data-mark="comments"]').innerText()).trim(), '11');
  assert.equal((await one.locator('[data-mark="linked"]').innerText()).trim(), '2');
  assert.equal(await row(page, 12).locator('[data-mark]').count(), 0, 'nothing known, nothing shown');
  assert.equal(await row(page, 12).getByText('Draft', { exact: true }).count(), 1);
  assert.equal(await page.getByText('notshared', { exact: true }).locator('visible=true').count(), 1, 'only the address of the repository');
  assert.equal(await page.locator('[data-pulls] .text-muted:not([data-slot="badge"])').count(), 0, 'no gray text in the list');
  await shot(page, 'list-light');
  await one.locator('[data-mark="checks"]').hover();
  await page.locator('[data-slot="hint-popup"]', { hasText: 'Checks passed: 30 of 38 · Failed 5 · Cancelled 2 · Skipped 1' }).waitFor();
  await shot(page, 'list-checks-tooltip');
  assert.equal(await row(page, 23).locator('[data-mark="checks"] .text-crit').count(), 0, 'a cancelled check is not red');
  await done();
});

await check('open and closed have counts, and Back returns', async () => {
  const { page, done } = await open('/pulls');
  await page.getByText('1233').waitFor();
  await page.getByRole('button', { name: /^Closed/ }).or(page.getByRole('radio', { name: /^Closed/ })).click();
  await row(page, 18).getByText('merged yesterday').waitFor();
  await row(page, 17).getByText('closed 2 days ago').waitFor();
  await shot(page, 'list-closed');
  await page.goBack();
  await row(page, 21).waitFor();
  assert.equal(query(page), '');
  await done();
});

await check('search, filters and sort are in the address', async () => {
  const { page, done } = await open('/pulls');
  await page.getByRole('searchbox').fill('loading screen');
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => document.querySelectorAll('[data-pull]').length === 1);
  assert.deepEqual(await numbers(page), [23]);
  assert.equal(query(page), '?q=loading+screen');
  await page.goBack();
  await row(page, 12).waitFor();
  assert.equal(await page.getByRole('searchbox').inputValue(), '');
  await page.locator('[data-facet="author"]').click();
  await page.getByRole('menuitem', { name: 'Eva' }).click();
  await row(page, 21).waitFor({ state: 'detached' });
  assert.deepEqual(await numbers(page), [19, 12]);
  await shot(page, 'list-filter');
  await page.keyboard.press('Escape');
  await page.locator('[data-facet="sort"]').click();
  await page.getByRole('menuitem', { name: 'Oldest' }).click();
  await page.locator('[data-facet="sort"]', { hasText: 'Oldest' }).waitFor();
  assert.deepEqual(await numbers(page), [12, 19]);
  assert.equal(query(page), '?author=eva&sort=oldest');
  await page.locator('[data-filter-chips]').getByRole('button', { name: 'Remove Author: Eva' }).click();
  await row(page, 21).waitFor();
  assert.equal((await numbers(page)).length, 6);
  await done();
});

await check('a link opens narrowed, and nothing found says so', async () => {
  const { page, done } = await open('/pulls?checks=failure&checks=pending&sort=comments');
  await row(page, 21).waitFor();
  assert.deepEqual(await numbers(page), [21, 24]);
  await done();
  const none = await open('/pulls?review=approved&label=bug');
  await none.page.getByText('No pull request matches').waitFor();
  await shot(none.page, 'list-nothing');
  await none.page.getByRole('button', { name: 'Clear filters' }).click();
  await row(none.page, 21).waitFor();
  await none.done();
});

await check('a long list shows fifty, then more', async () => {
  const more = Array.from({ length: 60 }, (_, i) => ({ ...openPulls()[5]!, number: 1000 + i }));
  const { page, done } = await open('/pulls', { more });
  await row(page, 21).waitFor();
  assert.equal((await numbers(page)).length, 50);
  await page.getByRole('button', { name: 'Show 16 more' }).click();
  assert.equal((await numbers(page)).length, 66);
  await done();
});

await check('a pull request shows its number, branches and stack', async () => {
  const { page, done } = await open('/pulls/22');
  await page.locator('[data-pull-title]', { hasText: '#22' }).waitFor();
  assert.equal((await page.locator('[data-branches]').innerText()).replace(/\s+/g, ' ').replace(' from', ''), 'keep-page ← no-spinner');
  const stack = page.locator('[data-stack] li');
  await stack.first().waitFor();
  assert.equal(await stack.count(), 3);
  assert.equal(await page.locator('[data-stack] [aria-current="page"]', { hasText: '#22' }).count(), 1);
  await shot(page, 'pull-stack-light');
  await done();
});

await check('dark, Slovak, German and a phone', async () => {
  const dark = await open('/pulls', { dark: true });
  await row(dark.page, 21).waitFor();
  await shot(dark.page, 'list-dark');
  await dark.done();
  const stack = await open('/pulls/22', { dark: true });
  await stack.page.locator('[data-stack]').waitFor();
  await shot(stack.page, 'pull-stack-dark');
  await stack.done();
  for (const [locale, words] of [['sk-SK', 'otvorený pred 3 hodinami'], ['de-DE', 'geöffnet vor 3 Stunden']] as const) {
    const other = await open('/pulls', { locale });
    await row(other.page, 21).getByText(words).waitFor();
    await shot(other.page, `list-${locale}`);
    await other.done();
  }
  const phone = await open('/pulls', { width: 390 });
  await row(phone.page, 21).waitFor();
  assert.ok(await phone.page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth), 'no sideways scroll');
  await shot(phone.page, 'list-phone');
  await phone.done();
});

await browser.close();
await close();
finish();
