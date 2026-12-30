/* The background's pixels are drawn in the colour ticked under Your account,
 * picked or from the person's name (src/lib/person-accent.ts). The buttons
 * keep the box's teal until a colour is picked. */
import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const look = { version: 1, background: { kind: 'shipped', name: 'pixels' }, veil: 0, widgets: [], shipped: ['pixels'] };

async function open(person: object | null): Promise<Page> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce', colorScheme: 'light' });
  if (person === null) await page.addInitScript(() => window.sessionStorage.setItem('losos-token', 'a'.repeat(64)));
  await shellRoutes(page);
  await page.route('**/api/look', (route) => route.fulfill({ json: look }));
  if (person !== null) {
    const me = { name: 'matus', displayName: 'Matus', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], ...person };
    await page.route('**/api/me', (route) => route.fulfill({ json: me }));
  }
  await page.goto(`${origin}/`, { waitUntil: 'networkidle' });
  await page.getByTestId('signed-in-as').waitFor();
  await page.locator('[data-pixel-field] canvas').waitFor({ state: 'attached' });
  return page;
}

/** How far the cells are from the ground, on average, in red, green and blue. */
const tint = (page: Page) =>
  page.locator('[data-pixel-field] canvas').evaluate((canvas: HTMLCanvasElement) => {
    const { data } = canvas.getContext('2d')!.getImageData(0, 0, canvas.width, canvas.height);
    const away = [0, 0, 0];
    for (let at = 0; at < data.length; at += 4) {
      for (let channel = 0; channel < 3; channel += 1) away[channel]! += Math.abs(data[at + channel]! - data[channel]!);
    }
    return away.map((sum) => (sum * 4) / data.length);
  });

const theme = async (page: Page, name: string) => {
  await page.evaluate((next) => document.documentElement.setAttribute('data-theme', next), name);
  await page.waitForTimeout(200);
};

const accent = (page: Page) =>
  page.evaluate(() => {
    const css = getComputedStyle(document.documentElement);
    return [css.getPropertyValue('--accent').trim(), css.getPropertyValue('--person-teal').trim()];
  });

await check('the pixels take the colour the name gives, in light and in dark, and the buttons stay teal', async () => {
  const page = await open({ accent: 'green', accentChosen: false });
  await theme(page, 'light');
  const [, lightGreen, lightBlue] = await tint(page);
  assert.ok(lightBlue! > lightGreen!, `the light cells are not green: ${lightGreen} ${lightBlue}`);
  await theme(page, 'dark');
  const [, darkGreen, darkBlue] = await tint(page);
  assert.ok(darkGreen! > darkBlue!, `the dark cells are not green: ${darkGreen} ${darkBlue}`);
  const [buttons, teal] = await accent(page);
  assert.equal(buttons, teal);
  await page.close();
});

await check('a picked colour is the pixels and the buttons', async () => {
  const page = await open({ accent: 'rose', accentChosen: true });
  await theme(page, 'dark');
  const [red, green] = await tint(page);
  assert.ok(red! > green!, `the cells are not rose: ${red} ${green}`);
  const [buttons, teal] = await accent(page);
  assert.notEqual(buttons, teal);
  await page.close();
});

await check('the spare key has no person, so its pixels are teal', async () => {
  const page = await open(null);
  await theme(page, 'dark');
  const [, green, blue] = await tint(page);
  assert.ok(blue! > green!, `the cells are not teal: ${green} ${blue}`);
  await page.close();
});

await browser.close();
close();
finish();
