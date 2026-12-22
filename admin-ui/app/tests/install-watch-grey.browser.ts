/* The install progress page has no grey text: its words are drawn in the
 * page's ink, and what explains the page is a hint on its title. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { baseSnapshot, openInstall } from './install-watch-page.ts';
import { InstallStatus } from '../src/install/types.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const open = (shown: Parameters<typeof openInstall>[1]) => openInstall({ browser, origin }, shown);

/** The page's words drawn in either of the palette's two greys. */
function greyText(page: Page): Promise<string[]> {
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

await check('no state of the page has grey text, and the title carries its hint', async () => {
  const states = [
    baseSnapshot(),
    baseSnapshot({ drives: [], logs: [], activity: null }),
    baseSnapshot({ status: InstallStatus.Failed, tpm: false, networkWaitSecs: 5 }),
  ];
  for (const snapshot of states) {
    const { page } = await open({ snapshot });
    await page.getByText('Copy LosOS').waitFor();
    const grey = await greyText(page);
    assert.equal(grey.length, 0, `grey text: ${grey.join(' | ')}`);
    await page.getByRole('heading', { name: 'Installing LosOS' }).hover();
    await page.locator('[data-slot="hint-popup"]').getByText('You can close this tab', { exact: false }).waitFor();
    await page.close();
  }
});

await closeServer();
await browser.close();
finish();
