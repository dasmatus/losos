/* The LosOS app beside an edge with a sign-in address: the edge stands for
 * its boxes, the person says who they are, and the box it names is opened
 * the way any other is. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { runner } from './harness.ts';
import { Shown, boxList, calls, open, shoot, shut, violations, waitForCommand } from './native-page.ts';

const { check, finish } = runner();

const labels = async (page: Page) => (await boxList(page)).locator('option:not([hidden])').allTextContents();
const say = async (page: Page, name: string) => {
  await page.getByRole('textbox', { name: 'your name' }).fill(name);
  await page.getByRole('button', { name: 'Open my box' }).click();
};

const sizes = { desktop: { width: 1280, height: 800 }, phone: { width: 390, height: 844 }, small: { width: 320, height: 568 } };

for (const [size, viewport] of Object.entries(sizes)) {
  for (const scheme of ['light', 'dark'] as const) {
    await check(`${size}, ${scheme}: the edge is shown in place of its box`, async () => {
      const page = await open('windows', false, 'en-GB', scheme, 'self-signed', 'edge');
      await page.setViewportSize(viewport);
      await page.getByRole('heading', { name: 'I am' }).waitFor();
      assert.deepEqual(await labels(page), ['officebox'], 'only the box that is not its own');
      assert.equal(await page.getByText('mattbox').count(), 0);
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'fits');
      await shoot(page, `${size}-${scheme}-person`);
      assert.deepEqual(await violations(page), []);
      await page.context().close();
    });
  }
}

await check('a name opens its box, after the certificate', async () => {
  const page = await open('windows', false, 'en-GB', 'light', 'self-signed', 'edge');
  await say(page, ' anna ');
  await page.getByRole('heading', { name: 'Does mattbox show the same code?' }).waitFor();
  const made = await calls(page);
  assert.deepEqual(made.find((call) => call.command === 'edge_box')?.args, { url: 'http://losos-edge.local:8443', name: 'anna' });
  assert.ok(!made.some((call) => call.command === 'open_box'), 'nothing opened yet');
  await page.getByRole('button', { name: 'Yes, the same' }).click();
  await waitForCommand(page, 'open_box');
  const opened = (await calls(page)).find((call) => call.command === 'open_box');
  assert.equal(opened?.args.url, Shown.Box);
  await page.context().close();
});

await check('a box the app never met is not opened, and neither is none', async () => {
  const page = await open('windows', false, 'en-GB', 'light', 'self-signed', 'edge');
  for (const name of ['jana', 'nobody']) {
    await say(page, name);
    await page.getByRole('alert').getByText('losos-edge has no box for you').waitFor();
  }
  assert.ok(!(await calls(page)).some((call) => call.command === 'probe'), 'no box was asked');
  await page.context().close();
});

await check('a box saved here stays on offer, with the edge in its list', async () => {
  const page = await open('windows', false, 'en-GB', 'light', 'self-signed', 'edge-saved');
  const list = await boxList(page);
  assert.deepEqual(await labels(page), ['homebox', 'officebox', 'losos-edge']);
  await list.selectOption({ label: 'losos-edge' });
  await page.getByRole('heading', { name: 'I am' }).waitFor();
  await page.context().close();
});

await check('the address can still be typed, and the edge chosen again', async () => {
  const page = await open('windows', false, 'en-GB', 'light', 'self-signed', 'edge');
  await page.getByRole('button', { name: 'It is another one' }).click();
  await page.getByRole('textbox', { name: 'Box address' }).waitFor();
  await (await boxList(page)).selectOption({ label: 'losos-edge' });
  await page.getByRole('textbox', { name: 'your name' }).waitFor();
  await page.context().close();
});

for (const [locale, words] of Object.entries({ 'sk-SK': 'Otvoriť moje zariadenie', 'de-DE': 'Meine Box öffnen' })) {
  await check(`it speaks ${locale}`, async () => {
    const page = await open('windows', false, locale, 'light', 'self-signed', 'edge');
    await page.getByRole('button', { name: words }).waitFor();
    await page.context().close();
  });
}

await shut();
finish();
