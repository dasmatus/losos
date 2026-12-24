/* The browser install progress page under the appliance CSP: a running
 * stream, a succeeded box that is rebooting (with its dynamic local name),
 * and a failed install. Each has no shell header. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { checkNoGrey } from './install-watch-grey.ts';
import { baseSnapshot, type FakeEvent, openInstall } from './install-watch-page.ts';
import { InstallStatus, MeasureUnit, StepStatus, type LogEntry, type Measure } from '../src/install/types.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const open = (shown: Parameters<typeof openInstall>[1]) => openInstall({ browser, origin }, shown);

await check('a running install shows what it is doing, how far it is, the log and no header', async () => {
  const running = baseSnapshot();
  const events: FakeEvent[] = [
    { event: 'status', data: running },
    { event: 'log', data: { seq: 3, elapsedSecs: 66, line: 'installing the bootloader' } satisfies LogEntry },
    { event: 'measure', data: { unit: MeasureUnit.Bytes, done: 314_572_800, total: 419_430_400 } satisfies Measure },
  ];
  const { page, errors, violations } = await open({ snapshot: running, events });
  await page.getByRole('heading', { name: 'Installing LosOS' }).waitFor();
  assert.equal(await page.title(), 'Installing LosOS');
  await page.getByText('mattbox, on /dev/vda, /dev/vdb').waitFor();
  await page.locator('[data-step="done"]').getByText('Partition the drives').waitFor();
  await page.locator('[data-step="done"]').getByText('0:35').waitFor();
  const active = page.locator('[data-step="active"]');
  await active.getByText('315 MB of 419 MB copied').waitFor();
  assert.equal(await active.getByRole('progressbar').getAttribute('aria-valuenow'), '75');
  await active.getByText(/^0:3[1-9]$/).waitFor();
  assert.equal(await page.getByText('Copying the system', { exact: true }).count(), 1, 'the running step is named once');
  assert.doesNotMatch(await page.locator('[data-step="pending"]').innerText(), /\d:\d\d/);
  await page.getByText('installing the bootloader', { exact: true }).waitFor();
  assert.equal(await page.locator('[data-slot="badge"]').count(), 0, 'the page has no badges');
  assert.equal(await page.locator('header').count(), 0, 'the page must have no header or top bar');
  assert.deepEqual(await violations(), [], 'CSP violations');
  assert.deepEqual(errors, [], 'page errors');
  await page.close();
});

await check('a first status read that answers late does not undo what the stream said', async () => {
  const running = baseSnapshot();
  const measure = { unit: MeasureUnit.Bytes, done: 314_572_800, total: 419_430_400 } satisfies Measure;
  const events: FakeEvent[] = [{ event: 'status', data: running }, { event: 'measure', data: measure }];
  const { page } = await open({ snapshot: running, events, statusDelayMs: 400 });
  assert.equal(await page.getByRole('progressbar').getAttribute('aria-valuenow'), '75');
  await page.close();
});

await check('a step that cannot say how far it is shows no bar, and a clone its percent', async () => {
  const finished = { unit: MeasureUnit.Bytes, done: 419_430_400, total: 419_430_400 };
  for (const measure of [null, finished]) {
    const silent = await open({ snapshot: baseSnapshot({ measure }) });
    await silent.page.locator('[data-step="active"]').waitFor();
    assert.equal(await silent.page.getByRole('progressbar').count(), 0);
    await silent.page.close();
  }
  const clone = await open({ snapshot: baseSnapshot({ measure: { unit: MeasureUnit.Objects, done: 120, total: 266 } }) });
  await clone.page.getByText('45% downloaded').waitFor();
  await clone.page.close();
});

await check('a succeeded rebooting box says where it will be', async () => {
  const steps = baseSnapshot().steps.map((step) => ({ ...step, status: StepStatus.Done, elapsedSecs: 60 }));
  const done = baseSnapshot({ status: InstallStatus.Succeeded, steps, currentStep: steps.length, measure: null, rebooting: true, activity: null });
  const { page, errors, violations } = await open({ snapshot: done, events: [{ event: 'snapshot', data: done }] });
  await page.getByRole('heading', { name: 'LosOS is installed' }).waitFor();
  await page.getByText('http://mattbox.local', { exact: false }).waitFor();
  assert.equal(await page.locator('[data-step="done"]').count(), 3);
  assert.equal(await page.getByRole('progressbar').count(), 0);
  assert.deepEqual(await violations(), [], 'CSP violations');
  assert.deepEqual(errors, [], 'page errors');
  await page.close();
});

await check('a failed install says why, and which step it was', async () => {
  const failed = baseSnapshot({ status: InstallStatus.Failed, activity: null, error: 'The disk is full' });
  const { page, errors, violations } = await open({ snapshot: failed });
  await page.getByRole('heading', { name: 'The install failed' }).waitFor();
  await page.getByText('The disk is full', { exact: true }).waitFor();
  await page.locator('[data-step="active"]').getByText('Copy LosOS').waitFor();
  assert.equal(await page.getByRole('progressbar').count(), 0, 'a failed step has no moving bar');
  assert.ok(await page.getByRole('button', { name: 'Reconnect' }).isVisible(), 'a retry button is offered');
  assert.deepEqual(await violations(), [], 'CSP violations');
  assert.deepEqual(errors, [], 'page errors');
  await page.close();
});

await check('no state of the page has grey text, and the title carries its hint', () => checkNoGrey({ browser, origin }));

await closeServer();
await browser.close();
finish();
