/* Chromium for the browser checks, with every page held online: the Nix
 * sandbox has only loopback, so Chromium reports navigator.onLine false and
 * the offline-first pages (src/offline/, Notes, Office) read their saved
 * copy. DevTools' network conditions override the OS, page by page.
 * LOSOS_CHROMIUM names a chromium binary when Playwright's own is missing. */

import { chromium, type Browser, type CDPSession } from 'playwright';
import { bridgeGraphs } from './graph-bridge.ts';
import { films } from './video.ts';

/** `whole`: all of Chromium, not its headless shell, which gives no window
 * but the first a full screen. */
export async function launch({ args = [] as string[], whole = false }: { args?: string[]; whole?: boolean } = {}): Promise<Browser> {
  const executablePath: string | undefined = Bun.env.LOSOS_CHROMIUM || undefined;
  const browser = await chromium.launch({ chromiumSandbox: false, executablePath, args, ...(whole && executablePath === undefined ? { channel: 'chromium' } : {}) });
  const newContext = browser.newContext.bind(browser);
  browser.newContext = async (options) => {
    const context = await newContext(films.options(options));
    /* Every settings fold open (screens/settings/folds.tsx's "Open all"),
     * so a check reaches any setting without opening its section first.
     * A check of the folds as shipped sets `losos-check-folds-shipped` and
     * reloads. */
    await context.addInitScript(() => {
      try {
        if (localStorage.getItem('losos-check-folds-shipped') === null) localStorage.setItem('losos-settings-folds', 'open');
      } catch {
        // about:blank has no storage.
      }
    });
    await bridgeGraphs(context);
    films.watch(context);
    const sessions: CDPSession[] = [];
    let offline = options?.offline === true;
    const newPage = context.newPage.bind(context);
    context.newPage = async () => {
      const page = await newPage();
      const session = await context.newCDPSession(page);
      sessions.push(session);
      await network(session, offline);
      return page;
    };
    const setOffline = context.setOffline.bind(context);
    context.setOffline = async (value) => {
      offline = value;
      await setOffline(value);
      await Promise.all(sessions.map((s) => network(s, value).catch(() => {})));
    };
    return context;
  };
  browser.newPage = async (options) => {
    const context = await browser.newContext(options);
    const page = await context.newPage();
    // Closing the page closes its context too, as Browser.newPage's own does.
    page.on('close', () => void context.close().catch(() => {}));
    return page;
  };
  films.finishOnClose(browser);
  return browser;
}

/* A latency of zero with no throughput limit reads as "no emulation" and
 * leaves the OS's answer in place; any latency at all makes it an override. */
function network(session: CDPSession, offline: boolean): Promise<unknown> {
  return session.send('Network.emulateNetworkConditions', { offline, latency: 0.001, downloadThroughput: -1, uploadThroughput: -1 });
}
