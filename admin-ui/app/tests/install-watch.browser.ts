/* The browser install progress page under the appliance CSP: a running
 * stream, a succeeded box that is rebooting (with its dynamic local name),
 * and a failed install. Each has no shell header. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { InstallStatus, StepStatus, type LogEntry, type WatchSnapshot, type WatchStep } from '../src/install/types.ts';

interface FakeEvent {
  event: 'snapshot' | 'status' | 'log';
  data: unknown;
}

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

function json(route: Route, status: number, body: unknown) {
  return route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });
}

function baseSnapshot(overrides: Partial<WatchSnapshot> = {}): WatchSnapshot {
  const steps: WatchStep[] = [
    { id: 'step-0', todo: 'Partition the drives', doing: 'Partitioning the drives', status: StepStatus.Done },
    { id: 'step-1', todo: 'Copy LosOS', doing: 'Copying the system', status: StepStatus.Active },
    { id: 'step-2', todo: 'Finish setup', doing: 'Finishing setup', status: StepStatus.Pending },
  ];
  return {
    status: InstallStatus.Running,
    steps,
    currentStep: 1,
    progressPercent: 60,
    drives: ['/dev/vda', '/dev/vdb'],
    tpm: true,
    hostName: 'mattbox',
    activity: 'Copying the system',
    networkWaitSecs: null,
    elapsedSecs: 65,
    error: null,
    rebooting: false,
    addresses: ['http://192.168.122.56'],
    logs: [{ seq: 1, elapsedSecs: 2, line: 'partitioned /dev/vda' }, { seq: 2, elapsedSecs: 30, line: 'copying the store' }],
    ...overrides,
  };
}

async function open({ snapshot, events = [] }: { snapshot: WatchSnapshot; events?: FakeEvent[] }) {
  const page: Page = await browser.newPage({ viewport: { width: 1100, height: 900 }, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));

  await page.addInitScript((queued: FakeEvent[]) => {
    const state = window as unknown as { __violations: string[] };
    state.__violations = [];
    document.addEventListener('securitypolicyviolation', (event) =>
      state.__violations.push(`${event.violatedDirective} ${event.blockedURI}`),
    );

    class FakeEventSource {
      readyState = 0;
      onopen: ((event: Event) => void) | null = null;
      onerror: ((event: Event) => void) | null = null;
      private readonly listeners = new Map<string, ((event: MessageEvent<string>) => void)[]>();

      constructor(_url: string) {
        window.setTimeout(() => {
          this.readyState = 1;
          this.onopen?.(new Event('open'));
          for (const item of queued) {
            const message = new MessageEvent<string>(item.event, { data: JSON.stringify(item.data) });
            for (const listener of this.listeners.get(item.event) ?? []) listener(message);
          }
        }, 25);
      }

      addEventListener(type: string, listener: (event: MessageEvent<string>) => void): void {
        const list = this.listeners.get(type) ?? [];
        list.push(listener);
        this.listeners.set(type, list);
      }

      removeEventListener(): void {}

      close(): void {
        this.readyState = 2;
      }
    }

    Object.defineProperty(window, 'EventSource', {
      configurable: true,
      writable: true,
      value: FakeEventSource,
    });
  }, events);

  await page.route('**/api/install/status', (route) => json(route, 200, snapshot));
  await page.goto(`${origin}/install/`, { waitUntil: 'networkidle' });

  const violations = (): Promise<string[]> =>
    page.evaluate(() => (window as unknown as { __violations: string[] }).__violations);
  return { page, errors, violations };
}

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
