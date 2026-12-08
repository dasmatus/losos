/* The LosOS app's frontend (src/native, bundled to dist-native/ by
 * scripts/build-native.ts) in Chromium, with Tauri's `window.__TAURI__`
 * replaced by a fake that answers the app's commands the way
 * src-tauri/src/lib.rs and losos::app do. The page runs under the app's own
 * CSP (tauri.conf.json), so an inline style or an injected <style> fails
 * here first.
 *
 * Checks: a self-signed box asks for its fingerprint before LosOS Login
 * starts, the device code is shown, the signed-in screens read through the
 * glue only (never fetch), Apple platforms draw Opaline and nothing else,
 * and the Liquid Glass slider is kept on the device and reaches the native
 * half (set_glass) and the glass blur.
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
          case 'begin_sign_in':
            if (args.accepted !== pin) throw { code: 'losos::certificate_unconfirmed', message: 'confirm it' };
            return { url: String(args.url), link: `${box}/auth/consent/openid/device-authorization?user_code=WDJBMJHT`, userCode: 'WDJBMJHT', expiresIn: 600 };
          case 'finish_sign_in':
            return new Promise((resolve) => {
              (w as unknown as { __approve: () => void }).__approve = () => {
                signed = true;
                resolve({ name: 'matus', role: 'owner' });
              };
            });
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
const shoot = async (page: Page, name: string) => {
  if (shots) await page.screenshot({ path: `${shots}/${name}.png`, animations: 'disabled' });
};

for (const platform of ['macos', 'windows']) {
  const apple = platform === 'macos';

  await check(`${platform}: a self-signed box shows its fingerprint before LosOS Login starts`, async () => {
    const page = await open(platform, false);
    await page.getByText('Found on this network · 26.12').waitFor();
    await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
    await shoot(page, `${platform}-connect`);
    await page.getByRole('button', { name: 'Continue' }).click();
    await page.getByText('Check the certificate').waitFor();
    await page.getByText('A1B2 C3D4 E5F6').waitFor();
    assert.ok(!(await calls(page)).some((c) => c.command === 'begin_sign_in'), 'no sign-in before the fingerprint is confirmed');
    await shoot(page, `${platform}-certificate`);
    await page.getByRole('button', { name: 'They match' }).click();
    await page.getByText('WDJBMJHT').first().waitFor();
    const begun = (await calls(page)).find((c) => c.command === 'begin_sign_in');
    assert.equal(begun?.args.accepted, PIN);
    await shoot(page, `${platform}-approve`);
    await page.evaluate(() => (window as unknown as { __approve: () => void }).__approve());
    await page.getByText('Answering').waitFor();
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a box found on the network still needs its certificate confirmed and LosOS Login`, async () => {
    const page = await open(platform, false);
    await page.getByRole('button', { name: /officebox\.local/ }).click();
    await page.getByText('Check the certificate').waitFor();
    const made = await calls(page);
    assert.ok(made.some((c) => c.command === 'discover'), 'the Connect screen looks on the network');
    assert.equal(made.find((c) => c.command === 'probe')?.args.url, 'https://officebox.local');
    assert.ok(!made.some((c) => c.command === 'begin_sign_in'), 'being found trusts nothing');
    await page.getByRole('button', { name: 'They match' }).click();
    await page.getByText('WDJBMJHT').first().waitFor();
    assert.equal((await calls(page)).find((c) => c.command === 'begin_sign_in')?.args.url, 'https://officebox.local');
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

  for (const [locale, tab, follow] of [['en-GB', 'Appearance', 'Follow the system'], ['sk', 'Vzhľad', 'Podľa systému'], ['de', 'Darstellung', 'Systemeinstellung folgen']]) {
    await check(`${platform}: Appearance follows the system until set here, in ${locale}`, async () => {
      const page = await open(platform, true, locale);
      await page.getByRole(apple ? 'button' : 'tab', { name: tab }).click();
      if (apple) await page.getByRole('button', { name: follow }).waitFor();
      await page.waitForTimeout(800);
      await shoot(page, `${platform}-appearance-${locale.slice(0, 2)}`);
      await page.context().close();
    });
  }

  await check(`${platform}: dark follows the web UI's dark palette`, async () => {
    const page = await open(platform, true, 'en-GB', 'dark');
    await page.getByText('Answering').waitFor();
    await page.waitForTimeout(800);
    await shoot(page, `${platform}-overview-dark`);
    await page.context().close();
  });

  await check(`${platform}: the signed-in screens read through the glue and draw ${apple ? 'only Opaline' : 'the SPA ui set'}`, async () => {
    const page = await open(platform, true);
    await page.getByText('Answering').waitFor();
    await page.getByText('Applying changes').waitFor();
    await page.getByText(/used of/).first().waitFor();
    const paths = (await calls(page)).filter((c) => c.command === 'call').map((c) => c.args.path);
    for (const path of ['/api/health', '/api/status', '/api/storage']) assert.ok(paths.includes(path), `${path} read through the glue`);
    const glass = await page.locator('[data-slot^="glass-"]').count();
    if (apple) assert.ok(glass >= 3, `Opaline surfaces on Apple, saw ${glass}`);
    else assert.equal(glass, 0, 'no Opaline outside Apple platforms');
    const titles = (await calls(page)).filter((c) => c.command === 'set_title').map((c) => c.args.title);
    assert.equal(titles.at(-1), 'Your box', 'the native header follows the screen');
    await shoot(page, `${platform}-overview`);
    await page.getByRole(apple ? 'button' : 'tab', { name: 'Storage' }).click();
    await shoot(page, `${platform}-storage`);
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: the Liquid Glass slider is kept on the device and reaches the glass`, async () => {
    const page = await open(platform, true);
    await page.getByRole(apple ? 'button' : 'tab', { name: 'Appearance' }).click();
    const slider = page.getByRole('slider', { name: /Liquid Glass/ });
    await slider.fill('80');
    await page.getByText('80%').waitFor();
    const stored = await page.evaluate(() => localStorage.getItem('losos-app-settings'));
    assert.equal(JSON.parse(stored ?? '{}').glass, 80);
    const glassCalls = (await calls(page)).filter((c) => c.command === 'set_glass').map((c) => c.args.level);
    assert.equal(glassCalls.at(-1), 80);
    await shoot(page, `${platform}-appearance`);
    await slider.fill('0');
    assert.equal((await calls(page)).filter((c) => c.command === 'set_glass').at(-1)?.args.level, 0);
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });
}

await browser.close();
await close();
finish();
