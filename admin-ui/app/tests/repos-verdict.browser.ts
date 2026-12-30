/* A pull request in LosOS Repos: its checks in groups, what the merge box
 * says of them, the owner's username, and pictures of other sites, which the
 * page asks of the box. TalkBox stands in for the box. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { shot, type Start, TalkBox } from './repos-talk-box.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

function picture(): string {
  return 'https://example.org/a/shot.png?size=2';
}

/** The box has one picture; the other address leads nowhere. */
async function pictures(page: Page, asked: string[]): Promise<void> {
  const svg = '<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="teal"/></svg>';
  await page.route('**/repos/api/v1/repos/notshared/notes/issues/3/picture?*', (route) => {
    const url = new URL(route.request().url()).searchParams.get('url') ?? '';
    asked.push(url);
    return url === picture() ? route.fulfill({ status: 200, contentType: 'image/svg+xml', body: svg }) : route.fulfill({ status: 404, body: '' });
  });
}

async function open(box: Start, path = '/notshared/notes/pulls/3') {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, locale: 'en-US' });
  const errors: string[] = [];
  const outside: string[] = [];
  const asked: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  page.on('request', (r) => /^https?:/u.test(r.url()) && !r.url().startsWith(origin) && outside.push(r.url()));
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), 'a'.repeat(64));
  await new TalkBox(box).stand(page);
  await pictures(page, asked);
  await page.goto(`${origin}/repos${path}`);
  await page.waitForLoadState('networkidle');
  const done = async () => {
    assert.deepEqual(errors, [], `page errors: ${errors.join('\n')}`);
    assert.deepEqual(outside, [], 'the browser asks no other site');
    await page.close();
  };
  return { page, asked, done };
}

const verdict = (page: Page) => page.locator('[data-verdict]');

await check('many checks: groups with counts, only the failed ones open', async () => {
  const passed = Object.fromEntries(Array.from({ length: 30 }, (_, n) => [`ci / part ${n}`, 'success']));
  const { page, done } = await open({ checks: { ...passed, 'ci / lint': 'failure', 'ci / slow': 'running', 'ci / old': 'cancelled', 'ci / mac': 'skipped' } });
  const box = page.locator('[data-checks="failure"]');
  await box.getByText('Some checks failed').waitFor();
  await box.getByText('30/34').waitFor();
  assert.deepEqual(await box.locator('[data-check-group]').evaluateAll((all) => all.map((g) => (g as HTMLElement).dataset.checkGroup)), ['failure', 'pending', 'cancelled', 'success', 'skipped']);
  await box.getByText('ci / lint').waitFor();
  assert.equal(await box.getByText('ci / part 7').isVisible(), false, 'what passed is folded');
  await shot(page, 'checks');
  await box.getByRole('button', { name: 'Passed 30' }).click();
  await box.getByText('ci / part 7').waitFor();
  assert.equal(await verdict(page).getAttribute('data-verdict'), 'warn');
  await verdict(page).getByText('Some checks failed').waitFor();
  await done();
});

await check('the merge box waits for checks, and is ready when they passed or were skipped', async () => {
  for (const [states, words, kind] of [
    [{ a: 'success', b: 'running' }, 'Checks are running', 'warn'],
    [{ a: 'success', b: 'cancelled' }, 'Some checks were cancelled', 'warn'],
    [{ a: 'success', b: 'skipped' }, 'Ready to merge', 'ok'],
    [{}, 'Ready to merge', 'ok'],
  ] as const) {
    const { page, done } = await open({ checks: states });
    await verdict(page).getByText(words).waitFor();
    assert.equal(await verdict(page).getAttribute('data-verdict'), kind);
    await done();
  }
});

await check('the owner is named by their username', async () => {
  const { page, done } = await open({});
  await page.getByRole('heading', { name: 'matus / notes' }).waitFor();
  assert.equal(await page.getByText('notshared', { exact: true }).count(), 0);
  await done();
});

await check('a picture of another site comes from the box, a lost one is a link', async () => {
  const { page, asked, done } = await open({ body: `<img width="40" src="${picture()}" alt="The garden">\n\n![Lost beans](https://example.org/gone.png)` });
  const shown = page.locator('[data-markdown] img[alt="The garden"]');
  await shown.scrollIntoViewIfNeeded();
  await page.waitForFunction(() => (document.querySelector<HTMLImageElement>('img[alt="The garden"]')?.naturalWidth ?? 0) > 0);
  assert.match((await page.locator('a:has(> img[alt="The garden"])').getAttribute('href')) ?? '', /^\/repos\/api\/v1\/repos\/notshared\/notes\/issues\/3\/picture\?url=/u);
  assert.equal(await page.getByRole('link', { name: 'Lost beans' }).getAttribute('href'), 'https://example.org/gone.png');
  assert.deepEqual([...new Set(asked)].sort(), [picture(), 'https://example.org/gone.png'].sort());
  await shot(page, 'pictures');
  await done();
});

await browser.close();
await closeServer();
finish();
