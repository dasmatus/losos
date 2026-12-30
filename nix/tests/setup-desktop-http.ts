/* The last step on plain http, for nix/tests/setup-desktop.nix: LosOS Login
 * signs nobody in there, so the card's first button goes to the encrypted
 * page, where the owner types the password and is signed in.
 *
 *   bun setup-desktop-http.ts '{"http": "127.0.0.1:18080",
 *     "https": "127.0.0.1:18443", "token": "…", "password": "…", "out": "…"}'
 *
 * The tab is on the last step with the spare key, as one that set the box up
 * over http is. Prints one JSON line last. */

import { Camera } from './setup-desktop-camera.ts';

type Plan = { http: string; https: string; token: string; password: string; out: string };
const plan = JSON.parse(Bun.argv[2] ?? '{}') as Plan;
const { chromium } = await import(Bun.env.LOSOS_PLAYWRIGHT ?? 'playwright');
const { shot } = new Camera(plan.out);

const names = `MAP mattbox.local:80 ${plan.http}, MAP mattbox.local:443 ${plan.https}`;
const browser = await chromium.launch({ args: ['--no-sandbox', `--host-resolver-rules=${names}`] });
const context = await browser.newContext({
  viewport: { width: 1280, height: 800 },
  ignoreHTTPSErrors: true,
  locale: 'en-US',
  reducedMotion: 'reduce',
});
await context.addInitScript((token: string) => {
  if (location.protocol !== 'http:' || sessionStorage.getItem('losos-token') !== null) return;
  const progress = { step: 'finish', account: 'notshared', login: 'matus', keyShown: true, signedIn: null };
  sessionStorage.setItem('losos-token', token);
  sessionStorage.setItem('losos-setup-progress', JSON.stringify(progress));
}, plan.token);
const page = await context.newPage();
page.setDefaultTimeout(120000);

await page.goto('http://mattbox.local/');
const note = page.getByTestId('desktop-spare-key');
await note.waitFor();
await page.waitForLoadState('networkidle');
await page.waitForTimeout(1500);
await shot(page, 'preview-http');
const card = await note.innerText();

// The address carries the way back, so the sign-in ends on the box's page.
await page.getByRole('link', { name: 'Sign in', exact: true }).click();
await page.waitForURL(/^https:[/][/]mattbox[.]local[/]auth[/]/);
await page.locator('input[autocomplete~="username"]').first().fill('matus');
await page.locator('input[type="password"]').first().fill(plan.password);
await shot(page, 'http-to-login');
await page.keyboard.press('Enter');
await page.waitForURL((url: URL) => url.protocol === 'https:' && url.pathname === '/');
await page.getByTestId('signed-in-avatar').waitFor();
const after = await page.evaluate(async () => {
  const me = await fetch('/api/me', { cache: 'no-store' });
  return { me: me.ok ? (await me.json()).name : me.status, token: sessionStorage.getItem('losos-token') };
});
await browser.close();
console.log(JSON.stringify({ card, ...after }));
