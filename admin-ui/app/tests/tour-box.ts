/* The tour's browser checks' box (tour.browser.ts, tour-people.browser.ts):
 * the real dist/ bundle with the API stubbed by page.route() as one kind of
 * box answers (tour-fixtures.ts), and what the checks read off the tour. */

import type { Browser, Page, Route } from 'playwright';
import assert from './assert.ts';
import { SETTINGS, TOKEN, json } from './tour-fixtures.ts';

export type AppBox = { me?: unknown; options?: unknown; domains?: unknown; repos?: boolean; office?: boolean };

/* Opens pages of a box served at `origin` in `browser`. */
export function tourBox(browser: Browser, origin: string) {
  /* A claimed box, signed in. `tour` is what this browser remembers about the
   * tour: "pending" after the wizard, "seen" once closed, null for nothing.
   * `box` is what the box answers on /api/me, /api/options and /api/domains;
   * nothing there is a box that predates every feature. `optionsDelay` holds
   * the options answer back. */
  async function openApp({
    path = '/',
    tour = 'pending',
    reducedMotion = 'no-preference',
    locale = 'en-US',
    settings = SETTINGS,
    box = {},
    optionsDelay = 0,
    clock = false,
  }: {
    path?: string;
    tour?: string | null;
    reducedMotion?: 'no-preference' | 'reduce';
    locale?: string;
    settings?: Record<string, unknown>;
    box?: AppBox;
    optionsDelay?: number;
    clock?: boolean;
  } = {}) {
    const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale, reducedMotion });
    const page = await context.newPage();
    const errors: string[] = [];
    page.on('pageerror', (e) => errors.push(String(e)));

    await page.route('**/api/**', (route) => json(route, 200, {}));
    await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
    await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
    await page.route('**/api/settings', (route) => json(route, 200, settings));
    if (box.me !== undefined) await page.route('**/api/me', (route) => json(route, 200, box.me));
    if (box.domains !== undefined) await page.route('**/api/domains', (route) => json(route, 200, box.domains));
    if (box.options !== undefined) {
      await page.route('**/api/options', async (route) => {
        if (optionsDelay > 0) await new Promise((resolve) => setTimeout(resolve, optionsDelay));
        await json(route, 200, box.options).catch(() => {});
      });
    }
    await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
    // LosOS Repos and a folder of documents answer in JSON only where the box runs them.
    const missing = (route: Route) => route.fulfill({ status: 404, contentType: 'text/html', body: '' });
    await page.route('**/repos/api/**', (route) => (box.repos === true ? json(route, 401, { message: 'sign in' }) : missing(route)));
    await page.route('**/office/api/**', (route) => (box.office === true ? json(route, 200, []) : missing(route)));
    await page.addInitScript(
      ({ token, tour }) => {
        window.sessionStorage.setItem('losos-token', token);
        // Only on the first load: a reload must see what the page itself wrote.
        if (tour !== null && window.sessionStorage.getItem('tour-seeded') === null) {
          window.localStorage.setItem('losos-tour', tour);
          window.sessionStorage.setItem('tour-seeded', '1');
        }
        window.__violations = [];
        document.addEventListener('securitypolicyviolation', (e) =>
          window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`),
        );
      },
      { token: TOKEN, tour },
    );
    // A fake clock drives requestAnimationFrame too, so a test can step the scene's frames.
    if (clock) await page.clock.install();
    // A late answer would hold networkidle until it arrives, which is the moment under test.
    await page.goto(origin + path, { waitUntil: optionsDelay > 0 ? 'load' : 'networkidle' });
    return { page, context, errors };
  }

  /* What a load logs with the tour closed: the baseline the tour must not add to. */
  async function violationsAtLoad(path: string) {
    const { page, context } = await openApp({ path, tour: 'seen' });
    await page.waitForTimeout(300);
    const seen = await violations(page);
    await context.close();
    return seen;
  }

  return { openApp, violationsAtLoad };
}

export const tour = (page: Page) => page.getByTestId('tour');
export const stored = (page: Page) => page.evaluate(() => window.localStorage.getItem('losos-tour'));
export const violations = (page: Page) => page.evaluate(() => window.__violations);
/* The picture's markup: what the frame clock changes from one frame to the next. */
export const picture = (page: Page) => tour(page).locator('svg').first().evaluate((svg) => svg.innerHTML);

/* The picture's transforms the browser could not read. It ignores such a one,
 * and the part it moves is drawn over the sidebar instead of beside it. */
export const unreadable = (page: Page) =>
  tour(page).locator('svg').first().evaluate((svg) =>
    [...svg.querySelectorAll<SVGGraphicsElement>('[transform]')]
      .map((el) => ({ written: el.getAttribute('transform')!, read: el.transform.baseVal.numberOfItems }))
      .filter(({ written, read }) => read !== (written.match(/[a-z]+\(/gi) ?? []).length)
      .map(({ written }) => written),
  );

/* Walk every step with Next, checking each title and the count. */
export async function walk(page: Page, titles: string[]) {
  for (const [i, title] of titles.entries()) {
    await tour(page).getByRole('heading', { name: title, exact: true }).waitFor({ timeout: 3000 });
    assert.ok(await tour(page).getByText(`${i + 1} of ${titles.length}`).isVisible(), `no "${i + 1} of ${titles.length}" on ${title}`);
    // Let the scene play a little, so every scene's drawing runs under the policy.
    await page.waitForTimeout(400);
    assert.deepEqual(await unreadable(page), [], `positions the browser cannot read on ${title}`);
    if (i < titles.length - 1) await tour(page).getByRole('button', { name: 'Next' }).click();
  }
}

/* The miniature's sidebar labels: the text inside the picture. */
export const pictureText = (page: Page) => tour(page).locator('svg').first().evaluate((svg) => svg.textContent);
export const titlesOf = async (page: Page) => {
  const total = Number((await tour(page).getByText(/^1 of \d+$/).innerText()).split(' of ')[1]);
  const seen: string[] = [];
  for (let i = 1; i <= total; i++) {
    await tour(page).getByRole('button', { name: `Go to step ${i}`, exact: true }).click();
    seen.push(await tour(page).getByRole('heading').innerText());
  }
  return seen;
};

/* A window that grows out of the page and folds back into it (the Overview's
 * Files, the tour the last step opens) must never be drawn as an empty box: whenever it has
 * grown well past its starting size, what is inside it shows. The scene's clock
 * is stepped a tenth of a second at a time through one whole loop. */
export async function neverEmpty(page: Page, part: string, word: string, side: string, least: number) {
  let open = 0;
  for (let t = 0; t < 6000; t += 100) {
    await page.clock.runFor(100);
    const seen = await tour(page).locator('svg').first().evaluate((svg, [part, side]) => {
      const win = svg.querySelector(`g[data-part="${part}"]`);
      if (win === null) return null;
      const box = win.querySelector(':scope > rect:not([x="-166"])')!;
      const inside = win.querySelector(':scope > g')!;
      return { size: Number(box.getAttribute(side)), opacity: Number(inside.getAttribute('opacity') ?? 1), text: inside.textContent! };
    }, [part, side] as const);
    if (seen === null || seen.size < least) continue;
    open += 1;
    assert.ok(seen.opacity >= 0.5 && seen.text.includes(word), `${part} at ${t} ms is ${Math.round(seen.size)} in ${side} and shows nothing: ${JSON.stringify(seen)}`);
  }
  assert.ok(open >= 10, `${part} was open in only ${open} samples`);
}
