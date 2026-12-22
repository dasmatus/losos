/* Signing in with `losos` and setting up this computer, in the LosOS app's
 * frontend (src/native) in Chromium. Tauri's `window.__TAURI__` is a fake
 * that keeps a desk as src-tauri/src/desk.rs does, under the app's CSP.
 *
 * Checks: a missing `losos` is downloaded before the sign-in, and one that
 * is there is not; a sign-in that stops says why and offers both ways on;
 * the three switches, one button, and what each command came to; the page
 * runs nothing by itself.
 *
 * LOSOS_SHOTS=<dir> also writes a screenshot of each screen there. */

import type { Page } from 'playwright';
import type { View } from '../src/native/desk';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const conf = (await Bun.file(`${import.meta.dirname}/../src-tauri/tauri.conf.json`).json()) as {
  app: { security: { csp: string } };
};
const { origin, close } = await serve({ dist: 'dist-native' });
const browser = await launch();
const { check, finish } = runner();
const shots = Bun.env.LOSOS_SHOTS;

interface Fake {
  view: View;
  found: boolean;
  /** Commands that are refused, and what they say. */
  refuse: Record<string, string>;
}

type InPage = { __calls: { command: string; args: Record<string, unknown> }[]; __violations: string[]; __fake: Fake };

const nobody: View = { url: null, name: null, running: false, steps: [], tools: [], problem: null };
const eva: View = { ...nobody, url: 'https://mattbox.local', name: 'eva' };

async function open(fake: Partial<Fake> = {}, platform = 'windows', locale = 'en-GB'): Promise<Page> {
  const context = await browser.newContext({ viewport: { width: 440, height: 800 }, locale });
  const page = await context.newPage();
  await page.route('**/native.html', async (route) => {
    const response = await route.fetch();
    await route.fulfill({ response, headers: { ...response.headers(), 'content-security-policy': conf.app.security.csp } });
  });
  await page.addInitScript(
    ({ fake, platform }) => {
      const w = window as unknown as Record<string, unknown> & InPage;
      w.__LOSOS_FORCE_PLATFORM__ = platform;
      w.__calls = [];
      w.__violations = [];
      w.__fake = fake;
      document.addEventListener('securitypolicyviolation', (e) => w.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
      const tools = [
        { id: 'claude-code', name: 'Claude Code', installed: false },
        { id: 'codex', name: 'Codex', installed: false },
      ];
      const answers: Record<string, () => unknown> = {
        desk: () => structuredClone(w.__fake.view),
        hosts: () => [],
        discover: () => [],
        probe: () => ({ url: 'https://mattbox.local', certificate: null, pinned: null, changed: false }),
        losos_state: () => ({ published: true, found: w.__fake.found }),
        tools: () => tools,
      };
      const invoke = async (command: string, args: Record<string, unknown> = {}) => {
        w.__calls.push({ command, args });
        const refused = w.__fake.refuse[command];
        if (refused !== undefined) throw { code: 'losos::test', message: refused, help: 'Then this.' };
        return answers[command]?.() ?? null;
      };
      w.__TAURI__ = { core: { invoke } };
    },
    { fake: { view: nobody, found: true, refuse: {}, ...fake }, platform },
  );
  await page.goto(`${origin}/native.html`);
  return page;
}

const calls = (page: Page) => page.evaluate(() => (window as unknown as InPage).__calls);
const made = async (page: Page, command: string) => (await calls(page)).filter((call) => call.command === command);
const waitFor = (page: Page, command: string) =>
  page.waitForFunction((name) => (window as unknown as InPage).__calls.some((c) => c.command === name), command);
const see = (page: Page, view: View) => page.evaluate((next) => void ((window as unknown as InPage).__fake.view = next), view);
const connect = async (page: Page) => {
  await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
  await page.getByRole('button', { name: 'Continue' }).click();
};
const done = async (page: Page, name: string) => {
  if (shots) await page.screenshot({ path: `${shots}/${name}.png`, animations: 'disabled' });
  assert.deepEqual(await page.evaluate(() => (window as unknown as InPage).__violations), []);
  await page.context().close();
};

await check('a missing losos is downloaded, then signs in', async () => {
  const page = await open({ found: false });
  await connect(page);
  await waitFor(page, 'sign_in');
  const order = (await calls(page)).map((call) => call.command).filter((c) => ['losos_get', 'sign_in', 'open_box'].includes(c));
  assert.deepEqual(order, ['losos_get', 'sign_in']);
  assert.deepEqual((await made(page, 'sign_in'))[0]?.args, { url: 'https://mattbox.local', accepted: null });
  await page.getByRole('status').getByText('Signing in to mattbox.local').waitFor();
  await done(page, 'signing-in');
});

await check('a losos that is here is not downloaded again', async () => {
  const page = await open();
  await connect(page);
  await waitFor(page, 'sign_in');
  assert.deepEqual(await made(page, 'losos_get'), []);
  await done(page, 'found');
});

await check('a download that fails says why, and the box still opens without losos', async () => {
  const page = await open({ found: false, refuse: { losos_get: 'could not reach GitHub' } });
  await connect(page);
  await page.getByText('could not reach GitHub Then this.').waitFor();
  assert.deepEqual(await made(page, 'sign_in'), []);
  await page.getByRole('button', { name: 'Try again' }).click();
  await page.waitForFunction(() => (window as unknown as InPage).__calls.filter((c) => c.command === 'losos_get').length === 2);
  await page.getByRole('button', { name: 'Open without it' }).click();
  await waitFor(page, 'open_box');
  await done(page, 'stuck');
});

await check('a sign-in turned down at LosOS Login says so on the way back', async () => {
  const problem = { code: 'losos::login', message: 'The sign-in was denied', help: null };
  const page = await open({ view: { ...nobody, url: 'https://mattbox.local', problem } });
  await page.getByText('The sign-in was denied').waitFor();
  await page.getByRole('button', { name: 'Back' }).click();
  assert.equal(await page.getByRole('textbox', { name: 'Box address' }).inputValue(), 'https://mattbox.local');
  await done(page, 'denied');
});

for (const platform of ['macos', 'windows']) {
  await check(`${platform}: one button runs what is switched on, and each part says what came of it`, async () => {
    const page = await open({ view: eva }, platform);
    await page.getByText('Claude Code, Codex').waitFor();
    await page.getByText('Signed in as eva at mattbox.local').waitFor();
    assert.deepEqual(await made(page, 'set_up'), [], 'the page runs nothing by itself');
    const cloud = page.locator('[data-part="cloud"]');
    await (platform === 'macos' ? cloud.getByRole('checkbox') : cloud.locator('[data-slot="switch"]')).click();
    if (shots) await page.screenshot({ path: `${shots}/${platform}-setup.png`, animations: 'disabled' });
    await page.getByRole('button', { name: 'Set up', exact: true }).click();
    await waitFor(page, 'set_up');
    assert.deepEqual((await made(page, 'set_up'))[0]?.args, { parts: ['repos', 'agents'], tools: ['claude-code', 'codex'] });
    await see(page, { ...eva, running: true, steps: [{ part: 'repos', stage: 'running', detail: null }] });
    await page.getByRole('button', { name: 'Setting up…' }).waitFor();
    assert.ok(await page.getByRole('button', { name: 'Open LosOS' }).isDisabled());
    await see(page, {
      ...eva,
      steps: [
        { part: 'repos', stage: 'done', detail: 'https://mattbox.local/repos/' },
        { part: 'agents', stage: 'failed', detail: 'Codex would not start' },
      ],
    });
    await page.getByText('Codex would not start').waitFor();
    await page.locator('[data-part="repos"]').getByRole('img', { name: 'Done' }).waitFor();
    await page.getByRole('button', { name: 'Set up', exact: true }).click();
    await page.waitForFunction(() => (window as unknown as InPage).__calls.filter((c) => c.command === 'set_up').length === 2);
    assert.deepEqual((await made(page, 'set_up'))[1]?.args.parts, ['agents'], 'only what failed runs again');
    await page.getByRole('button', { name: 'Open LosOS' }).click();
    await waitFor(page, 'enter');
    await done(page, `${platform}-setup-after`);
  });
}

for (const [locale, title] of [['sk', 'Nastaviť tento počítač'], ['de', 'Diesen Computer einrichten']] as const) {
  await check(`Set up speaks ${locale}`, async () => {
    const page = await open({ view: eva }, 'windows', locale);
    await page.getByText(title, { exact: true }).waitFor();
    await done(page, `setup-${locale}`);
  });
}

await browser.close();
await close();
finish();
