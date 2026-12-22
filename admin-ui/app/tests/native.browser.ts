/* The LosOS app's frontend (src/native, bundled to dist-native/ by
 * scripts/build-native.ts) in Chromium, with Tauri's `window.__TAURI__`
 * replaced by a fake that answers the app's commands the way
 * src-tauri/src/lib.rs does. The page runs under the app's own
 * CSP (tauri.conf.json), so an inline style or an injected <style> fails
 * here first.
 *
 * Checks: a typed address with a public certificate opens with accepted
 * null; a self-signed box asks for its fingerprint before the web UI
 * loads, "They match" opens with that certificate; a changed certificate
 * shows the error and opens nothing; found and saved boxes go through
 * probe before open_box; Connect renders in en, sk and de.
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

/* What `probe` answers about the box's certificate. */
type ProbeKind = 'public' | 'self-signed' | 'changed';

/* The fake Tauri: commands answered from `signedIn`, every call recorded. */
async function open(
  platform: string,
  signedIn: boolean,
  locale = 'en-GB',
  colorScheme: 'light' | 'dark' = 'light',
  probeKind: ProbeKind = 'self-signed',
): Promise<Page> {
  const context = await browser.newContext({ viewport: { width: 440, height: 800 }, colorScheme, locale });
  const page = await context.newPage();
  await page.route('**/native.html', async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, headers: { ...response.headers(), 'content-security-policy': APP_CSP } });
  });
  await page.route(/^https?:\/\/(?!127\.0\.0\.1)/, (route) => route.abort());
  await page.addInitScript(
    ({ platform, signedIn, pin, box, probeKind }) => {
      const w = window as unknown as Record<string, unknown> & Calls;
      w.__LOSOS_FORCE_PLATFORM__ = platform;
      w.__calls = [];
      w.__violations = [];
      document.addEventListener('securitypolicyviolation', (e) => w.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
      const answer = (command: string, args: Record<string, unknown>): unknown => {
        switch (command) {
          case 'hosts':
            return signedIn
              ? [{ url: box, kind: 'box', signedIn: true, pinned: pin }]
              : [{ url: 'https://homebox.local', kind: 'box', signedIn: false, pinned: pin }];
          case 'discover':
            return [
              { name: 'mattbox', url: box, version: '26.12', addresses: ['192.168.1.20'] },
              { name: 'officebox', url: 'https://officebox.local', version: null, addresses: [] },
            ];
          case 'probe': {
            const requested = String(args.url);
            const url = requested.startsWith('https://') ? requested : box;
            if (probeKind === 'changed') return { url, certificate: pin, pinned: '0'.repeat(64), changed: true };
            if (probeKind === 'public') return { url, certificate: null, pinned: null, changed: false };
            return { url, certificate: pin, pinned: null, changed: false };
          }
          case 'desk':
            return { url: null, name: null, running: false, steps: [], tools: [], problem: null };
          case 'losos_state':
            return { published: false, found: false };
          case 'open_box':
          case 'set_title':
          case 'set_glass':
            return null;
          default:
            throw new Error(`unknown command ${command}`);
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
    { platform, signedIn, pin: PIN, box: BOX, probeKind },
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

const KNOWN_COMMANDS = ['hosts', 'discover', 'probe', 'open_box', 'set_title', 'set_glass', 'desk', 'losos_state'];

for (const platform of ['macos', 'windows']) {
  await check(`${platform}: a typed address with a public certificate opens with accepted null`, async () => {
    const page = await open(platform, false, 'en-GB', 'light', 'public');
    await page.getByText('Found on this network · 26.12').waitFor();
    await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
    await page.getByRole('button', { name: 'Continue' }).click();
    await waitForCommand(page, 'open_box');
    const made = await calls(page);
    const probeAt = made.findIndex((c) => c.command === 'probe');
    const openAt = made.findIndex((c) => c.command === 'open_box');
    assert.ok(probeAt >= 0, 'probe ran first');
    assert.ok(openAt > probeAt, 'probe before open_box');
    assert.equal(made[probeAt]?.args.url, 'mattbox.local');
    assert.deepEqual(made[openAt]?.args, { url: BOX, accepted: null }, 'open_box called with accepted null');
    assert.equal(await page.getByText('Check the certificate').count(), 0, 'no certificate step');
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a self-signed box shows its fingerprint before the web UI loads`, async () => {
    const page = await open(platform, false);
    await page.getByText('Found on this network · 26.12').waitFor();
    await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
    await shoot(page, `${platform}-connect`);
    await page.getByRole('button', { name: 'Continue' }).click();
    await page.getByText('Check the certificate').waitFor();
    await page.getByText('A1B2 C3D4 E5F6').waitFor();
    assert.ok(!(await calls(page)).some((c) => c.command === 'open_box'), 'no web UI before the fingerprint is confirmed');
    await shoot(page, `${platform}-certificate`);
    await page.getByRole('button', { name: 'They match' }).click();
    await waitForCommand(page, 'open_box');
    const made = await calls(page);
    const opened = made.find((c) => c.command === 'open_box');
    assert.equal(opened?.args.url, BOX, 'the box URL loads in this window');
    assert.equal(opened?.args.accepted, PIN, 'open_box called with that certificate');
    assert.ok(!made.some((c) => !KNOWN_COMMANDS.includes(c.command)), 'no other commands');
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a changed certificate shows the error and opens nothing`, async () => {
    const page = await open(platform, false, 'en-GB', 'light', 'changed');
    await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
    await page.getByRole('button', { name: 'Continue' }).click();
    await page.getByText('The certificate has changed. Check it before connecting.').waitFor();
    const made = await calls(page);
    assert.ok(made.some((c) => c.command === 'probe'), 'probe ran');
    assert.ok(!made.some((c) => c.command === 'open_box'), 'no open_box on a changed certificate');
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a box found on the network still needs its certificate confirmed before the web UI`, async () => {
    const page = await open(platform, false);
    await page.getByRole('button', { name: /officebox\.local/ }).click();
    await page.getByText('Check the certificate').waitFor();
    const made = await calls(page);
    const probeAt = made.findIndex((c) => c.command === 'probe' && c.args.url === 'https://officebox.local');
    assert.ok(made.some((c) => c.command === 'discover'), 'the Connect screen looks on the network');
    assert.ok(probeAt >= 0, 'a found box goes through probe');
    assert.equal(made.find((c) => c.command === 'probe')?.args.url, 'https://officebox.local');
    assert.ok(!made.some((c) => c.command === 'open_box'), 'being found trusts nothing');
    await page.getByRole('button', { name: 'They match' }).click();
    await waitForCommand(page, 'open_box');
    const after = await calls(page);
    const openAt = after.findIndex((c) => c.command === 'open_box');
    assert.ok(openAt > probeAt, 'probe before open_box');
    assert.equal(after[openAt]?.args.url, 'https://officebox.local');
    assert.equal(after[openAt]?.args.accepted, PIN);
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a saved box tap goes through probe`, async () => {
    const page = await open(platform, false, 'en-GB', 'light', 'public');
    await page.getByRole('button', { name: /homebox\.local/ }).waitFor();
    await page.getByRole('button', { name: /homebox\.local/ }).click();
    await waitForCommand(page, 'open_box');
    const made = await calls(page);
    const probeAt = made.findIndex((c) => c.command === 'probe' && c.args.url === 'https://homebox.local');
    const openAt = made.findIndex((c) => c.command === 'open_box');
    assert.ok(probeAt >= 0, 'a saved box tap goes through probe');
    assert.ok(openAt > probeAt, 'probe before open_box');
    assert.equal(made[openAt]?.args.url, 'https://homebox.local');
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

await check('macos: primary buttons are tinted, not white on white', async () => {
  const page = await open('macos', false);
  await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByText('Check the certificate').waitFor();
  const reading = await page.getByRole('button', { name: 'They match' }).evaluate((button) => {
    const tint = button.querySelector('[data-slot="liquid-glass-tint"]') ?? button;
    const tintStyle = getComputedStyle(tint);
    return {
      background: tintStyle.backgroundColor,
      color: getComputedStyle(button).color,
    };
  });
  const transparent = reading.background === 'transparent' || reading.background === 'rgba(0, 0, 0, 0)';
  const white = reading.background === 'rgb(255, 255, 255)' || reading.background === 'rgba(255, 255, 255, 1)';
  assert.ok(!transparent, `background is transparent: ${reading.background}`);
  assert.ok(!white, `background is white: ${reading.background}`);
  assert.ok(reading.color !== reading.background, `label colour equals background: ${reading.color}`);
  await page.context().close();
});

await browser.close();
await close();
finish();
