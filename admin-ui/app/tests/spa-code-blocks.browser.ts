/* Standalone command and report blocks in the SPA outside LosOS Repos and
 * Chat (which have their own CodeBlock tests) use the shadcn base component.
 *
 *   bun tests/spa-code-blocks.browser.ts
 *
 * Needs `bun run build.ts` first: the browser checks run against the real
 * production bundle under the admin CSP, with the few lososd routes each
 * screen needs stubbed. The diagram card's Markdown is a static render of
 * the component, since the block is produced by the parser rather than a
 * route of its own.
 */

import type { Locator, Route } from 'playwright';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { Markdown } from '../src/lab/canvas/md-view.tsx';

declare global {
  interface Window {
    __violations: string[];
  }
}

const TOKEN = 'a'.repeat(64);
const BOX_ADDRESS = '192.168.122.56';
const SETTINGS = {
  sharingMyStorage: false,
  hostName: 'mattbox',
  gpuEnable: false,
  proxyEnable: false,
  clusterEnable: false,
  shareCompute: false,
  computeWindowStart: '23:00',
  computeWindowEnd: '07:00',
  hardeningApparmor: false,
  hardeningMalloc: false,
  hardeningNosmt: false,
  hardeningUsbguard: false,
};

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/* A diagram card's fenced code is the same CodeBlock, with no copy chrome:
 * there is no file behind the card to copy a command to. */
const card = renderToStaticMarkup(
  React.createElement(Markdown, {
    text: 'before\n\n```sh\nlosos login mattbox.local\n```\n',
  }),
);
assert.match(card, /data-slot="code-block"/, 'fenced card code is a CodeBlock');
assert.match(card, /data-size="sm"/, 'card code uses the small size');
assert.match(card, /data-wrap="true"/, 'long card lines wrap');
assert.match(card, /data-slot="code-block-code"/, 'content keeps the code slot');
assert.doesNotMatch(card, /style=/, 'no inline style under style-src \'self\'');

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

/* Every page records CSP violations the way the other browser checks do, so
 * a component that reaches for an inline style or a <style> element is seen
 * here, not on a box. */
async function pageAt(path: string, signedIn = true) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push((e as Error).stack ?? String(e)));
  await page.addInitScript(({ t, signIn }: { t: string; signIn: boolean }) => {
    if (signIn) window.sessionStorage.setItem('losos-token', t);
    window.localStorage.setItem('losos-tour', 'seen');
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) =>
      window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`),
    );
  }, { t: TOKEN, signIn: signedIn });
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, errors };
}

const violations = (page: import('playwright').Page): Promise<string[]> =>
  page.evaluate(() => [...new Set(window.__violations)].sort());
/* CodeBlockContent writes its line counter with CSSOM (line numbers are off
 * here, but the ref still sets the property); that is allowed by
 * style-src 'self'. Nothing else inside a block may carry a style attribute. */
const inlineStyles = async (page: import('playwright').Page): Promise<string[]> =>
  page.locator('[data-slot="code-block"] [style]').evaluateAll((els) =>
    els.map((el) => el.getAttribute('style') ?? ''),
  );
const onlyCounterStyles = async (page: import('playwright').Page) => {
  const found = await inlineStyles(page);
  assert.ok(found.every((style) => /^counter-reset:\s*line\s*-?\d+;?$/.test(style)), JSON.stringify(found));
};

/* A `size="sm"` block uses 12px text. Its copy affordance must be one line
 * high, with the glyph smaller than the box, not a full-size 24px icon. */
async function smallCopyButton(button: Locator) {
  await button.waitFor();
  const seen = await button.evaluate((el) => {
    const svg = el.querySelector('svg');
    return {
      className: el.className,
      width: el.getBoundingClientRect().width,
      height: el.getBoundingClientRect().height,
      iconWidth: svg?.getBoundingClientRect().width ?? -1,
      iconHeight: svg?.getBoundingClientRect().height ?? -1,
    };
  });
  assert.match(seen.className, /(?:^|\s)size-5(?:\s|$)/, `copy button class: ${seen.className}`);
  assert.match(seen.className, /\[&_svg\]:size-3\.5/, `copy button class: ${seen.className}`);
  assert.ok(seen.width >= 18 && seen.width <= 21, `copy button box: ${JSON.stringify(seen)}`);
  assert.ok(seen.height >= 18 && seen.height <= 21, `copy button box: ${JSON.stringify(seen)}`);
  assert.ok(seen.iconWidth >= 12 && seen.iconWidth <= 15, `copy icon box: ${JSON.stringify(seen)}`);
  assert.ok(seen.iconHeight >= 12 && seen.iconHeight <= 15, `copy icon box: ${JSON.stringify(seen)}`);
}

/* The admin shell logs a refused third-party stylesheet on every load. The
 * checks compare against that, as the other browser tests do, rather than
 * claiming a clean console the app never has. */
async function baseline() {
  const { page } = await pageAt('/settings/security');
  await page.waitForTimeout(300);
  const seen = await violations(page);
  await page.close();
  return seen;
}
const BASELINE = await baseline();

async function openWizard() {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push((e as Error).stack ?? String(e)));
  await page.addInitScript(() => {
    window.localStorage.setItem('losos-tour', 'seen');
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) =>
      window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`),
    );
  });
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: false, ready: true, waitingFor: null }));
  await page.route('**/setup/state.json', (route) =>
    json(route, 200, {
      hostName: 'mattbox',
      fqdn: 'mattbox.local',
      address: BOX_ADDRESS,
      tls: true,
      certificate: {
        url: '/setup/losos-ca.crt',
        fingerprint: 'sha256:' + 'ab'.repeat(32),
        fingerprintDisplay: 'AB:'.repeat(31) + 'AB',
        expires: '2028-01-01T00:00:00Z',
        install: { node: '/setup/trust.ts', ps1: '/setup/trust.ps1' },
      },
    }),
  );
  await page.goto(origin, { waitUntil: 'networkidle' });
  return { page, errors };
}

console.log('admin-ui standalone code block checks');

await check('the wizard install line is a small, focusable CodeBlock', async () => {
  const { page, errors } = await openWizard();
  const line = page.getByTestId('trust-command-line');
  await line.waitFor();
  assert.equal((await line.innerText()).trim(), `curl -fsSL ${origin}/setup/trust.ts | node`);
  assert.equal(await line.getAttribute('data-slot'), 'code-block-content');
  assert.equal(await line.getAttribute('dir'), 'ltr');
  assert.equal(await line.getAttribute('tabindex'), '0');
  const block = page.locator('[data-slot="code-block"]').filter({ has: line });
  assert.equal(await block.getAttribute('data-size'), 'sm');
  await onlyCounterStyles(page);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('the Access token and its login command are CodeBlocks with their copy controls', async () => {
  const view = await Bun.file('tests/fixtures/access.json').json();
  const secret = 'losos_pat_0a1b2c3d_' + '5e'.repeat(20);
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push((e as Error).stack ?? String(e)));
  await page.addInitScript((t: string) => {
    window.sessionStorage.setItem('losos-token', t);
    window.localStorage.setItem('losos-tour', 'seen');
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) =>
      window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`),
    );
  }, TOKEN);
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) => json(route, 200, SETTINGS));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/access', (route) => json(route, 200, view));
  await page.route('**/api/access/tokens', (route) => {
    const body = JSON.parse(route.request().postData() ?? '{}') as { name: string; fingerprint: string; scope: string };
    return json(route, 200, {
      token: secret,
      record: {
        id: '0a1b2c3d',
        name: body.name,
        fingerprint: body.fingerprint,
        scope: body.scope,
        created: 1792000000,
        expires: null,
        lastUsed: null,
      },
    });
  });
  await page.goto(origin + '/settings/access', { waitUntil: 'networkidle' });
  const form = page.getByTestId('access-form');
  await form.getByLabel('Name').fill('desktop');
  await form.getByRole('button', { name: 'Create token' }).click();
  const created = page.getByTestId('access-created');
  await created.waitFor();
  const token = page.getByTestId('access-created-token');
  const command = page.getByTestId('access-created-command');
  assert.equal(await token.innerText(), secret);
  assert.equal((await command.innerText()).trim(), `losos login ${origin}`);
  for (const block of [token, command]) {
    assert.equal(await block.getAttribute('data-slot'), 'code-block-content');
    assert.equal(await block.evaluate((el) => el.closest('[data-slot="code-block"]')?.getAttribute('data-size')), 'sm');
  }
  assert.equal(await created.getByTestId('access-created-token-copy').count(), 1);
  const tokenBlock = page.locator('[data-slot="code-block"]').filter({ has: token });
  const commandBlock = page.locator('[data-slot="code-block"]').filter({ has: command });
  assert.equal(await tokenBlock.locator('[data-slot="code-block-copy-button"]').count(), 0);
  assert.equal(await commandBlock.locator('[data-slot="code-block-copy-button"]').count(), 1);
  await smallCopyButton(commandBlock.locator('[data-slot="code-block-copy-button"]'));
  assert.deepEqual(await violations(page), BASELINE);
  await onlyCounterStyles(page);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('the History clone address and Problems report body are wrapped CodeBlocks', async () => {
  const { page, errors } = await pageAt('/');
  await page.route('**/api/settings', (route) => json(route, 200, SETTINGS));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  const clone = `${origin}/git/notshared/losos-config.git`;
  await page.route('**/api/config', (route) =>
    json(route, 200, {
      enabled: true,
      repository: { owner: 'notshared', name: 'losos-config', url: '/repos/notshared/losos-config', clone, viaServer: true },
      head: { sha: 'b'.repeat(40), branch: 'main' },
      log: [],
      sync: { state: 'ok', detail: 'In step with LosOS Repos.', syncedAt: null, remoteHead: 'b'.repeat(40) },
    }),
  );
  await page.goto(origin + '/settings/history', { waitUntil: 'networkidle' });
  const address = page.locator('main').getByText(clone);
  await address.waitFor();
  assert.equal(await address.evaluate((el) => el.closest('[data-slot="code-block"]')?.getAttribute('data-size')), 'sm');
  assert.equal(await address.evaluate((el) => el.closest('[data-slot="code-block-content"]')?.getAttribute('data-wrap')), 'true');
  await smallCopyButton(page.locator('[data-slot="code-block-copy-button"]'));

  await page.route('**/api/problems', (route) =>
    json(route, 200, {
      reporting: { repository: 'dasmatus/losos' },
      problems: [{
        id: '0badc0de', kind: 'crashed', unit: 'eva-sync.service', process: 'eva-sync', signal: 'SEGV',
        result: null, title: 'eva-sync.service crashed (SIGSEGV)', first: 1793246400, last: 1793250000,
        count: 3, dismissed: false, documented: null, sent: null,
      }],
    }),
  );
  const crash = {
    id: '0badc0de', kind: 'crashed', unit: 'eva-sync.service', process: 'eva-sync', signal: 'SEGV',
    result: null, title: 'eva-sync.service crashed (SIGSEGV)', first: 1793246400, last: 1793250000,
    count: 3, dismissed: false, documented: null, sent: null,
  };
  await page.route('**/api/problems/*', (route) =>
    json(route, 200, {
      title: crash.title,
      body: 'eva-sync.service crashed\n\n### Journal\n\neva-sync: a bad answer\n',
      problem: crash,
    }),
  );
  await page.route('**/api/problems/*/*', (route) => json(route, 200, { state: 'idle' }));
  await page.goto(origin + '/settings/problems', { waitUntil: 'networkidle' });
  await page.getByRole('button', { name: /Read (and send|the report)/ }).click();
  const body = page.getByTestId('problem-report-body');
  await body.waitFor();
  assert.match(await body.innerText(), /### Journal/);
  assert.equal(await body.getAttribute('data-slot'), 'code-block-content');
  assert.equal(await body.getAttribute('data-wrap'), 'true');
  assert.equal(await body.evaluate((el) => el.closest('[data-slot="code-block"]')?.getAttribute('data-size')), 'sm');
  await smallCopyButton(page.locator('[data-slot="code-block-copy-button"]'));
  assert.deepEqual(await violations(page), BASELINE);
  await onlyCounterStyles(page);
  assert.deepEqual(errors, []);
  await page.close();
});

await browser.close();
await closeServer();
finish();
