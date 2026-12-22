/* The browser install progress page under the appliance CSP: a running
 * stream, a succeeded box that is rebooting (with its dynamic local name),
 * and a failed install. Each has no shell header. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { baseSnapshot, type FakeEvent, openInstall } from './install-watch-page.ts';
import { InstallStatus, StepStatus, type LogEntry } from '../src/install/types.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const open = (shown: Parameters<typeof openInstall>[1]) => openInstall({ browser, origin }, shown);

await check('a running install shows steps, progress, live logs, no header and no CSP violation', async () => {
  const extra: LogEntry = { seq: 3, elapsedSecs: 66, line: 'installing the bootloader' };
  const running = baseSnapshot();
  const events: FakeEvent[] = [
    { event: 'log', data: extra },
    {
      event: 'status',
      data: {
        ...running,
        progressPercent: 75,
        activity: 'Installing the bootloader',
        elapsedSecs: 70,
        logs: [...running.logs, extra],
      },
    },
  ];
  const { page, errors, violations } = await open({ snapshot: running, events });
  await page.getByRole('heading', { name: 'Installing LosOS' }).waitFor();
  assert.equal(await page.title(), 'Installing LosOS');
  await page.getByText('Partition the drives').waitFor();
  await page.getByText('Copy LosOS').waitFor();
  await page.getByText('Installing the bootloader', { exact: true }).waitFor();
  await page.getByText('installing the bootloader', { exact: true }).waitFor();
  await page.getByText('3 lines').waitFor();
  assert.equal(await page.getByRole('progressbar').getAttribute('aria-valuenow'), '75');
  assert.equal(await page.locator('header').count(), 0, 'the page must have no header or top bar');
  assert.deepEqual(await violations(), [], 'CSP violations');
  assert.deepEqual(errors, [], 'page errors');
  await page.close();
});

await check('a succeeded rebooting box shows 100 percent and its dynamic local address', async () => {
  const steps = baseSnapshot().steps.map((step) => ({ ...step, status: StepStatus.Done }));
  const done = baseSnapshot({
    status: InstallStatus.Succeeded,
    steps,
    currentStep: steps.length,
    progressPercent: 100,
    rebooting: true,
    activity: null,
    elapsedSecs: 420,
  });
  const { page, errors, violations } = await open({
    snapshot: done,
    events: [{ event: 'snapshot', data: done }],
  });
  await page.getByText('Installed', { exact: true }).waitFor();
  await page.getByText('http://mattbox.local', { exact: false }).waitFor();
  assert.equal(await page.getByRole('progressbar').getAttribute('aria-valuenow'), '100');
  assert.ok(await page.getByText('Rebooting', { exact: true }).isVisible(), 'the connection says rebooting');
  assert.equal(await page.locator('header').count(), 0, 'the page must have no header or top bar');
  assert.deepEqual(await violations(), [], 'CSP violations');
  assert.deepEqual(errors, [], 'page errors');
  await page.close();
});

await check('a failed install shows the failed badge and the error message', async () => {
  const failed = baseSnapshot({
    status: InstallStatus.Failed,
    progressPercent: 40,
    activity: null,
    error: 'The disk is full',
  });
  const { page, errors, violations } = await open({ snapshot: failed });
  await page.getByText('Failed', { exact: true }).waitFor();
  await page.getByText('The disk is full', { exact: true }).waitFor();
  assert.ok(await page.getByRole('button', { name: 'Reconnect' }).isVisible(), 'a retry button is offered');
  assert.equal(await page.locator('header').count(), 0, 'the page must have no header or top bar');
  assert.deepEqual(await violations(), [], 'CSP violations');
  assert.deepEqual(errors, [], 'page errors');
  await page.close();
});

await closeServer();
await browser.close();
finish();
