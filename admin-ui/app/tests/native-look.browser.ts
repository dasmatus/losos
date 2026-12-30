/* The LosOS app's Connect screen: in the middle of the window, no gray
 * text, and a box that does not answer said in plain words. */

import assert from './assert.ts';
import { runner } from './harness.ts';
import { open, shoot, shut, violations } from './native-page.ts';

const { check, finish } = runner();

for (const platform of ['macos', 'windows']) {
  await check(`${platform}: the screen is in the middle, and what explains it is in tooltips`, async () => {
    const page = await open(platform, false, 'en-GB', 'dark');
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.getByRole('button', { name: /officebox\.local/ }).waitFor();
    await page.waitForTimeout(800);
    const off = await page.evaluate(() => {
      const box = document.querySelector('main > .m-auto')?.getBoundingClientRect();
      if (box === undefined) return null;
      return [Math.abs(box.left + box.right - innerWidth) / 2, Math.abs(box.top + box.bottom - innerHeight) / 2];
    });
    assert.ok(off !== null && off[0] < 2 && off[1] < 30, `off the middle by ${off}`);
    const gray = await page.evaluate(() => {
      const probe = document.createElement('i');
      probe.className = 'text-muted';
      document.body.append(probe);
      const muted = getComputedStyle(probe).color;
      probe.remove();
      return [...document.querySelectorAll('main *')]
        .filter((e) => [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent?.trim()) && !e.closest('.sr-only') && getComputedStyle(e).color === muted)
        .map((e) => e.textContent);
    });
    assert.deepEqual(gray, [], 'no gray text');
    await shoot(page, `${platform}-wide`);
    await page.getByRole('button', { name: /mattbox\.local/ }).hover();
    await page.locator('[data-slot="hint-popup"]').getByText('Found on this network · 26.12').waitFor();
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a box that does not answer is named, and the connection's words are in a tooltip`, async () => {
    const page = await open(platform, false, 'en-GB', 'light', 'silent');
    await page.getByRole('button', { name: /officebox\.local/ }).click();
    await page.getByText('officebox.local does not answer. Check that it is on').waitFor();
    await page.locator('[data-slot="hint-mark"]').hover();
    await page.locator('[data-slot="hint-popup"]').getByText('Dns Failed').waitFor();
    await shoot(page, `${platform}-silent`);
    await page.context().close();
  });
}

await shut();
finish();
