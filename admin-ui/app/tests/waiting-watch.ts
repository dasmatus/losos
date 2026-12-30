/* Watches a page for anything that asks a person to wait: a spinner, a
 * skeleton, or a page area with nothing in it. It looks once a frame, as a
 * person would, and keeps what it saw with how long it lasted. */
import type { Page } from 'playwright';

export interface Wait {
  path: string;
  what: string;
  ms: number;
}

interface Watched extends Window {
  lososWaits: Wait[];
}

export async function watchWaits(page: Page): Promise<void> {
  await page.addInitScript(() => {
    const waits: Wait[] = [];
    (window as unknown as Watched).lososWaits = waits;
    const seen = (element: Element) => element.checkVisibility() && element.getBoundingClientRect().width > 0;
    const waiting = (): string | null => {
      const drawn = [...document.querySelectorAll('[data-slot=spinner], [data-slot=skeleton], [data-testid=no-page]')].find(seen);
      if (drawn !== undefined) return drawn.getAttribute('data-slot') ?? 'no-page';
      const main = document.querySelector('main');
      return main !== null && (main as HTMLElement).innerText.trim() === '' && main.querySelector('svg, img, canvas, iframe, input') === null ? 'empty page' : null;
    };
    let last = performance.now();
    const look = () => {
      const now = performance.now();
      const what = waiting();
      const open = waits.at(-1);
      if (what !== null) {
        if (open?.what === what && open.path === location.pathname) open.ms += now - last;
        else waits.push({ path: location.pathname, what, ms: now - last });
      }
      last = now;
      requestAnimationFrame(look);
    };
    requestAnimationFrame(look);
  });
}

/** What the page has made people wait for since the last question. */
export async function waitsSoFar(page: Page): Promise<Wait[]> {
  return page.evaluate(() => (window as unknown as Watched).lososWaits.splice(0));
}
