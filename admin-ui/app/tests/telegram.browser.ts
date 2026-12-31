/* The LosOS app's screens inside Telegram (src/telegram): a box typed once
 * opens by itself after that, one that is silent says why, and nothing of the
 * person Telegram names leaves the address. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { fragment, shoot, telegram, type Posted } from './telegram-page.ts';

const { check, finish } = runner();
const dist = `${Bun.env.TMPDIR ?? '/tmp'}/losos-telegram-${crypto.randomUUID()}`;
await Bun.$`bun scripts/build-telegram.ts ${dist}/telegram`.quiet();
const { origin, close } = await serve({ dist });
const browser = await launch();

interface Opened {
  page: Page;
  posted: Posted[];
  asked: string[];
}

/** A phone with the app open: `.local` boxes and one public name answer. */
async function open(start = '', saved: string[] = [], locale = 'en-GB', colorScheme: 'light' | 'dark' = 'light'): Promise<Opened> {
  const context = await browser.newContext({ viewport: { width: 390, height: 760 }, deviceScaleFactor: 2, locale, colorScheme });
  const posted = await telegram(context);
  const asked: string[] = [];
  await context.route(/^https:/, (route) => {
    asked.push(route.request().url());
    const { hostname } = new URL(route.request().url());
    if (hostname.startsWith('silent')) return route.abort();
    return route.fulfill({ contentType: 'text/html', body: '<title>A box</title>' });
  });
  await context.addInitScript((urls) => {
    if (urls.length > 0 && localStorage.getItem('losos-telegram-boxes') === null) localStorage.setItem('losos-telegram-boxes', JSON.stringify(urls));
  }, saved);
  const page = await context.newPage();
  await page.goto(`${origin}/telegram/${fragment(start)}`);
  return { page, posted, asked };
}

const type = async (page: Page, address: string) => {
  await page.getByRole('textbox', { name: 'Box address' }).fill(address);
  await page.getByRole('button', { name: 'Go there' }).click();
};

await check('a name typed opens the box on this network', async () => {
  const { page, posted } = await open();
  await page.getByRole('heading', { name: /My box is called/ }).waitFor();
  assert.equal(await page.getByRole('button', { name: 'Look again' }).count(), 0, 'nothing can look here');
  await shoot(page, 'start');
  assert.equal(new URL(page.url()).hash, '', 'the person is out of the address');
  const kept = await page.evaluate(() => JSON.stringify([{ ...localStorage }, { ...sessionStorage }]));
  assert.ok(!kept.includes('Jana'), 'and kept nowhere');
  const events = posted.map(({ event }) => event);
  for (const event of ['web_app_ready', 'web_app_expand', 'web_app_set_header_color']) assert.ok(events.includes(event), event);
  const colours = posted.filter(({ event }) => event === 'web_app_set_header_color').map(({ data }) => data.color);
  assert.deepEqual(colours, ['#48b3c0'], 'the ground of the screen');
  await type(page, 'tidy-losos');
  await page.waitForURL('https://tidy-losos.local/#telegram');
  await page.context().close();
});

await check('a public address opens LosOS Cloud, the page that answers there', async () => {
  const { page } = await open();
  await type(page, 'tidy-losos.losos.cfd');
  await page.waitForURL('https://tidy-losos.losos.cfd/cloud/#telegram');
  await page.context().close();
});

await check('the box opened last opens with no question', async () => {
  const { page } = await open('', ['https://tidy-losos.local', 'https://other.local']);
  await page.waitForURL('https://tidy-losos.local/#telegram');
  await page.context().close();
});

await check('Switch box asks, with every box opened before', async () => {
  const { page, asked } = await open('switch', ['https://tidy-losos.local', 'https://other.local']);
  await page.getByRole('heading', { name: /Take me to my box/ }).waitFor();
  await shoot(page, 'switch');
  const names = await page.getByRole('combobox').locator('option').allTextContents();
  assert.deepEqual(names, ['tidy-losos', 'other']);
  assert.deepEqual(asked, []);
  await page.context().close();
});

await check('a silent box is named, and opens nothing', async () => {
  const { page } = await open();
  await type(page, 'silent-losos');
  await page.getByRole('heading', { name: /silent-losos does not answer/ }).waitFor();
  await shoot(page, 'silent');
  assert.ok(page.url().startsWith(origin));
  await page.context().close();
});

await check('an http address is refused', async () => {
  const { page, asked } = await open();
  await type(page, 'http://192.168.1.20');
  await page.getByText('Telegram opens a box only at an https address.').waitFor();
  assert.deepEqual(asked, []);
  await page.context().close();
});

await check('a browser without Telegram is told where the page belongs', async () => {
  const page = await browser.newPage();
  await page.goto(`${origin}/telegram/`);
  await page.getByText(/only works inside the app/).waitFor();
  await page.close();
});

await check('in Telegram for the web a box opens in a tab, after a press', async () => {
  const context = await browser.newContext({ viewport: { width: 390, height: 760 }, deviceScaleFactor: 2, locale: 'en-GB' });
  await context.addInitScript(() => localStorage.setItem('losos-telegram-boxes', '["https://tidy-losos.local"]'));
  await context.route('https://tidy-losos.local/**', (route) => route.fulfill({ body: '' }));
  // At its public address: a site may not frame one on this computer.
  await context.route('https://losos.dasmat.us/**', async (route) =>
    route.fulfill({ response: await context.request.get(origin + new URL(route.request().url()).pathname) }),
  );
  await context.route('https://web.telegram.org/**', (route) =>
    route.fulfill({
      contentType: 'text/html',
      body: `<script>window.heard = []; addEventListener("message", (e) => heard.push(e.data));</script>
        <iframe src="https://losos.dasmat.us/telegram/${fragment()}" width="390" height="700"></iframe>`,
    }),
  );
  const page = await context.newPage();
  await page.goto('https://web.telegram.org/k/');
  const app = page.frameLocator('iframe');
  await app.getByRole('button', { name: 'Go there' }).click();
  const link = 'window.heard.some((sent) => sent.includes("web_app_open_link") && sent.includes("https://tidy-losos.local/#telegram"))';
  await page.waitForFunction(link);
  await app.getByRole('button', { name: 'Go there' }).waitFor();
  await context.close();
});

for (const [locale, words] of [['sk-SK', /Moje zariadenie sa volá/], ['de-DE', /Meine Box heißt/]] as const) {
  await check(`it speaks ${locale}, in the dark`, async () => {
    const { page } = await open('', [], locale, 'dark');
    await page.getByRole('heading', { name: words }).waitFor();
    await shoot(page, `start-${locale}`);
    await page.context().close();
  });
}

await browser.close();
await close();
await Bun.$`rm -rf ${dist}`;
finish();
