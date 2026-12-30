/* The install progress page has no grey text: its words are drawn in the
 * page's ink, and what explains the page is a hint on its title.
 * install-watch.browser.ts runs it. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { baseSnapshot, openInstall } from './install-watch-page.ts';
import { InstallStatus } from '../src/install/types.ts';

/** The page's words drawn in either of the palette's two greys. */
export function greyText(page: Page): Promise<string[]> {
  return page.evaluate(() => {
    const probe = document.body.appendChild(document.createElement('span'));
    const greys = ['--muted', '--faint'].map((name) => {
      probe.style.color = `var(${name})`;
      return getComputedStyle(probe).color;
    });
    probe.remove();
    const found: string[] = [];
    const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
    for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
      const parent = node.parentElement;
      const words = node.textContent?.trim() ?? '';
      if (parent === null || words === '' || parent.closest('script, style, .sr-only') !== null) continue;
      if (greys.includes(getComputedStyle(parent).color)) found.push(words);
    }
    return found;
  });
}

/** Opens the page in each of its states and looks for grey words, then for the title's hint. */
export async function checkNoGrey(target: Parameters<typeof openInstall>[0]): Promise<void> {
  const states = [
    baseSnapshot(),
    baseSnapshot({ steps: [], measure: null, drives: [], logs: [], activity: null }),
    baseSnapshot({ status: InstallStatus.Failed, tpm: false, networkWaitSecs: 5 }),
  ];
  for (const snapshot of states) {
    const { page } = await openInstall(target, { snapshot });
    await page.getByText('mattbox').first().waitFor();
    const grey = await greyText(page);
    assert.equal(grey.length, 0, `grey text: ${grey.join(' | ')}`);
    await page.getByRole('heading', { name: /LosOS|install failed/ }).hover();
    await page.locator('[data-slot="hint-popup"]').getByText('You can close this tab', { exact: false }).waitFor();
    await page.close();
  }
}
