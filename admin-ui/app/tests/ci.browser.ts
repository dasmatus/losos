/* Mesh CI (src/ci/): the list of runs, one run with its log, and what a
 * person can do there. The routes are stubs of losos-ci's, reached through
 * the schema (graph-bridge.ts), so a field the page asks for and the schema
 * does not have fails here. */

import type { Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const token = 'a'.repeat(64);

const overview = {
  box: 'mattbox',
  lend: 'window',
  lendingNow: false,
  window: { start: '23:00', end: '07:00' },
  mesh: true,
  privateOnMesh: false,
  canChange: true,
};

const run = {
  id: 12,
  owner: 'juraj',
  repo: 'salmon-linux',
  private: false,
  workflowFile: '.github/workflows/build.yml',
  workflowName: 'Build',
  number: 7,
  event: 'push',
  sha: '1234567890abcdef',
  gitRef: 'refs/heads/main',
  title: 'Boot faster',
  actor: 'juraj',
  state: 'failure',
  message: '',
  created: 1_790_000_000,
  started: 1_790_000_005,
  finished: 1_790_000_065,
};

const job = {
  id: 31,
  runId: 12,
  jobKey: 'image',
  name: 'image',
  matrix: { arch: 'x86_64' },
  state: 'failure',
  placement: 'mesh',
  runner: 'officebox',
  exitCode: 2,
  outputs: { digest: 'sha256:abc' },
  continueOnError: false,
  logLen: 90,
  created: 1_790_000_000,
  started: 1_790_000_005,
  finished: 1_790_000_065,
};

const log = '##[group]Make the image\nmkfs: no space\n##[result] failure 60s\n';
const artifact = { job: 31, name: 'salmon-iso', size: 2048 };
const ref = { ref: 'refs/heads/main', sha: 'a'.repeat(40), canRun: true };
const workflows = { ...ref, workflows: [{ file: run.workflowFile, name: 'Build' }] };

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

/** What losos-ci answers to `path`, or null for a route it does not have. */
function answer(method: string, path: string, query: URLSearchParams): unknown {
  switch (`${method} ${path}`) {
    case 'GET /api/ci':
      return overview;
    case 'GET /api/ci/runs':
      return { runs: [{ ...run, jobs: [{ name: 'image', state: 'failure', runner: 'officebox' }] }] };
    case 'GET /api/ci/runs/12':
    case 'GET /api/ci/runs/13':
      return { ...run, id: Number(path.split('/').at(-1)), jobs: [job], artifacts: [artifact], canChange: true };
    case 'GET /api/ci/jobs/31/log': {
      const from = Number(query.get('from') ?? 0);
      return { state: 'failure', from, next: log.length, text: log.slice(from) };
    }
    case 'GET /api/ci/workflows':
      return workflows;
    case 'PUT /api/ci/runner':
      return { lend: 'always' };
    case 'POST /api/ci/runs/12/rerun':
    case 'POST /api/ci/dispatch':
      return { id: 13 };
    default:
      return null;
  }
}

async function open(path: string, live = true) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  const sent: { path: string; body: unknown }[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'mesh', sharing: true }));
  await page.route(/\/api\/ci(\/|\?|$)/, (route) => {
    const request = route.request();
    const url = new URL(request.url());
    const method = request.method();
    if (method !== 'GET') sent.push({ path: `${method} ${url.pathname}`, body: request.postDataJSON() });
    const body = live ? answer(method, url.pathname, url.searchParams) : null;
    return body === null ? json(route, 404, { error: 'notShared' }) : json(route, 200, body);
  });
  await page.addInitScript((key) => {
    window.sessionStorage.setItem('losos-token', key);
    window.localStorage.setItem('losos-tour', 'seen');
  }, token);
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, errors, sent, close: () => context.close() };
}

console.log('admin-ui Mesh CI checks');

await check('the runs are listed under the card of this box\'s runner', async () => {
  const { page, errors, sent, close } = await open('/ci');
  await page.getByText('Build #7', { exact: true }).waitFor();
  await page.getByText('The mesh\'s queue answers, so jobs can go to other boxes.').waitFor();
  await page.getByText('Always', { exact: true }).click();
  await page.getByText('Saved.', { exact: true }).waitFor();
  assert.deepEqual(sent, [{ path: 'PUT /api/ci/runner', body: { lend: 'always' } }]);
  assert.deepEqual(errors, []);
  await close();
});

await check('a run shows its job, the log by steps, the outputs and the files it kept', async () => {
  const { page, errors, close } = await open('/ci/runs/12');
  await page.getByText('Ran on officebox').waitFor();
  await page.getByText('Make the image', { exact: true }).waitFor();
  await page.getByText('mkfs: no space', { exact: true }).waitFor();
  await page.getByText('sha256:abc', { exact: true }).waitFor();
  await page.getByText('salmon-iso', { exact: true }).waitFor();
  assert.deepEqual(errors, []);
  await close();
});

await check('Run again opens the new run', async () => {
  const { page, sent, close } = await open('/ci/runs/12');
  await page.getByRole('button', { name: 'Run again', exact: true }).click();
  await page.waitForURL('**/ci/runs/13');
  assert.deepEqual(sent.map((call) => call.path), ['POST /api/ci/runs/12/rerun']);
  await close();
});

await check('a workflow is run by hand from its repository', async () => {
  const { page, sent, close } = await open('/ci');
  await page.locator('[data-task="run-workflow"]').click();
  await page.locator('#ci-dispatch-repo').fill('juraj/salmon-linux');
  await page.locator('#ci-dispatch-title').locator('xpath=ancestor::form').locator('[type=submit]').click();
  await page.locator('#ci-dispatch-workflow').waitFor();
  await page.locator('#ci-dispatch-title').locator('xpath=ancestor::form').locator('[type=submit]').click();
  await page.waitForURL('**/ci/runs/13');
  const input = { owner: 'juraj', repo: 'salmon-linux', workflow: run.workflowFile, ref: '' };
  assert.deepEqual(sent, [{ path: 'POST /api/ci/dispatch', body: input }]);
  await close();
});

await check('a box that is in no mesh says why there is nothing', async () => {
  const { page, close } = await open('/ci', false);
  await page.getByText('Mesh CI runs only while this box shares its storage').waitFor();
  await close();
});

await browser.close();
await closeServer();
finish();
