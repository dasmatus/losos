/* The Advanced pane (every losos.* option, typed editors) and the History
 * pane (the configuration repository on LosOS Repos).
 *
 * The option document under test is the real one: LOSOS_OPTIONS_JSON points
 * at the file nix/options-doc.nix generated from the install configuration
 * (nix/tests/admin-ui.nix passes the `losos-options-doc` check), and the fixture
 * at tests/fixtures/options.json is a copy of it for a run outside nix.
 * Rendering the real document is the CI gate the pane exists for: an option
 * whose editor kind the pane cannot draw fails here, and one whose Nix type
 * nix/options-doc.nix cannot classify failed earlier, in the eval job.
 *
 * Same arrangement as app.browser.ts: the dist/ bundle, the API stubbed with
 * page.route(), under the admin CSP so a control that styles itself with an
 * injected element fails here before it fails on the box.
 */

import { type Locator, type Page, type Route } from 'playwright';

declare global {
  interface Window {
    __violations: string[];
  }
}

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const TOKEN = 'a'.repeat(64);
const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const DOC: {
  version: number;
  options: { name: string; default?: unknown; hidden?: boolean; readOnly?: boolean; editor: { kind: string } }[];
  excluded: Record<string, unknown>;
} = await Bun.file(Bun.env.LOSOS_OPTIONS_JSON ?? 'tests/fixtures/options.json').json();

assert.equal(DOC.version, 1, 'the option document is version 1');
assert.ok(DOC.options.length > 40, `the document carries ${DOC.options.length} options; expected the whole losos.* tree`);

/* The twelve names lib/api.ts's buildOverridesNix always writes, and the
 * pane links to another pane for. Kept as a list here so the test does not
 * import the bundle it is testing. */
const OWNED: Record<string, string> = {
  sharingMyStorage: 'market',
  sharingLocally: 'mesh',
  hostName: 'network',
  'gpu.enable': 'hardware',
  'edgeGateway.tunnel.enable': 'network',
  'cluster.enable': 'mesh',
  'cluster.shareCompute': 'mesh',
  'cluster.computeWindow.start': 'mesh',
  'cluster.computeWindow.end': 'mesh',
  'hardening.malloc': 'security',
  'hardening.nosmt': 'security',
  'hardening.usbguard': 'security',
};
/* Lines of overrides.nix another pane draws its own editor for: each app's
 * box-wide settings on the Apps pane, the memory this box lends to AI
 * models on the Market pane, the Windows share and the Tor and I2P
 * addresses on the Network pane and the release channel on the History
 * pane (lib/on-pane.ts). The Advanced row shows the value and
 * links there, to the app's fold on the Apps pane. */
const ON_PANE_OTHER: Record<string, string> = Object.fromEntries(
  DOC.options.flatMap((option) =>
    option.name === 'cloud.trashDays' || /^repos\.site\./.test(option.name)
      ? [[option.name, 'apps']]
      : /^inference\.lend\.(enable|memoryMiB)$/.test(option.name)
        ? [[option.name, 'market']]
        : option.name === 'cloud.windows.enable' || /^hidden\.(tor|i2p)\.enable$/.test(option.name)
          ? [[option.name, 'network']]
          : option.name === 'updates.channel'
            ? [[option.name, 'history']]
            : option.name === 'ai.disable' ||
                /^ai\.(office\.enable|thinking)$/.test(option.name) ||
                option.name === 'ai.review.enable' ||
                option.name === 'ai.issues.enable' ||
                option.name === 'assistant.enable' ||
                option.name === 'builder.enable' ||
                option.name === 'tag.enable' ||
                option.name === 'calls.agent.enable' ||
                /^(cloud\.photos\.faces|repair\.(enable|automatic))$/.test(option.name)
              ? [[option.name, 'ai']]
              : [],
  ),
);
/* The Features pane's rows, by the rule lib/option-value.ts's
 * featurePaneOwns applies: every bool *.enable the document declares that
 * no other pane owns, less the read-only, dangerous and hidden ones. Kept
 * as the same rule here rather than a copied list, so an option the rule
 * admits but the pane misses fails here. */
const FEATURE_OPTIONS = DOC.options.filter(
  (option) =>
    option.name.endsWith('.enable') &&
    option.editor.kind === 'bool' &&
    !option.readOnly &&
    !option.danger &&
    option.hidden !== true &&
    !(option.name in OWNED) &&
    !(option.name in ON_PANE_OTHER),
);
const ON_PANE: Record<string, string> = {
  ...ON_PANE_OTHER,
  ...Object.fromEntries(FEATURE_OPTIONS.map((option) => [option.name, 'features'])),
};
const fold = (name: string): string | null => (name.startsWith('cloud.') ? 'cloud' : name.startsWith('repos.') ? 'repos' : null);
const ON_APPS = Object.keys(ON_PANE).filter((name) => ON_PANE[name] === 'apps');
const KINDS = new Set(['bool', 'str', 'int', 'float', 'enum', 'list', 'nullable', 'opaque']);

const SETTINGS = {
  sharingMyStorage: false,
  hostName: 'mattbox',
  gpuEnable: false,
  proxyEnable: false,
  clusterEnable: false,
  shareCompute: false,
  computeWindowStart: '23:00',
  computeWindowEnd: '07:00',
  hardeningMalloc: false,
  hardeningNosmt: false,
  hardeningUsbguard: false,
};

interface Config {
  enabled: boolean;
  repository: { owner: string; name: string; url: string; clone: string; viaServer: boolean } | null;
  head: { sha: string; branch: string };
  log: { sha: string; when: string; subject: string }[];
  sync: { state: string; detail: string; syncedAt: string | null; remoteHead: string | null };
  upstream?: { url: string; branch: string; report: { state: string; detail: string; syncedAt: string; remoteHead: string } };
}

const CONFIG: Config = {
  enabled: true,
  repository: {
    owner: 'notshared',
    name: 'losos-config',
    url: '/repos/notshared/losos-config',
    clone: 'http://127.0.0.1:3000/notshared/losos-config.git',
    viaServer: true,
  },
  head: { sha: 'b'.repeat(40), branch: 'main' },
  log: [
    { sha: 'b'.repeat(40), when: '2026-10-07T10:12:00+02:00', subject: 'Change hostName, cluster.enable' },
    { sha: 'a'.repeat(40), when: '2026-10-06T03:00:00+02:00', subject: 'losos install' },
  ],
  sync: { state: 'ok', detail: 'In step with LosOS Repos.', syncedAt: '2026-10-07T10:12:30+02:00', remoteHead: 'b'.repeat(40) },
  upstream: {
    url: 'https://github.com/dasmatus/losos.git',
    branch: 'main',
    report: { state: 'ok', detail: 'Took dasmatus/losos main at a088a5cb03; the box builds it at the next update.', syncedAt: '2026-10-07T03:12:00+02:00', remoteHead: 'a088a5cb03e9d1d0d770e6e1fd4bbfe17d5d5143' },
  },
};

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/** The document as lososd joins it: `set` per option from `overrides`, plus the strays. */
function joined(overrides: Record<string, unknown> = {}, stray: unknown[] = []) {
  return {
    available: true,
    version: DOC.version,
    options: DOC.options.map((option) => ({ ...option, set: overrides[option.name] ?? null })),
    stray,
    excluded: DOC.excluded,
  };
}

async function open({
  path = '/settings/advanced',
  overrides = {},
  stray = [],
  optionsStatus = 200,
  config = CONFIG,
  locale = 'en-US',
  settings = SETTINGS,
}: {
  path?: string;
  overrides?: Record<string, unknown>;
  stray?: unknown[];
  optionsStatus?: number;
  config?: Config;
  locale?: string;
  settings?: typeof SETTINGS;
} = {}): Promise<{ page: Page; errors: string[]; applies: (string | null)[]; syncs: string[]; atLoad: number }> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(e.violatedDirective));
  });
  const applies: (string | null)[] = [];
  const syncs: string[] = [];
  const authed = (route: Route) => route.request().headers()['authorization'] === `Bearer ${TOKEN}`;
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/settings', (route) =>
    authed(route) ? json(route, 200, settings) : json(route, 401, { error: 'unauthorized' }),
  );
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/options', (route) =>
    optionsStatus === 200 ? json(route, 200, joined(overrides, stray)) : json(route, optionsStatus, { error: 'no such route' }),
  );
  await page.route('**/api/apply', (route) => {
    applies.push(route.request().postData());
    return json(route, 202, { job: 'job-1', state: 'building' });
  });
  await page.route('**/api/config', (route) => json(route, 200, config));
  await page.route('**/api/config/sync', (route) => {
    syncs.push(route.request().method());
    return json(route, 200, { ...config, sync: { ...config.sync, state: 'waiting', detail: 'A rebuild is running; the push waits.' } });
  });
  await page.addInitScript((t: string) => window.sessionStorage.setItem('losos-token', t), TOKEN);
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  /* The page loads with no violation (app.browser.ts checks the same at
   * the Overview), and the two panes must add none. */
  const atLoad = await page.evaluate(() => window.__violations.length);
  assert.equal(atLoad, 0, 'CSP violations at load');
  return { page, errors, applies, syncs, atLoad };
}

const main = (page: Page) => page.locator('main');
const row = (page: Page, name: string) => page.locator(`[data-option="${name}"]`);
/* React Aria's switch is an <input> under a <label> track; the track takes the click. */
const flip = (scope: Locator) => scope.locator('[data-slot="switch"]').click();
const applyButton = (page: Page) => page.getByRole('button', { name: 'Apply', exact: true });
const nixLines = (body: string) => body.split('\n').filter((line) => /^\s*losos\./.test(line));
const noViolations = async (page: Page, atLoad: number) => {
  const violations = await page.evaluate(() => window.__violations);
  assert.equal(violations.length, atLoad, `the pane added CSP violations: ${violations.slice(atLoad).join(', ')}`);
};

console.log('admin-ui advanced + history browser checks');

await check('every option in the document is drawn, with an editor kind the pane knows', async () => {
  const { page, errors, atLoad } = await open();
  // visible = false options stay off the pane;
  // /api/apply and LosOS Repos still take them.
  const SHOWN = DOC.options.filter((option) => !option.hidden);
  await main(page).getByTestId('advanced-count').waitFor();
  assert.equal(await main(page).getByTestId('advanced-count').innerText(), `${SHOWN.length} options`);
  const rows = await page
    .locator('[data-option][data-kind]')
    .evaluateAll((nodes): [string, string][] =>
      nodes.map((n) => [(n as HTMLElement).dataset.option ?? '', (n as HTMLElement).dataset.kind ?? '']),
    );
  assert.equal(rows.length, SHOWN.length, 'one row per shown option');
  for (const [name, kind] of rows) {
    assert.ok(KINDS.has(kind), `losos.${name} has editor kind ${kind}, which the pane cannot draw`);
  }
  const drawn = new Set(rows.map(([name]) => name));
  for (const option of DOC.options) {
    assert.equal(drawn.has(option.name), !option.hidden, `losos.${option.name} ${option.hidden ? 'is hidden but drawn' : 'is not on the pane'}`);
  }
  for (const option of SHOWN) {
    const r = row(page, option.name);
    const controls = await r.locator('input, select, textarea').count();
    if (option.readOnly) {
      assert.equal(controls, 0, `read-only losos.${option.name} has an editor`);
    } else if (option.name in OWNED) {
      assert.equal(controls, 0, `owned losos.${option.name} has a second editor`);
      const href = await r.getByRole('link').getAttribute('href');
      assert.ok(href!.endsWith(`/${OWNED[option.name]}`), `losos.${option.name} links to ${href}`);
    } else if (option.name in ON_PANE) {
      assert.equal(controls, 0, `losos.${option.name} has a second editor beside the ${ON_PANE[option.name]} pane's`);
      const href = await r.getByRole('link').getAttribute('href');
      const hash = ON_PANE[option.name] === 'features' ? `#feature-${option.name.replace(/\.enable$/, '').replaceAll('.', '-')}` : ON_PANE[option.name] === 'apps' && fold(option.name) !== null ? `#${fold(option.name)}` : '';
      assert.ok(href!.endsWith(`/${ON_PANE[option.name]}${hash}`), `losos.${option.name} links to ${href}`);
    } else {
      assert.ok(controls >= 1, `losos.${option.name} (${option.editor.kind}) has no editor`);
    }
  }
  // The excluded prefixes are named, so a reader knows what is not here.
  for (const prefix of Object.keys(DOC.excluded)) {
    await main(page).getByText(`losos.${prefix}.*`, { exact: false }).first().waitFor();
  }
  await noViolations(page, atLoad);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('a plain switch writes one more line after the twelve, and Apply sends it', async () => {
  // vms.host is the plain switch: it needs the box to share, which the
  // stub says it does.
  const { page, applies } = await open({ settings: { ...SETTINGS, sharingMyStorage: true } });
  const r = row(page, 'vms.host');
  await flip(r);
  await applyButton(page).waitFor();
  await main(page).getByText('1 change not applied yet').waitFor();
  await applyButton(page).click();
  await page.waitForTimeout(200);
  assert.equal(applies.length, 1);
  const lines = nixLines(applies[0]!);
  assert.equal(lines.length, 13, `expected the twelve lines plus one, got:\n${lines.join('\n')}`);
  assert.ok(lines.includes('  losos.vms.host = false;'), lines.join('\n'));
  assert.ok(lines[0]!.startsWith('  losos.sharingMyStorage'), 'the twelve come first');
  await page.close();
});

await check('a careful option asks first, and Keep as is changes nothing', async () => {
  const { page } = await open();
  await flip(row(page, 'hardening.enable'));
  const dialog = page.getByRole('dialog');
  await dialog.getByText('Change losos.hardening.enable?').waitFor();
  await dialog.getByRole('button', { name: 'Keep as is' }).click();
  await page.waitForTimeout(200);
  assert.equal(await applyButton(page).count(), 0, 'declining the change raised the apply bar');
  await flip(row(page, 'hardening.enable'));
  await page.getByRole('dialog').getByRole('button', { name: 'Change it' }).click();
  await applyButton(page).waitFor();
  // Once said yes to, the option does not ask again this visit.
  await flip(row(page, 'hardening.enable'));
  await page.waitForTimeout(200);
  assert.equal(await page.getByRole('dialog').count(), 0, 'asked a second time');
  assert.equal(await applyButton(page).count(), 0, 'toggling back left a change');
  await page.close();
});

await check('a number outside its bounds is refused by the field and keeps Apply off', async () => {
  const { page } = await open();
  const field = row(page, 'storage.fillPercent').getByRole('textbox');
  await field.fill('10');
  await field.press('Enter');
  await page.getByRole('dialog').getByRole('button', { name: 'Change it' }).click();
  await row(page, 'storage.fillPercent').getByText('Must be between 50 and 100.').waitFor();
  await applyButton(page).waitFor();
  assert.ok(await applyButton(page).isDisabled(), 'Apply is live with an invalid value');
  await field.fill('80');
  await field.press('Enter');
  await row(page, 'storage.fillPercent').getByText('Must be between').waitFor({ state: 'hidden' });
  await applyButton(page).and(page.locator(':enabled')).waitFor();
  await page.close();
});

await check('a text option set on the box shows Set here, and Use default drops its line', async () => {
  const { page, applies } = await open({ overrides: { 'edgeGateway.hostname': '"box.example"', 'tls.validityDays': '30' } });
  const r = row(page, 'edgeGateway.hostname');
  await r.getByText('Set here').waitFor();
  assert.equal(await r.getByRole('textbox').inputValue(), 'box.example');
  await r.getByRole('button', { name: 'Use default' }).click();
  await main(page).getByText('1 change not applied yet').waitFor();
  await applyButton(page).click();
  await page.waitForTimeout(200);
  const lines = nixLines(applies[0]!);
  assert.ok(!lines.some((line) => line.includes('edgeGateway.hostname')), 'the dropped line was still written');
  assert.ok(lines.includes('  losos.tls.validityDays = 30;'), 'the other set line was lost');
  await page.close();
});

await check('a list is one item per line and a nullable string is written quoted', async () => {
  const { page, applies } = await open();
  const list = row(page, 'setup.finderOrigins').getByRole('textbox');
  await list.fill('https://a.example\nhttps://b.example');
  await list.blur();
  const domain = row(page, 'mail.domain').getByRole('textbox');
  await domain.fill('box.example.org');
  await domain.press('Enter');
  await main(page).getByText('2 changes not applied yet').waitFor();
  await applyButton(page).click();
  await page.waitForTimeout(200);
  const lines = nixLines(applies[0]!);
  assert.ok(lines.includes('  losos.setup.finderOrigins = [ "https://a.example" "https://b.example" ];'), lines.join('\n'));
  assert.ok(lines.includes('  losos.mail.domain = "box.example.org";'), lines.join('\n'));
  await page.close();
});

await check('${ in a value is refused by the field', async () => {
  const { page } = await open();
  const field = row(page, 'edgeGateway.hostname').getByRole('textbox');
  await field.fill('${builtins.readFile "/etc/shadow"}');
  await field.press('Enter');
  await row(page, 'edgeGateway.hostname').getByText('Must not contain ${.').waitFor();
  assert.ok(await applyButton(page).isDisabled());
  await page.close();
});

await check('a stray line is shown, blocks Apply, and Remove clears it', async () => {
  const { page, applies } = await open({
    stray: [{ key: 'oldApp.knob', value: '1' }],
    // The toggle needs a switch that is not gated; vms.host needs sharing on.
    settings: { ...SETTINGS, sharingMyStorage: true },
  });
  await main(page).getByText('Lines this box has no option for').waitFor();
  const stray = page.locator('[data-option="oldApp.knob"]');
  await stray.getByText('Not an option here').waitFor();
  // Toggle something so the bar is up, then see it refuse while the stray stays.
  await flip(row(page, 'vms.host'));
  await applyButton(page).waitFor();
  assert.ok(await applyButton(page).isDisabled(), 'Apply is live with a stray line');
  await stray.getByRole('button', { name: 'Remove' }).click();
  await main(page).getByText('2 changes not applied yet').waitFor();
  assert.ok(!(await applyButton(page).isDisabled()));
  await applyButton(page).click();
  await page.waitForTimeout(200);
  assert.ok(!applies[0]!.includes('oldKnob'));
  await page.close();
});

await check('an owned option shows the form\'s value and links to its pane', async () => {
  const { page } = await open();
  const host = row(page, 'hostName');
  await host.getByText('mattbox', { exact: true }).waitFor();
  const link = host.getByRole('link', { name: 'Change under Network' });
  assert.equal(await link.getAttribute('href'), '/settings/network');
  await link.click();
  await page.waitForURL(origin + '/settings/network');
  await page.goBack({ waitUntil: 'networkidle' });
  // Disk sharing belongs to the Market pane.
  const sharing = row(page, 'sharingMyStorage').getByRole('link', { name: 'Change under Market' });
  assert.equal(await sharing.getAttribute('href'), '/settings/market');
  await page.close();
});

await check('search narrows the rows and says when nothing matches', async () => {
  const { page } = await open();
  const search = main(page).getByRole('searchbox');
  await search.fill('fillPercent');
  await main(page).getByText('1 option', { exact: true }).waitFor();
  assert.equal(await page.locator('[data-option]').count(), 1);
  await search.fill('zzz-nothing');
  await main(page).getByText('No option matches "zzz-nothing".').waitFor();
  await page.close();
});

await check('a box without the options route still applies its twelve lines', async () => {
  const { page, applies, errors } = await open({ path: '/settings/network', optionsStatus: 404 });
  await main(page).getByText('Reachable from outside your home', { exact: true }).click();
  await applyButton(page).click();
  await page.waitForTimeout(200);
  assert.equal(nixLines(applies[0]!).length, 12);
  await page.goto(origin + '/settings/advanced', { waitUntil: 'networkidle' });
  await main(page).getByText('does not serve its option document yet').waitFor();
  assert.deepEqual(errors, []);
  await page.close();
});

await check('History shows the repository, the sync state and the commits, and Sync now posts', async () => {
  const { page, syncs, errors, atLoad } = await open({ path: '/settings/history' });
  const link = main(page).getByTestId('history-repo-link');
  assert.equal(await link.getAttribute('href'), '/repos/notshared/losos-config');
  await main(page).getByText(`${origin}/repos/notshared/losos-config.git`).waitFor();
  assert.equal(await main(page).getByTestId('history-sync-state').innerText(), 'In sync');
  await main(page).getByText('Change hostName, cluster.enable').waitFor();
  assert.equal(await page.locator('[data-commit]').count(), 2);
  await main(page).getByRole('button', { name: 'Sync now' }).click();
  await main(page).getByText('A rebuild is running; the push waits.').waitFor();
  assert.deepEqual(syncs, ['POST']);
  assert.equal(await main(page).getByTestId('history-sync-state').innerText(), 'Waiting');
  assert.equal(await main(page).getByTestId('history-update-state').innerText(), 'Up to date');
  await main(page).getByText('https://github.com/dasmatus/losos.git').waitFor();
  await main(page).getByText('Newest published version a088a5cb03').waitFor();
  await noViolations(page, atLoad);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('History: Update now builds a newer version, and says so when there is nothing to install', async () => {
  for (const took of [true, false]) {
    const { page, errors, atLoad } = await open({ path: '/settings/history' });
    const updates: string[] = [];
    const statuses: string[] = [];
    await page.route('**/api/status', (route) => {
      statuses.push(route.request().method());
      return json(route, 200, took && updates.length > 0 ? { state: 'building', progress: 10, message: 'rebuild started', job: 'job-7' } : { state: 'idle', progress: 0, message: '' });
    });
    await page.route('**/api/config/update', (route) => {
      updates.push(route.request().method());
      const detail = took
        ? 'Took dasmatus/losos main bbbbbbbbbb; the box is building it now.'
        : 'This box has dasmatus/losos main a088a5cb03.';
      return json(route, 200, {
        ...CONFIG,
        upstream: { ...CONFIG.upstream!, report: { state: 'ok', detail, syncedAt: '2026-10-08T10:00:00+02:00', remoteHead: (took ? 'b' : 'a').repeat(40) } },
        job: took ? 'job-7' : null,
      });
    });
    const button = main(page).getByTestId('history-update-now');
    assert.equal(await button.innerText(), 'Update now');
    await button.click();
    if (took) {
      await main(page).getByText('the box is building it now.', { exact: false }).waitFor();
      await page.getByText('Installing the update').first().waitFor();
      assert.ok(statuses.length > 0, 'the rebuild is followed');
    } else {
      await page.getByText('Nothing to install now. The line above says why.', { exact: true }).waitFor();
    }
    assert.deepEqual(updates, ['POST']);
    await noViolations(page, atLoad);
    assert.deepEqual(errors, []);
    await page.close();
  }
});

await check('History: no Update now button on a box that does not follow a channel', async () => {
  const off = { ...CONFIG, upstream: { ...CONFIG.upstream!, url: null, branch: null, report: { state: 'off', detail: 'This box does not follow a published branch.', syncedAt: null, remoteHead: null } } };
  const { page, errors } = await open({ path: '/settings/history', config: off });
  assert.equal(await main(page).getByTestId('history-update-now').count(), 0);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('History says when the box kept an edit instead of updating, and when an older daemon sends no upstream', async () => {
  const kept = { ...CONFIG, upstream: { ...CONFIG.upstream!, report: { state: 'kept', detail: 'Files other than overrides.nix and install-target.nix were changed.', syncedAt: '2026-10-08T03:05:00+02:00', remoteHead: 'd'.repeat(40) } } };
  let { page, errors } = await open({ path: '/settings/history', config: kept });
  assert.equal(await main(page).getByTestId('history-update-state').innerText(), 'Kept your edits');
  await main(page).getByText('Files other than overrides.nix and install-target.nix were changed.').waitFor();
  assert.deepEqual(errors, []);
  await page.close();
  const { upstream: _, ...older } = CONFIG;
  ({ page, errors } = await open({ path: '/settings/history', config: older }));
  assert.equal(await main(page).getByTestId('history-update-state').innerText(), 'Off');
  await main(page).getByText('This box does not take new versions.', { exact: false }).waitFor();
  assert.deepEqual(errors, []);
  await page.close();
});

await check('History picks the release channel, Apply writes its line, and a slower channel says it waits', async () => {
  const { page, applies, errors } = await open({ path: '/settings/history' });
  const picker = main(page).getByLabel('Release channel', { exact: true });
  const usual = String(DOC.options.find((option) => option.name === 'updates.channel')!.default);
  assert.equal(await picker.inputValue(), usual);
  await picker.selectOption('monthly');
  await applyButton(page).waitFor();
  await picker.selectOption(usual);
  assert.equal(await applyButton(page).count(), 0, 'the default left a change');
  await picker.selectOption('monthly');
  await main(page).getByText('A new version on the 1st of each month. Hotfixes still arrive the same day.').waitFor();
  await applyButton(page).click();
  await page.waitForTimeout(200);
  assert.equal(applies.length, 1);
  const lines = nixLines(applies[0]!);
  assert.ok(lines.includes('  losos.updates.channel = "monthly";'), lines.join('\n'));
  assert.deepEqual(errors, []);
  await page.close();

  const holding = { ...CONFIG, upstream: { ...CONFIG.upstream!, branch: 'channel/weekly', report: { state: 'holding', detail: 'channel/weekly is at a version from 2026-10-24, older than the one from 2026-10-28 this box runs, so the box keeps its version until the channel passes it.', syncedAt: '2026-10-28T03:05:00+02:00', remoteHead: 'e'.repeat(40) } } };
  const held = await open({ path: '/settings/history', config: holding });
  assert.equal(await main(held.page).getByTestId('history-update-state').innerText(), 'Waiting for the channel');
  await main(held.page).getByText('older than the one from 2026-10-28 this box runs', { exact: false }).waitFor();
  await noViolations(held.page, held.atLoad);
  assert.deepEqual(held.errors, []);
  await held.page.close();
});

await check('History on a box with LosOS Repos off says so and still lists the commits', async () => {
  const off: Config = {
    enabled: false,
    repository: null,
    head: { sha: 'a'.repeat(40), branch: 'main' },
    log: CONFIG.log,
    sync: { state: 'off', detail: 'LosOS Repos is off on this box; changes are still committed here.', syncedAt: null, remoteHead: null },
  };
  const { page, errors } = await open({ path: '/settings/history', config: off });
  await main(page).getByText('LosOS Repos is off on this box, so the configuration stays', { exact: false }).waitFor();
  assert.equal(await main(page).getByTestId('history-repo-link').count(), 0);
  assert.equal(await main(page).getByRole('button', { name: 'Sync now' }).count(), 0);
  assert.equal(await page.locator('[data-commit]').count(), 2);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('the Apps pane draws every box-wide setting of both apps, and Apply writes their lines', async () => {
  assert.equal(ON_APPS.length, 4, `expected 1 LosOS Cloud and 3 LosOS Repos settings, the document has ${ON_APPS.length}`);
  const { page, applies, errors, atLoad } = await open({ path: '/apps', overrides: { 'cloud.trashDays': '14' } });
  await main(page).getByTestId('accordion-cloud').waitFor();
  assert.equal(await main(page).getByTestId('site-cloud').isVisible(), false, 'the LosOS Cloud fold starts open');
  await main(page).getByTestId('accordion-cloud').getByRole('button').first().click();
  // The LosOS Cloud fold grows for 200 ms; a press on LosOS Repos while it moves can land on the growing panel.
  await main(page).getByTestId('site-cloud').waitFor().then(() => main(page).getByTestId('accordion-cloud').evaluate((el) => Promise.all(el.getAnimations({ subtree: true }).map((a) => a.finished.catch(() => a)))));
  await main(page).getByTestId('accordion-repos').getByRole('button').first().click();
  await main(page).getByTestId('site-repos').waitFor();
  for (const name of ON_APPS) {
    assert.equal(await row(page, name).count(), 1, `losos.${name} has no row on the Apps pane`);
    assert.ok((await row(page, name).locator('input, select').count()) >= 1, `losos.${name} has no control on the Apps pane`);
  }
  // A value the box already carries is shown, not the default.
  const trash = row(page, 'cloud.trashDays').getByRole('textbox');
  assert.equal(await trash.inputValue(), '14');
  await trash.fill('0');
  await trash.press('Enter');
  await row(page, 'cloud.trashDays').getByText('Must be between 1 and 365.', { exact: false }).waitFor();
  // Cleared, the field goes back to the default and the line goes.
  await trash.fill('');
  await trash.press('Enter');
  // The field takes the default from the draft one render later, so wait for it.
  await trash.evaluate((input: HTMLInputElement) => new Promise<void>((done) => {
    const settled = () => (input.value === '30' ? done() : requestAnimationFrame(settled));
    setTimeout(done, 2000);
    settled();
  }));
  assert.equal(await trash.inputValue(), '30');
  await flip(row(page, 'repos.site.requireSignIn'));
  await flip(row(page, 'repos.site.pushCreate'));
  // Picking the default adds no line; clearing a field above dropped one.
  await row(page, 'repos.site.defaultPrivate').locator('select').selectOption('private');
  await row(page, 'repos.site.defaultPrivate').locator('select').selectOption('last');

  await main(page).getByText('3 changes not applied yet').waitFor();
  await applyButton(page).click();
  await page.waitForTimeout(200);
  assert.equal(applies.length, 1);
  const lines = nixLines(applies[0]!);
  for (const line of ['  losos.repos.site.requireSignIn = true;', '  losos.repos.site.pushCreate = true;']) {
    assert.ok(lines.includes(line), `missing ${line.trim()} in:\n${lines.join('\n')}`);
  }
  assert.ok(!lines.some((line) => line.includes('trashDays')), 'clearing a field back to the default kept its line');
  assert.ok(!lines.some((line) => line.includes('defaultPrivate')), 'a default the box had unset was written');
  assert.equal(lines.length, 12 + 2);
  await noViolations(page, atLoad);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('the Market pane lends memory to AI models with two lines of overrides.nix, and only with the edge gateway on', async () => {
  let { page, applies, errors, atLoad } = await open({ path: '/settings/market' });
  const lend = main(page).getByTestId('lend-memory');
  await lend.waitFor();
  // Lending reaches the box only through the edge's tunnel.
  assert.equal(await row(page, 'inference.lend.enable').locator('input').isDisabled(), true, 'lending can be turned on with the proxy off');
  await lend.getByText('Turn on "Reachable from outside your home" in Network first.', { exact: false }).waitFor();
  assert.deepEqual(errors, []);
  await page.close();

  ({ page, applies, errors, atLoad } = await open({
    path: '/settings/market',
    settings: { ...SETTINGS, proxyEnable: true },
  }));
  await main(page).getByTestId('lend-memory').waitFor();
  await flip(row(page, 'inference.lend.enable'));
  const amount = page.locator('[data-option="inference.lend.memoryMiB"]');
  assert.equal(await amount.inputValue(), '1', 'the default 1024 MiB is not shown as 1 GiB');
  await amount.fill('300');
  await main(page).getByText('Lend a whole number of GiB, from 1 to 256.').waitFor();
  await amount.fill('24');
  await main(page).getByText('2 changes not applied yet').waitFor();
  await applyButton(page).click();
  await page.waitForTimeout(200);
  assert.equal(applies.length, 1);
  const lines = nixLines(applies[0]!);
  assert.ok(lines.includes('  losos.inference.lend.enable = true;'), lines.join('\n'));
  assert.ok(lines.includes('  losos.inference.lend.memoryMiB = 24576;'), lines.join('\n'));
  await noViolations(page, atLoad);
  assert.deepEqual(errors, []);
  await page.close();

  // A box that already lends shows its amount, and turning it off drops
  // both lines back to the defaults.
  ({ page, applies, errors } = await open({
    path: '/settings/market',
    overrides: { 'inference.lend.enable': 'true', 'inference.lend.memoryMiB': '8192' },
  }));
  await main(page).getByTestId('lend-memory').waitFor();
  assert.equal(await page.locator('[data-option="inference.lend.memoryMiB"]').inputValue(), '8');
  assert.equal(await row(page, 'inference.lend.enable').locator('input').isDisabled(), false, 'lending cannot be turned off with the proxy off');
  await flip(row(page, 'inference.lend.enable'));
  await applyButton(page).click();
  await page.waitForTimeout(200);
  assert.equal(applies.length, 1);
  assert.ok(!nixLines(applies[0]!).some((line) => line.includes('inference.lend.enable')), 'turning lending off kept its line');
  assert.ok(nixLines(applies[0]!).includes('  losos.inference.lend.memoryMiB = 8192;'), 'the amount was dropped');
  assert.deepEqual(errors, []);
  await page.close();
});

await check('the Advanced pane links each box-wide setting to the Apps pane', async () => {
  const { page } = await open({ overrides: { 'repos.site.defaultPrivate': '"public"' } });
  const r = row(page, 'repos.site.defaultPrivate');
  await r.getByText('public', { exact: true }).waitFor();
  await r.getByText('Set here').waitFor();
  const link = r.getByRole('link', { name: 'Change under Store' });
  assert.equal(await link.getAttribute('href'), '/apps#repos');
  await link.click();
  await page.waitForURL(origin + '/apps#repos');
  // The link opens the LosOS Repos fold and leaves LosOS Cloud's shut.
  await main(page).getByTestId('site-repos').waitFor();
  assert.equal(await main(page).getByTestId('site-cloud').isVisible(), false);
  await page.close();
});

for (const locale of ['sk-SK', 'de-DE']) {
  await check(`both panes render in ${locale} without errors`, async () => {
    for (const path of ['/settings/advanced', '/settings/history', '/apps']) {
      const { page, errors } = await open({ path, locale });
      await main(page).waitFor();
      await page.waitForTimeout(200);
      assert.deepEqual(errors, [], `${path} threw in ${locale}`);
      await page.close();
    }
  });
}

await browser.close();
await closeServer();
finish();
