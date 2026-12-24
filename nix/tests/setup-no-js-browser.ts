/* The browser half of nix/tests/setup-no-js.nix: set a booted box up with
 * JavaScript off, by links and forms alone, and photograph every step.
 *
 *   bun setup-no-js-browser.ts '{"scheme": "https", "host": "mattbox.local",
 *     "http": 18080, "https": 18443, "out": "/…/shots", "before": false}'
 *
 * Prints one JSON line last, what the test script asserts on. Playwright is
 * nixpkgs' playwright-core, named by LOSOS_PLAYWRIGHT. */

const { chromium } = await import(Bun.env.LOSOS_PLAYWRIGHT!);
const plan = JSON.parse(Bun.argv[2]!) as {
  scheme: 'http' | 'https';
  host: string;
  http: number; https: number;
  out: string;
  before: boolean;
};

enum Wait {
  Page = 120000,
  /** The first boot's accounts and folders, on an emulated machine. */
  Ready = 900000,
}

const origin = `${plan.scheme}://${plan.host}`;
const password = 'Correct-Horse-Battery-9';
const seen = {
  ways: [] as string[], pages: [] as object[], complaints: [] as string[],
  cookies: {} as Record<string, string>,
  asked: 0,
  certificate: '', trust: '', key: '', card: '', stranger: '',
};

const browser = await chromium.launch({
  args: [
    '--no-sandbox',
    `--host-resolver-rules=MAP ${plan.host}:80 127.0.0.1:${plan.http}, MAP ${plan.host}:443 127.0.0.1:${plan.https}`,
  ],
});

type Look = { locale?: string; colorScheme?: 'light' | 'dark'; width?: number; height?: number };

async function open(look: Look = {}) {
  const { locale = 'en-GB', colorScheme = 'light', width = 1280, height = 800 } = look;
  const context = await browser.newContext({
    javaScriptEnabled: false,
    ignoreHTTPSErrors: true,
    viewport: { width, height },
    deviceScaleFactor: 2,
    locale,
    colorScheme,
    timezoneId: 'Europe/Bratislava',
  });
  const page = await context.newPage();
  page.setDefaultTimeout(Wait.Page);
  page.on('console', (word) => {
    if (word.type() === 'error') seen.complaints.push(`${page.url()}: ${word.text()}`);
  });
  return { context, page };
}

/** A picture once the wipe has played, and what the page is made of. */
async function shot(page, name: string): Promise<void> {
  await page.waitForTimeout(1500);
  // A screenshot leaves an empty style on every input.
  const box = await page.locator('html').evaluate((html) => ({
    scripts: document.querySelectorAll('script').length,
    inline: document.querySelectorAll('[style]:not([style=""]), style').length,
    wide: html.scrollWidth,
    window: window.innerWidth,
  }));
  seen.pages.push({ name, ...box });
  await page.screenshot({ path: `${plan.out}/${plan.scheme}-${name}.png`, timeout: Wait.Page });
}

/** The page by day and by night. */
async function looks(page, name: string): Promise<void> {
  await shot(page, `${name}-light`);
  await page.emulateMedia({ colorScheme: 'dark' });
  await shot(page, `${name}-dark`);
  await page.emulateMedia({ colorScheme: 'light' });
}

const step = (page, name: string) => page.locator(`[data-testid=wizard][data-step=${name}]`).waitFor();
const onward = (page) => page.locator('.wizard-actions a').last().click();

/** Every way into a box nobody owns. */
async function waysIn(): Promise<void> {
  const { context, page } = await open();
  for (const path of ['/', '/storage', '/basic/', '/basic/sign-in']) {
    await page.goto(`${origin}${path}`);
    await page.waitForTimeout(2000);
    seen.ways.push(page.url().replace(/\?.*$/, ''));
  }
  await context.close();
}

/** The same first pages in the other windows and languages. */
async function elsewhere(): Promise<void> {
  const others: [string, Look][] = [
    ['phone', { width: 390, height: 844 }],
    ['phone-dark', { width: 390, height: 844, colorScheme: 'dark' }],
    ['sk', { locale: 'sk-SK' }],
    ['de', { locale: 'de-DE' }],
  ];
  for (const [name, look] of others) {
    const { context, page } = await open(look);
    await page.goto(`${origin}/basic/setup`);
    await page.locator('[data-testid=wizard]').waitFor();
    await shot(page, `1-${name}`);
    await context.close();
  }
}

/** The certificate, its line, and on without it. */
async function trust(page): Promise<void> {
  await step(page, 'trust');
  seen.certificate = await page.locator('[data-testid=trust-certificate]').getAttribute('href');
  seen.trust = await page.locator('.wizard-devices').innerText();
  await looks(page, 'trust');
  await page.locator('.wizard-pick label').first().click();
  await page.locator('.wizard-devices details summary').click();
  await shot(page, 'trust-windows');
  await onward(page);
}

/** The password, once the box takes one, and the key it answers with. */
async function claim(page): Promise<void> {
  await step(page, 'password');
  await page.locator('#setup-name:enabled').waitFor({ timeout: Wait.Ready });
  await looks(page, 'password');
  await page.locator('#setup-name').fill('Ma tus');
  await page.locator('#setup-password').fill('short');
  await page.locator('#setup-again').fill('short');
  await page.locator('[data-testid=set-password]').click();
  await page.locator('#setup-problem').waitFor();
  await shot(page, 'password-refused');
  await page.locator('#setup-name').fill('Matus');
  await page.locator('#setup-password').fill(password);
  await page.locator('#setup-again').fill(password);
  await shot(page, 'password-filled');
  // The refused form was a 400, which a console calls an error.
  seen.complaints = seen.complaints.filter((word) => !word.includes('status of 400'));
  await page.locator('[data-testid=set-password]').click({ timeout: Wait.Ready });
  await page.locator('[data-step=key]').waitFor({ timeout: Wait.Ready });
  seen.key = (await page.locator('.wizard-line code').innerText()).trim();
  await looks(page, 'key');
  await page.emulateMedia({ media: 'print' });
  await shot(page, 'key-printed');
  await page.emulateMedia({ media: null });
  await onward(page);
}

/** The passkey's page, the desktop behind the last card, and home. */
async function home(page): Promise<void> {
  await step(page, 'passkey');
  await looks(page, 'passkey');
  await onward(page);
  const card = page.locator('.wizard-dock');
  const again = page.locator('#setup-current');
  await card.or(again).waitFor({ timeout: Wait.Ready });
  if (await again.isVisible()) {
    seen.asked += 1;
    await again.fill(password);
    await page.locator('.wizard-choose [type=submit]').click();
    await card.waitFor();
  }
  seen.card = await card.innerText();
  await page.locator('[data-stage=preview][inert]').waitFor();
  await looks(page, 'home');
  await card.locator('[type=submit]').click();
  await page.locator('[data-stage=home]').waitFor();
  await page.goto(`${origin}/basic/`);
  await page.locator('[data-testid=overview-greeting]').waitFor();
  if ((await card.count()) !== 0) throw new Error('setup is still there');
  await shot(page, 'after');
}

if (plan.before) {
  const { page } = await open();
  await page.goto(`${origin}/`);
  await page.waitForTimeout(4000);
  await looks(page, 'before');
} else {
  await waysIn();
  await elsewhere();
  const { context, page } = await open();
  await page.goto(`${origin}/`);
  if (plan.scheme === 'http') await trust(page);
  await claim(page);
  await home(page);
  for (const cookie of await context.cookies(`${origin}/basic/`)) seen.cookies[cookie.name] = cookie.value;
  await context.close();
  const stranger = await open();
  await stranger.page.goto(`${origin}/basic/`);
  seen.stranger = stranger.page.url();
}
await browser.close();
console.log(JSON.stringify(seen));
