/* The LosOS app's frontend (src/native, bundled to dist-native/ by
 * scripts/build-native.ts) in Chromium, with Tauri's `window.__TAURI__`
 * replaced by a fake that answers the app's commands the way
 * src-tauri/src/lib.rs and losos::app do. The page runs under the app's own
 * CSP (tauri.conf.json), so an inline style or an injected <style> fails
 * here first.
 *
 * Checks: a self-signed box asks for its fingerprint before the web UI
 * loads, Connect opens the box's own web UI in this window (no external
 * browser, no device-code sign-in), saved and found boxes are listed,
 * and Connect renders in en, sk and de.
 *
 * LOSOS_SHOTS=<dir> also writes a screenshot of each screen there. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const APP_CSP =
  "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data: blob:; font-src 'self'; connect-src ipc: http://ipc.localhost; object-src 'none'; base-uri 'none'; frame-ancestors 'none'";

const PIN = 'a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90';
const BOX = 'https://mattbox.local';

const { origin, close } = await serve({ dist: 'dist-native' });
const browser = await launch();
const { check, finish } = runner();
const shots = Bun.env.LOSOS_SHOTS;

interface Calls {
  __calls: { command: string; args: Record<string, unknown> }[];
  __violations: string[];
}

/* The fake Tauri: commands answered from `signedIn`, every call recorded. */
async function open(platform: string, signedIn: boolean, locale = 'en-GB', colorScheme: 'light' | 'dark' = 'light'): Promise<Page> {
  const context = await browser.newContext({ viewport: { width: 440, height: 800 }, colorScheme, locale });
  const page = await context.newPage();
  await page.route('**/native.html', async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, headers: { ...response.headers(), 'content-security-policy': APP_CSP } });
  });
  await page.route(/^https?:\/\/(?!127\.0\.0\.1)/, (route) => route.abort());
  await page.addInitScript(
    ({ platform, signedIn, pin, box }) => {
      const w = window as unknown as Record<string, unknown> & Calls;
      w.__LOSOS_FORCE_PLATFORM__ = platform;
      w.__calls = [];
      w.__violations = [];
      document.addEventListener('securitypolicyviolation', (e) => w.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
      let signed = signedIn;
      const docs: Record<string, unknown> = {
        '/api/health': { ok: true },
        '/api/status': { state: 'building', message: 'Turning on LosOS Cloud' },
        '/api/storage': { usedBytes: 412_000_000_000, totalBytes: 1_000_000_000_000 },
      };
      const answer = (command: string, args: Record<string, unknown>): unknown => {
        switch (command) {
          case 'hosts':
            return signed
              ? [{ url: box, kind: 'box', signedIn: true, pinned: pin }]
              : [{ url: 'https://homebox.local', kind: 'box', signedIn: false, pinned: pin }];
          case 'discover':
            return [
              { name: 'mattbox', url: box, version: '26.12', addresses: ['192.168.1.20'] },
              { name: 'officebox', url: 'https://officebox.local', version: null, addresses: [] },
            ];
          case 'probe':
            return { url: String(args.url).startsWith('https://') ? String(args.url) : box, certificate: pin, pinned: null, changed: false };
          case 'open_web_ui':
            signed = true;
            return null;
          case 'call':
            return { status: 200, body: docs[String(args.path)] ?? {} };
          case 'sign_out':
            signed = false;
            return true;
          default:
            return null;
        }
      };
      w.__TAURI__ = {
        core: {
          invoke: async (command: string, args: Record<string, unknown> = {}) => {
            w.__calls.push({ command, args });
            return answer(command, args);
          },
        },
      };
    },
    { platform, signedIn, pin: PIN, box: BOX },
  );
  await page.goto(`${origin}/native.html`);
  return page;
}

const calls = (page: Page) => page.evaluate(() => (window as unknown as Calls).__calls);
const violations = (page: Page) => page.evaluate(() => (window as unknown as Calls).__violations);
const waitForCommand = (page: Page, command: string) =>
  page.waitForFunction((name) => (window as unknown as Calls).__calls.some((c) => c.command === name), command);
const shoot = async (page: Page, name: string) => {
  if (shots) await page.screenshot({ path: `${shots}/${name}.png`, animations: 'disabled' });
};

for (const platform of ['macos', 'windows']) {
  await check(`${platform}: a self-signed box shows its fingerprint before the web UI loads`, async () => {
    const page = await open(platform, false);
    await page.getByText('Found on this network · 26.12').waitFor();
    await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
    await shoot(page, `${platform}-connect`);
    await page.getByRole('button', { name: 'Continue' }).click();
    await page.getByText('Check the certificate').waitFor();
    await page.getByText('A1B2 C3D4 E5F6').waitFor();
    assert.ok(!(await calls(page)).some((c) => c.command === 'open_web_ui'), 'no web UI before the fingerprint is confirmed');
    await shoot(page, `${platform}-certificate`);
    await page.getByRole('button', { name: 'They match' }).click();
    await waitForCommand(page, 'open_web_ui');
    const made = await calls(page);
    assert.equal(made.find((c) => c.command === 'open_web_ui')?.args.url, BOX, 'the box URL loads in this window');
    assert.ok(!made.some((c) => c.command === 'open_link'), 'no external browser');
    assert.ok(!made.some((c) => c.command === 'begin_sign_in'), 'no device-code sign-in in the app');
    assert.ok(!made.some((c) => c.command === 'finish_sign_in'), 'nothing to wait for in another app');
    await shoot(page, `${platform}-web-ui`);
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a box found on the network still needs its certificate confirmed before the web UI`, async () => {
    const page = await open(platform, false);
    await page.getByRole('button', { name: /officebox\.local/ }).click();
    await page.getByText('Check the certificate').waitFor();
    const made = await calls(page);
    assert.ok(made.some((c) => c.command === 'discover'), 'the Connect screen looks on the network');
    assert.equal(made.find((c) => c.command === 'probe')?.args.url, 'https://officebox.local');
    assert.ok(!made.some((c) => c.command === 'open_web_ui'), 'being found trusts nothing');
    await page.getByRole('button', { name: 'They match' }).click();
    await waitForCommand(page, 'open_web_ui');
    const after = await calls(page);
    assert.equal(after.find((c) => c.command === 'open_web_ui')?.args.url, 'https://officebox.local');
    assert.ok(!after.some((c) => c.command === 'open_link'), 'no external browser');
    assert.ok(!after.some((c) => c.command === 'begin_sign_in'), 'no device-code sign-in in the app');
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  for (const [locale, nearby] of [['en-GB', 'On this network'], ['sk', 'V tejto sieti'], ['de', 'In diesem Netzwerk']]) {
    await check(`${platform}: the Connect screen lists saved and found boxes in ${locale}`, async () => {
      const page = await open(platform, false, locale);
      await page.getByText(nearby, { exact: true }).waitFor();
      await page.getByText('officebox.local').waitFor();
      await page.getByText('homebox.local').waitFor();
      await page.waitForTimeout(800); // let the SPA set's rise-in settle before the picture
      await shoot(page, `${platform}-connect-${locale.slice(0, 2)}`);
      await page.context().close();
    });
  }
}

await browser.close();
await close();
finish();
