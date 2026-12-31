/* The LosOS app's Connect screen in Chromium, for the native*.browser.ts
 * checks: dist-native under the app's own CSP (tauri.conf.json), with
 * Tauri's `window.__TAURI__` replaced by a fake that answers the app's
 * commands as src-tauri/src/lib.rs does.
 *
 * LOSOS_SHOTS=<dir> also writes a screenshot of each screen there. */

import type { Page } from 'playwright';
import { launch, serve } from './harness.ts';

/* The policy the app is served under, and the box its screens show. */
export enum Shown {
  Policy = "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data: blob:; font-src 'self'; connect-src ipc: http://ipc.localhost; object-src 'none'; base-uri 'none'; frame-ancestors 'none'",
  Pin = 'a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90',
  Box = 'https://mattbox.local',
}

const { origin, close } = await serve({ dist: 'dist-native' });
const browser = await launch();
const shots = Bun.env.LOSOS_SHOTS;

export const shut = async () => {
  await browser.close();
  await close();
};

interface Calls {
  __calls: { command: string; args: Record<string, unknown> }[];
  __violations: string[];
}

/* What `probe` answers about the box's certificate. */
type ProbeKind = 'public' | 'self-signed' | 'known' | 'changed' | 'silent' | 'waiting';

/** What the app knows when it opens: boxes, or nothing at all. `last` is a
 *  start after a box was opened, `last-losos` one with `losos` to sign in. */
type Boxes = 'some' | 'none' | 'edge' | 'edge-saved' | 'last' | 'last-losos';

/* The fake Tauri: commands answered from `signedIn`, every call recorded. */
export async function open(
  platform: string,
  signedIn: boolean,
  locale = 'en-GB',
  colorScheme: 'light' | 'dark' = 'light',
  probeKind: ProbeKind = 'self-signed',
  boxes: Boxes = 'some',
): Promise<Page> {
  const context = await browser.newContext({ viewport: { width: 440, height: 800 }, colorScheme, locale });
  const page = await context.newPage();
  await page.route('**/native.html', async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, headers: { ...response.headers(), 'content-security-policy': Shown.Policy } });
  });
  await page.route(/^https?:\/\/(?!127\.0\.0\.1)/, (route) => route.abort());
  await page.addInitScript(
    ({ platform, signedIn, pin, box, probeKind, boxes }) => {
      const w = window as unknown as Record<string, unknown> & Calls;
      w.__LOSOS_FORCE_PLATFORM__ = platform;
      w.__calls = [];
      w.__violations = [];
      document.addEventListener('securitypolicyviolation', (e) => w.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
      const answer = (command: string, args: Record<string, unknown>): unknown => {
        switch (command) {
          case 'hosts':
            if (boxes === 'none' || boxes === 'edge') return [];
            return signedIn
              ? [{ url: box, kind: 'box', signedIn: true, pinned: pin }]
              : [{ url: 'https://homebox.local', kind: 'box', signedIn: false, pinned: pin }];
          case 'discover':
            if (boxes === 'none') return [];
            return [
              { name: 'mattbox', url: box, version: '26.12', addresses: ['192.168.1.20'] },
              { name: 'officebox', url: 'https://officebox.local', version: null, addresses: [] },
            ];
          case 'edges':
            return boxes.startsWith('edge') ? [{ name: 'losos-edge', url: 'http://losos-edge.local:8443', boxes: ['mattbox'] }] : [];
          case 'edge_box':
            return args.name === 'anna' ? 'mattbox' : args.name === 'jana' ? 'elsewhere' : null;
          case 'probe': {
            const requested = String(args.url);
            const url = requested.startsWith('https://') ? requested : box;
            if (probeKind === 'silent') throw { code: 'losos::unreachable', message: `Cannot reach ${url}: Dns Failed`, help: null };
            if (probeKind === 'waiting') return new Promise(() => {});
            if (probeKind === 'known') return { url, certificate: pin, pinned: pin, changed: false };
            if (probeKind === 'changed') return { url, certificate: pin, pinned: '0'.repeat(64), changed: true };
            if (probeKind === 'public') return { url, certificate: null, pinned: null, changed: false };
            return { url, certificate: pin, pinned: null, changed: false };
          }
          case 'desk':
            return { url: null, name: null, running: false, steps: [], tools: [], problem: null, straight: boxes.startsWith('last') ? 'https://homebox.local' : null };
          case 'losos_state':
            return { published: boxes === 'last-losos', found: false };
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
    { platform, signedIn, pin: Shown.Pin, box: Shown.Box, probeKind, boxes },
  );
  await page.goto(`${origin}/native.html`);
  return page;
}

export const calls = (page: Page) => page.evaluate(() => (window as unknown as Calls).__calls);
export const violations = (page: Page) => page.evaluate(() => (window as unknown as Calls).__violations);
export const waitForCommand = (page: Page, command: string) =>
  page.waitForFunction((name) => (window as unknown as Calls).__calls.some((c) => c.command === name), command);
export const shoot = async (page: Page, name: string) => {
  if (shots) await page.screenshot({ path: `${shots}/${name}.png`, animations: 'disabled' });
};

/** From whatever the app offers to the empty field, with `address` in it. */
export const typeAddress = async (page: Page, address: string) => {
  await page.getByRole('button', { name: 'It is another one' }).click();
  await page.getByRole('textbox', { name: 'Box address' }).fill(address);
};

/** The list of boxes, once the ones on the network have answered. */
export const boxList = async (page: Page) => {
  const list = page.getByRole('combobox', { name: /Boxes found here|Zariadenia nájdené tu|Hier gefundene Boxen/ });
  await list.waitFor();
  return list;
};

/** Another box than the one the app offers, chosen from the list. */
export const pickBox = async (page: Page, name: string) => {
  await (await boxList(page)).selectOption({ label: name });
  await page.getByRole('button', { name: 'Go there' }).click();
};
