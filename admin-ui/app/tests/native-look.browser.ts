/* The LosOS app's first screens: one sentence, no gray text, nothing
 * outside the window at any size, and a box that does not answer said in
 * plain words. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { runner } from './harness.ts';
import { boxList, open, pickBox, shoot, shut, typeAddress, violations, waitForCommand } from './native-page.ts';

const { check, finish } = runner();

const settled = (page: Page) => page.waitForFunction(() => document.querySelector<HTMLCanvasElement>('.wizard-wipe')?.hidden !== false);

/* Words cut off, or in the muted gray. */
const faults = (page: Page) =>
  page.evaluate(() => {
    const step = document.querySelector('.wizard-step')?.getBoundingClientRect();
    const found = [];
    if (step === undefined || Math.abs(step.top + step.bottom - innerHeight) / innerHeight > 0.5) found.push('not in the middle');
    if (document.documentElement.scrollWidth > innerWidth) found.push('wider than the window');
    const ink = getComputedStyle(document.querySelector('main') ?? document.body).color;
    for (const e of document.querySelectorAll<HTMLElement>('main h1, main p, main button, main code span')) {
      if (e.closest('.sr-only') !== null) continue;
      const at = e.getBoundingClientRect();
      if (at.left < 0 || at.right > innerWidth + 1) found.push(`outside: ${e.textContent}`);
      if (e.matches('h1, p:not(.first-bad), code span') && getComputedStyle(e).color !== ink) found.push(`gray: ${e.textContent}`);
    }
    return found;
  });

const sizes = { desktop: { width: 1280, height: 800 }, small: { width: 900, height: 620 }, phone: { width: 390, height: 844 } };

for (const [size, viewport] of Object.entries(sizes)) {
  for (const scheme of ['light', 'dark'] as const) {
    await check(`${size}, ${scheme}: every screen fits, and says itself in one sentence`, async () => {
      const page = await open('windows', false, 'en-GB', scheme);
      await page.setViewportSize(viewport);
      const seen = async (name: string) => {
        await settled(page);
        assert.deepEqual(await faults(page), [], name);
        await shoot(page, `${size}-${scheme}-${name}`);
      };
      await boxList(page);
      await page.waitForFunction(() => {
        const fish = document.querySelector<HTMLCanvasElement>('.wizard-salmon');
        return fish?.getContext('2d')?.getImageData(300, 150, 1, 1).data[3] === 255;
      });
      assert.equal(await page.getByRole('button').count(), 2, 'the other boxes are in the list, not buttons');
      await seen('find');
      await typeAddress(page, 'mattbox');
      await seen('type');
      await page.getByRole('button', { name: 'Go there' }).click();
      await page.getByRole('heading', { name: 'Does mattbox show the same code?' }).waitFor();
      await seen('code');
      assert.deepEqual(await violations(page), []);
      await page.context().close();
    });

    await check(`${size}, ${scheme}: a box that does not answer is named, and why is in a tooltip`, async () => {
      const page = await open('windows', false, 'en-GB', scheme, 'silent');
      await page.setViewportSize(viewport);
      await pickBox(page, 'officebox');
      await page.getByRole('heading', { name: 'officebox does not answer' }).waitFor();
      await settled(page);
      assert.deepEqual(await faults(page), []);
      await shoot(page, `${size}-${scheme}-silent`);
      await page.locator('[data-slot="hint-mark"]').hover();
      await page.locator('[data-slot="hint-popup"]').getByText('Dns Failed').waitFor();
      await page.getByRole('button', { name: 'Look for others' }).click();
      await boxList(page);
      await page.context().close();
    });
  }
}

/* A phone's screen, down to one with its keyboard up and one on its side. */
const phones = { small: [320, 568], common: [360, 800], keyboard: [390, 480], sideways: [667, 375] } as const;

for (const [phone, [width, height]] of Object.entries(phones)) {
  await check(`a phone (${phone}) has the salmon in sight on every screen`, async () => {
    const page = await open('android', false);
    await page.setViewportSize({ width, height });
    const swims = async (name: string) => {
      await settled(page);
      const shown = await page.locator('.wizard-salmon').evaluate((fish) => {
        const at = fish.getBoundingClientRect();
        return (Math.min(at.bottom, innerHeight) - Math.max(at.top, 0)) / at.height;
      });
      assert.ok(shown > 0.7, `${name}: ${Math.round(shown * 100)}% of the salmon`);
    };
    await boxList(page);
    await swims('find');
    await typeAddress(page, 'mattbox');
    await swims('type');
    await page.getByRole('button', { name: 'Go there' }).click();
    await page.getByRole('heading', { name: 'Does mattbox show the same code?' }).waitFor();
    await swims('code');
    await page.context().close();
  });
}

/* A tile of a tiling desktop: a quarter of the screen, a narrow column and a
 * strip along the edge. */
const tiles = { quarter: [460, 505], column: [300, 420], strip: [460, 260], wide: [620, 300] } as const;

for (const [tile, [width, height]] of Object.entries(tiles)) {
  await check(`a tile (${tile}) holds every screen's words and buttons`, async () => {
    const page = await open('linux', false);
    await page.setViewportSize({ width, height });
    const held = async (name: string) => {
      await settled(page);
      const below = await page.locator('.first-actions').evaluate((at) => at.getBoundingClientRect().bottom - innerHeight);
      assert.ok(below <= 0, `${name}: the buttons end ${Math.round(below)} px below the window`);
      const faulty = await faults(page);
      assert.deepEqual(faulty.filter((fault) => fault !== 'not in the middle'), [], name);
      const mark = page.locator('.first-more');
      if ((await mark.count()) > 0) assert.ok(((await mark.boundingBox())?.x ?? width) + 8 < width, `${name}: the mark is cut off`);
      await shoot(page, `tile-${tile}-${name}`);
    };
    await boxList(page);
    await held('find');
    await typeAddress(page, 'mattbox');
    await held('type');
    await page.getByRole('button', { name: 'Go there' }).click();
    await page.getByRole('heading', { name: 'Does mattbox show the same code?' }).waitFor();
    await held('code');
    await page.context().close();
  });
}

await check('with no box in sight the app asks for the name, and a bare name is one on this network', async () => {
  const page = await open('windows', false, 'en-GB', 'light', 'public', 'none');
  await page.getByRole('textbox', { name: 'Box address' }).fill('tidy-losos');
  await page.getByRole('button', { name: 'Look again' }).waitFor();
  await page.getByRole('button', { name: 'Go there' }).click();
  await waitForCommand(page, 'probe');
  const asked = await page.evaluate(() => (window as unknown as { __calls: { command: string; args: { url?: string } }[] }).__calls.find((c) => c.command === 'probe')?.args.url);
  assert.equal(asked, 'tidy-losos.local');
  await page.context().close();
});

await shut();
finish();
