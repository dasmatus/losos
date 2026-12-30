/* Settings › Mesh › Jobs (src/screens/settings/jobs-section.tsx), over
 * backend/src/http/routes_jobs.rs and market_jobs.rs: running a job on a
 * box and on the mesh, reading its output, stopping it, and a box with no
 * Swarm and no edge. Same arrangement as swarm.browser.ts. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Page, Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

enum Image {
  Python = 'docker.io/library/python@sha256:aa',
  Alpine = 'docker.io/library/alpine@sha256:bb',
}

class Fixture {
  static job(id: string, state: string, more: object = {}) {
    return {
      id, state, outcome: null, image: 'docker.io/library/alpine:3', vcpu: 1, memoryMib: 512, maxSeconds: 3600,
      command: [], createdAt: 1_790_000_000, startedAt: null, endedAt: null, exitCode: null, why: null, ...more,
    };
  }

  static box(node: string, name: string, ready = true) {
    return { node, name, ready, vcpus: 4, memory_mib: 8192 };
  }

  static rules() {
    return { images: [Image.Python, Image.Alpine], memoryMibPerVcpu: 2048 };
  }
}

interface Call {
  path: string;
  body: unknown;
}

interface Trouble {
  refuse?: boolean;
  /** The edge answers late, and says each time it is asked. */
  slow?: { millis: number; asked: () => void };
}

async function open(own: object, rented: object, { refuse = false, slow }: Trouble = {}) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 1400 }, locale: 'en-US' });
  const page = await context.newPage();
  const calls: Call[] = [];
  const note = (route: Route): void => {
    const request = route.request();
    calls.push({ path: `${request.method()} ${new URL(request.url()).pathname}`, body: request.postDataJSON() });
  };
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) =>
    json(route, 200, { name: 'eva', displayName: 'Eva', groups: ['losos-admins'], admin: true, spareKey: false, sections: [], standalone: true }),
  );
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/settings', (route) => json(route, 200, { hostName: 'kitchen', proxyEnable: true }));
  for (const [path, view] of [['jobs', own], ['market/jobs', rented]] as const) {
    await page.route(`**/api/${path}`, async (route) => {
      if (route.request().method() === 'GET') {
        if (slow !== undefined && path === 'market/jobs') {
          slow.asked();
          await Bun.sleep(slow.millis);
        }
        return json(route, 200, view);
      }
      note(route);
      return refuse ? json(route, 402, { error: 'not enough hours left' }) : json(route, 200, Fixture.job('new', 'queued'));
    });
  }
  await page.route('**/api/jobs/*/*', (route) => {
    note(route);
    return json(route, 200, Fixture.job('one', 'running', { logs: 'hello from the loft\n', endedAt: 1 }));
  });
  await page.addInitScript(() => {
    window.localStorage.setItem('losos-tour', 'seen');
    window.localStorage.setItem('losos-settings-folds', 'open');
  });
  await page.goto(`${origin}/settings/mesh`, { waitUntil: slow === undefined ? 'networkidle' : 'load' });
  const section = page.getByTestId('mesh-jobs');
  await section.waitFor();
  return { page, context, section, calls };
}

async function dialogOf(page: Page) {
  await page.getByRole('button', { name: 'Run a job', exact: true }).click();
  const dialog = page.getByRole('dialog');
  await dialog.waitFor();
  return dialog;
}

await check('a job goes to the picked box with the command in a shell', async () => {
  const boxes = [Fixture.box('n1', 'kitchen'), Fixture.box('n2', 'loft'), Fixture.box('n3', 'cellar', false)];
  const { page, context, section, calls } = await open({ boxes, jobs: [] }, { available: false });
  assert.match(await section.innerText(), /No jobs yet/);
  const dialog = await dialogOf(page);
  assert.deepEqual(await dialog.getByLabel('Where').locator('option').allInnerTexts(), ['kitchen', 'loft']);
  const run = dialog.getByRole('button', { name: 'Run', exact: true });
  assert.equal(await run.isDisabled(), true, 'a job without an image could be started');
  await dialog.getByLabel('Where').selectOption({ label: 'loft' });
  await dialog.getByLabel('Image').fill('docker.io/library/alpine:3');
  await dialog.getByLabel('Command').fill('echo hello');
  await dialog.getByLabel('Time limit (minutes)').fill('5');
  await run.click();
  await dialog.waitFor({ state: 'hidden' });
  assert.deepEqual(calls, [{
    path: 'POST /api/jobs',
    body: { node: 'n2', image: 'docker.io/library/alpine:3', vcpu: 1, memoryMib: 512, maxSeconds: 300, command: ['sh', '-c', 'echo hello'] },
  }]);
  await context.close();
});

await check('the mesh offers only the images its edge allows, and a refusal keeps the dialog', async () => {
  const { page, context, calls } = await open({ boxes: null, jobs: [] }, { rules: Fixture.rules(), jobs: [] }, { refuse: true });
  const dialog = await dialogOf(page);
  assert.deepEqual(await dialog.getByLabel('Image').locator('option').allInnerTexts(), ['python', 'alpine']);
  await dialog.getByRole('button', { name: 'Run', exact: true }).click();
  await page.locator('[data-toast]').filter({ hasText: 'not enough hours left' }).waitFor();
  assert.equal(await dialog.isVisible(), true);
  assert.deepEqual(calls, [{
    path: 'POST /api/market/jobs',
    body: { paid: true, image: Image.Python, vcpu: 1, memoryMib: 512, maxSeconds: 3600, command: [] },
  }]);
  await context.close();
});

await check('jobs show how they stand, their output, and stop only while they live', async () => {
  const jobs = [
    Fixture.job('one', 'running', { node: 'n1', startedAt: 1_790_000_001 }),
    Fixture.job('two', 'failed', { node: 'n1', outcome: 'failed', exitCode: 3, endedAt: 1_790_000_009, createdAt: 1_780_000_000 }),
  ];
  const rented = [Fixture.job('three', 'interrupted', { outcome: 'timedout', endedAt: 1, createdAt: 1_770_000_000, vcpuHoursCharged: 2 })];
  const { page, context, section, calls } = await open(
    { boxes: [Fixture.box('n1', 'kitchen')], jobs },
    { rules: Fixture.rules(), jobs: rented },
  );
  const rows = section.getByTestId('job');
  assert.equal(await rows.count(), 3);
  assert.match(await rows.nth(0).innerText(), /alpine:3[\s\S]*kitchen[\s\S]*Running/);
  assert.match(await rows.nth(1).innerText(), /Failed \(3\)/);
  assert.match(await rows.nth(2).innerText(), /On the mesh[\s\S]*2 vCPU-hours charged[\s\S]*Out of time/);
  assert.equal(await section.getByRole('button', { name: 'Stop', exact: true }).count(), 1);
  await rows.nth(0).getByRole('button', { name: 'Output', exact: true }).click();
  await page.getByTestId('job-output').filter({ hasText: 'hello from the loft' }).waitFor();
  await page.getByRole('dialog').getByRole('button', { name: 'Close', exact: true }).last().click();
  await rows.nth(0).getByRole('button', { name: 'Stop', exact: true }).click();
  await page.waitForTimeout(200);
  assert.deepEqual(calls.map((call) => call.path), ['GET /api/jobs/one/logs', 'POST /api/jobs/one/stop']);
  await context.close();
});

await check('an edge slower than the refresh holds up nothing and is heard out', async () => {
  let asked = 0;
  const { context, section } = await open(
    { boxes: [Fixture.box('n1', 'kitchen')], jobs: [Fixture.job('one', 'running', { node: 'n1' })] },
    { rules: Fixture.rules(), jobs: [Fixture.job('two', 'done', { outcome: 'done', endedAt: 1 })] },
    { slow: { millis: 7000, asked: () => (asked += 1) } },
  );
  const rows = section.getByTestId('job');
  assert.equal(await rows.count(), 1, 'the box\'s own job waited for the edge');
  await rows.nth(1).waitFor({ timeout: 9000 });
  assert.equal(asked, 1, 'the edge was asked again before it had answered');
  await context.close();
});

await check('a box with no Swarm and no edge says where jobs run', async () => {
  const { context, section } = await open({ boxes: null, jobs: [] }, { available: false });
  assert.match(await section.innerText(), /from a box that manages a Swarm/);
  assert.equal(await section.getByRole('button', { name: 'Run a job', exact: true }).isDisabled(), true);
  await context.close();
});

await browser.close();
await closeServer();
finish();
