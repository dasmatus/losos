// Walks a box's pages by the sidebar for nix/tests/no-waiting.nix and says
// what each made a person wait at.
//
//   bun no-waiting-walk.ts BASE PROXY USER PASSWORD OUT
//
// OUT gets waits.json ([{page, visit, what, ms}]) and, per page and visit, a
// picture of the window a moment after the click: <page>-<visit>.png.
const { chromium } = await import(Bun.env.PLAYWRIGHT_CORE);

enum Walk {
  LateMs = 300,
  PictureMs = 700,
  SettleMs = 1500,
  Visits = 2,
}

/** Each page: its name, its link in the sidebar, and words it shows when drawn. */
const pages: readonly [string, string, string][] = [
  ['calendar', '/calendar', 'Personal'],
  ['store', '/apps', 'Store'],
  ['storage', '/storage', 'Storage'],
  ['repos', '/repos', 'garden-planner'],
  ['wikis', '/wikis', 'Pick a wiki'],
  ['cloud', '/cloud/files', 'Plans.md'],
  ['overview', '/', 'Plans.md'],
];

const [base, proxy, username, password, out] = Bun.argv.slice(2);
const browser = await chromium.launch({ channel: 'chromium', proxy: { server: proxy } });
const context = await browser.newContext({
  ignoreHTTPSErrors: true,
  viewport: { width: 1280, height: 800 },
  deviceScaleFactor: 2,
  locale: 'en-US',
  timezoneId: 'Europe/Bratislava',
  reducedMotion: 'reduce',
});
const signedIn = await context.request.post(`${base}/auth/api/firstfactor`, { data: { username, password } });
if (!signedIn.ok()) throw new Error(`signing in: ${signedIn.status()}`);

/* Looks at every frame, as a person does, and keeps what it saw. */
await context.addInitScript(() => {
  localStorage.setItem('losos-mesh-notice', 'dismissed');
  localStorage.setItem('losos.installOffer.trustDismissed', '1');
  if (window.top !== window) return;
  const seen = (element) => element.checkVisibility() && element.getBoundingClientRect().width > 0;
  const waiting = () => {
    const drawn = [...document.querySelectorAll('[data-slot=spinner], [data-slot=skeleton], [data-testid=no-page]')].find(seen);
    if (drawn !== undefined) return drawn.getAttribute('data-slot') ?? 'no-page';
    const main = document.querySelector('main');
    if (main === null) return 'no page';
    return main.innerText.trim() === '' && main.querySelector('svg, img, canvas, iframe, input') === null ? 'empty page' : null;
  };
  let last = performance.now();
  const look = () => {
    const now = performance.now();
    const what = waiting();
    // Session storage outlives a page load, which is a wait of its own.
    if (what !== null) {
      const waits = JSON.parse(sessionStorage.getItem('waits') ?? '{}');
      waits[what] = (waits[what] ?? 0) + now - last;
      sessionStorage.setItem('waits', JSON.stringify(waits));
    }
    last = now;
    requestAnimationFrame(look);
  };
  requestAnimationFrame(look);
});

const page = await context.newPage();
const errors: string[] = [];
page.on('pageerror', (error) => errors.push(String(error)));
const shown = (words: string) => page.locator('main').getByText(words).first().waitFor({ timeout: 120000 });
const saw = (): Promise<Record<string, number>> =>
  page.evaluate(() => {
    const waits = JSON.parse(sessionStorage.getItem('waits') ?? '{}');
    sessionStorage.removeItem('waits');
    return waits;
  });

await page.goto(base, { timeout: 120000 });
await shown('Plans.md');
await page.waitForLoadState('networkidle').catch(() => undefined);
const slow = await context.newCDPSession(page);
await slow.send('Network.enable');
await slow.send('Network.emulateNetworkConditions', { offline: false, latency: Walk.LateMs, downloadThroughput: -1, uploadThroughput: -1 });
await saw();

const waits: { page: string; visit: number; what: string; ms: number }[] = [];
for (let visit = 1; visit <= Walk.Visits; visit++) {
  for (const [name, href, words] of pages) {
    // Straight to the link, with no pointer over it first to fetch it early.
    await page.getByRole('navigation').locator(`a[href="${href}"]`).first().evaluate((link: HTMLElement) => link.click());
    await page.waitForTimeout(Walk.PictureMs);
    await page.screenshot({ path: `${out}/${name}-${visit}.png`, timeout: 60000 }).catch((error) => console.log(`no picture of ${name}: ${error}`));
    await shown(words);
    await page.waitForTimeout(Walk.SettleMs);
    for (const [what, ms] of Object.entries(await saw())) waits.push({ page: name, visit, what, ms: Math.round(ms) });
  }
}
await Bun.write(`${out}/waits.json`, JSON.stringify(waits, null, 1));
console.log(JSON.stringify(waits));
await browser.close();
if (errors.length > 0) throw new Error(errors.join('\n'));
