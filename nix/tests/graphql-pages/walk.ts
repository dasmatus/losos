/* A laptop's browser signs in to a real box and opens every page of the
 * admin UI. Every answer of every GraphQL API is read on its way in.
 *
 *   walk-pages https://192.168.1.1 NAME PASSWORD /tmp/shots PATH...
 *
 * With `nobody` or `unclaimed` for a name it signs nobody in, and with `spare` the password
 * is the box's spare key. It prints one line per page and fails on a fault:
 * a question the schema refuses, a 401, a server error, or a page that
 * throws. */

interface Refusal {
  message: string;
  path?: string[];
  extensions?: { status?: number };
}

interface Answer {
  status(): number;
  text(): Promise<string>;
  url(): string;
  finished(): Promise<Error | null>;
  request(): { postData(): string | null; failure(): { errorText: string } | null };
}

interface Page {
  waitForTimeout(ms: number): Promise<void>;
  locator(selector: string): { count(): Promise<number> };
}

const { chromium } = await import(Bun.env.PLAYWRIGHT_CORE ?? 'playwright-core');
const [base, username, password, shots, ...paths] = Bun.argv.slice(2) as [string, string, string, string, ...string[]];

const stranger = ['nobody', 'unclaimed'].includes(username);
const faults: string[] = [];
const fields = new Set<string>();

/** Refusals a page is written for: not yours, not there, not now. */
function expected(refusal: Refusal): boolean {
  return [403, 404, 409, 503].includes(refusal.extensions?.status ?? 0);
}

async function read(path: string, response: Answer): Promise<void> {
  const cut = await response.finished();
  const { pathname, search } = new URL(response.url());
  const asked = `${pathname} ${response.request().postData() ?? decodeURIComponent(search)}`;
  if (cut !== null) {
    // The page stopped waiting: a pane that closed, or one that asks anew.
    if (response.request().failure()?.errorText === 'net::ERR_ABORTED') console.log(`  given up by ${path}: ${asked.slice(0, 60)}`);
    else faults.push(`${path}: ${cut.message} for ${asked.slice(0, 200)}`);
    return;
  }
  const text = await response.text();
  if (response.status() !== 200 || !text.startsWith('{')) {
    faults.push(`${path}: ${response.status()} ${text.slice(0, 200)} for ${asked.slice(0, 200)}`);
    return;
  }
  const body = JSON.parse(text) as { data?: object | null; errors?: Refusal[] };
  for (const field of Object.keys(body.data ?? {})) fields.add(field);
  for (const refusal of body.errors ?? []) {
    if (expected(refusal)) console.log(`  refused on ${path}: ${JSON.stringify(refusal)}`);
    else faults.push(`${path}: ${JSON.stringify(refusal)}`);
  }
}

/** 1 for a question to one of the box's GraphQL APIs, so that they can be
 *  counted. */
function graph(url: string): number {
  return new URL(url).pathname.endsWith('/graphql') ? 1 : 0;
}

/** Every question answered and no placeholder left, twice in a row. A box
 *  with no edge never stops searching for one, and says so. */
async function settled(page: Page, open: () => number): Promise<boolean> {
  const waiting = page.locator('main :is([data-slot=skeleton], [data-slot=spinner]:not(:has-text("Searching"))):visible');
  let quiet = 0;
  for (let second = 0; second < 180 && quiet < 2; second += 2) {
    await page.waitForTimeout(2_000);
    quiet = open() === 0 && (await waiting.count()) === 0 ? quiet + 1 : 0;
  }
  return quiet === 2;
}

const browser = await chromium.launch({ channel: 'chromium', args: ['--disable-gpu'] });
const context = await browser.newContext({ ignoreHTTPSErrors: true, reducedMotion: 'reduce', viewport: { width: 1280, height: 900 } });
// Under emulation a page may need a minute for what takes a second.
context.setDefaultTimeout(240_000);
if (username === 'spare') {
  await context.addInitScript((key: string) => sessionStorage.setItem('losos-token', key), password);
} else if (!stranger) {
  const signed = await context.request.post(`${base}/auth/api/firstfactor`, { data: { username, password } });
  if (!signed.ok()) throw new Error(`${username} was not signed in: ${signed.status()}`);
}

for (const path of paths) {
  const page = await context.newPage();
  const reads: Promise<void>[] = [];
  let asked = 0;
  let open = 0;
  page.on('request', (request) => (open += graph(request.url())));
  page.on('requestfinished', (request) => (open -= graph(request.url())));
  page.on('requestfailed', (request) => (open -= graph(request.url())));
  page.on('response', (response) => {
    if (graph(response.url()) === 0) return;
    asked++;
    reads.push(
      read(path, response).catch((error: Error) => {
        // An answer that comes as the page closes is nobody's any more.
        if (!page.isClosed()) faults.push(`${path}: ${error.message}`);
      }),
    );
  });
  page.on('pageerror', (error) => faults.push(`${path}: the page threw ${error.message}`));
  await page.goto(base + path, { waitUntil: 'load' });
  await page.locator(stranger ? '[role=dialog], [data-testid=wizard], main' : 'main').first().waitFor();
  // Behind the sign-in the placeholders of a page stay for as long as it does.
  if (!(await settled(page, () => open)) && !stranger) faults.push(`${path}: still loading after three minutes`);
  await Promise.all(reads);
  if (asked === 0 && !stranger) faults.push(`${path}: the page asked nothing over GraphQL`);
  await page.screenshot({ path: `${shots}/${username}${path.replaceAll('/', '-')}.png` });
  await page.close();
  console.log(`${username} ${path}: ${asked} answers`);
}

await browser.close();
console.log(`${username}: ${fields.size} fields answered: ${[...fields].sort().join(' ')}`);
for (const fault of faults) console.log(`FAULT ${fault}`);
if (faults.length > 0) throw new Error(`${faults.length} faults`);
