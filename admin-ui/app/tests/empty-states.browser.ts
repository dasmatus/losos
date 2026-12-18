/* An empty state with no title (components/ui/empty.tsx) says its sentence
 * in the title's place, as Contacts' empty book and empty person pane do,
 * rather than hiding it as a hint on a title that is not there. And with
 * the Pixels background, the shell's sidebar and outermost cards are frosted
 * over the field (styles/frosted.css), under the admin CSP. */
import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, SHELL_ME, shellRoutes } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const shots = Bun.env.LOSOS_SHOTS_DIR;

const json = (route: Route, body: unknown) =>
  route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) });

function look(background: string | null) {
  return {
    version: 1,
    background: background === null ? { kind: 'none' } : { kind: 'shipped', name: background },
    veil: 60,
    widgets: [],
    shipped: ['tide', 'grid', 'dusk', 'pixels'],
  };
}

/** Contacts with an empty book, in dark, with the given background. */
async function contacts(background: string | null): Promise<{ page: Page; problems: string[] }> {
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, colorScheme: 'dark' });
  const problems: string[] = [];
  page.on('pageerror', (e) => problems.push(String(e)));
  await page.addInitScript(() => {
    document.addEventListener('securitypolicyviolation', (e) => {
      (window as unknown as { __csp: string[] }).__csp ??= [];
      (window as unknown as { __csp: string[] }).__csp.push(`${e.violatedDirective} ${e.blockedURI}`);
    });
    window.sessionStorage.setItem('losos-token', 'a'.repeat(64));
  });
  await shellRoutes(page, { ...SHELL_ME, shared: ['contacts', 'calendar', 'chat', 'mail'] });
  await page.route('**/api/look', (route) => json(route, look(background)));
  await page.route('**/cloud/api/contacts**', (route) => json(route, { contacts: [] }));
  await page.route('**/api/contacts/suggest**', (route) => json(route, { suggestions: [] }));
  await page.goto(`${origin}/contacts`, { waitUntil: 'networkidle' });
  return { page, problems };
}

async function clean(page: Page, problems: string[]) {
  const csp = await page.evaluate(() => (window as unknown as { __csp?: string[] }).__csp ?? []);
  assert.deepEqual(csp, [], 'CSP violations');
  assert.deepEqual(problems, [], 'uncaught errors');
  await page.close();
}

await check('an empty book and an empty person pane say so, in words', async () => {
  const { page, problems } = await contacts(null);
  const book = page.getByText('No contacts yet. Add one, or import a .vcf file', { exact: false });
  await book.waitFor();
  assert.ok(await book.isVisible(), 'the empty book hides its sentence');
  const pick = page.getByText('Pick someone to see how to reach them.');
  assert.ok(await pick.isVisible(), 'the person pane hides its sentence');
  const colour = await pick.evaluate((el) => getComputedStyle(el).color);
  const ink = await page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--ink').trim());
  assert.ok(colour !== '' && ink !== '', 'no colour read');
  if (shots) await page.screenshot({ path: `${shots}/contacts-empty.png` });
  await clean(page, problems);
});

await check('an empty state with a title still keeps its description as the title\'s hint', async () => {
  const { page, problems } = await contacts(null);
  await page.getByText('Pick someone to see how to reach them.').waitFor();
  const hidden = await page.locator('[data-slot="empty-title"] ~ [data-slot="empty-description"]').evaluateAll(
    (els) => els.filter((el) => !el.classList.contains('sr-only')).length,
  );
  assert.equal(hidden, 0, 'a titled empty state shows its description as grey text');
  await clean(page, problems);
});

await check('with Pixels, the sidebar and the card are frosted over the field', async () => {
  const { page, problems } = await contacts('pixels');
  await page.locator('[data-pixel-field]').waitFor({ state: 'attached' });
  for (const slot of ['card', 'sidebar']) {
    const { filter, background } = await page.locator(`[data-slot="${slot}"]`).first().evaluate((el) => {
      const style = getComputedStyle(el);
      return { filter: style.backdropFilter, background: style.backgroundColor };
    });
    assert.ok(filter.includes('blur'), `the ${slot} is not blurred: ${filter}`);
    assert.ok(!/^rgb\(/.test(background), `the ${slot} is solid: ${background}`);
  }
  if (shots) await page.screenshot({ path: `${shots}/contacts-pixels.png` });
  await clean(page, problems);
});

await check('without Pixels the card stays solid', async () => {
  const { page, problems } = await contacts(null);
  await page.locator('[data-slot="card"]').first().waitFor();
  const filter = await page.locator('[data-slot="card"]').first().evaluate((el) => getComputedStyle(el).backdropFilter);
  assert.equal(filter, 'none');
  await clean(page, problems);
});

await close();
await browser.close();
finish();
