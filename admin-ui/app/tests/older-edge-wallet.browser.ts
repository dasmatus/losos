/* The Network pane with an edge that binds a wallet but does not yet look
 * for its record in public DNS: the answer has no `published`, which
 * GraphQL gives as null. The bundle under the admin page's CSP. */

import assert from './assert.ts';
import { launch, runner, serve, shellRoutes } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const name = 'mattbox.boxes.example.org';
const wallet = { address: '0x4a62000000000000000000000000000000000001', bound_at: 1791460000, record: 'ENS1 example' };
const answers = {
  '/api/settings': { sharingMyStorage: false, hostName: 'mattbox', gpuEnable: false, proxyEnable: false, clusterEnable: false, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00' },
  '/api/state': { mode: 'local', sharing: false },
  '/api/status': { state: 'idle', progress: 0, message: '' },
  '/api/apps': { available: true, apps: [] },
  '/api/domains': { available: true, eligible: true, reason: null, target: name, addresses: [], max_domains: 5, domains: [], box: 'mattbox', zone: 'boxes.example.org', names: [name], wallet },
};

console.log('admin-ui older edge checks');

await check('a bound wallet is drawn for an edge that says nothing of public DNS', async () => {
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await shellRoutes(page);
  for (const [path, body] of Object.entries(answers)) {
    await page.route(`**${path}`, (route) => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) }));
  }
  await page.goto(`${origin}/settings/network`);
  const row = page.getByTestId('domain-wallet').getByTestId('wallet-name');
  await row.getByText(name).waitFor();
  assert.deepEqual(errors, []);
  await page.close();
});

await browser.close();
await closeServer();
finish();
