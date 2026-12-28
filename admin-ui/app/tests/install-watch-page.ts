/* The install progress page on a pretend installer, for the checks of it:
 * a snapshot to start from, and the page opened on one with its stream. */

import type { Browser, Page, Route } from 'playwright';
import { InstallStatus, MeasureUnit, StepStatus, type WatchSnapshot, type WatchStep } from '../src/install/types.ts';

export interface FakeEvent {
  event: 'snapshot' | 'status' | 'log' | 'measure';
  data: unknown;
}

function json(route: Route, status: number, body: unknown) {
  return route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });
}

export function baseSnapshot(overrides: Partial<WatchSnapshot> = {}): WatchSnapshot {
  const steps: WatchStep[] = [
    { id: 'step-0', todo: 'Partition the drives', doing: 'Partitioning the drives', status: StepStatus.Done, elapsedSecs: 35 },
    { id: 'step-1', todo: 'Copy LosOS', doing: 'Copying the system', status: StepStatus.Active, elapsedSecs: 30 },
    { id: 'step-2', todo: 'Finish setup', doing: 'Finishing setup', status: StepStatus.Pending, elapsedSecs: null },
  ];
  return {
    status: InstallStatus.Running,
    steps,
    currentStep: 1,
    measure: { unit: MeasureUnit.Bytes, done: 209_715_200, total: 419_430_400 },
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

/** Opens /install/ on `snapshot`, with `events` on its stream. A delay lets
 * the stream speak before the first status read answers. */
export async function openInstall(
  { browser, origin }: { browser: Browser; origin: string },
  { snapshot, events = [], statusDelayMs = 0 }: { snapshot: WatchSnapshot; events?: FakeEvent[]; statusDelayMs?: number },
) {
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
      #readyState = 0;
      get readyState() { return this.#readyState; }
      #onopen: ((event: Event) => void) | null = null;
      get onopen() { return this.#onopen; }
      set onopen(value: ((event: Event) => void) | null) { this.#onopen = value; }
      #onerror: ((event: Event) => void) | null = null;
      get onerror() { return this.#onerror; }
      set onerror(value: ((event: Event) => void) | null) { this.#onerror = value; }
      private readonly listeners = new Map<string, ((event: MessageEvent<string>) => void)[]>();

      constructor(_url: string) {
        window.setTimeout(() => {
          this.#readyState = 1;
          this.#onopen?.(new Event('open'));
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
        this.#readyState = 2;
      }
    }

    Object.defineProperty(window, 'EventSource', {
      configurable: true,
      writable: true,
      value: FakeEventSource,
    });
  }, events);

  await page.route('**/api/install/status', async (route) => {
    await Bun.sleep(statusDelayMs);
    await json(route, 200, snapshot);
  });
  await page.goto(`${origin}/install/`, { waitUntil: 'networkidle' });

  const violations = (): Promise<string[]> =>
    page.evaluate(() => (window as unknown as { __violations: string[] }).__violations);
  return { page, errors, violations };
}
