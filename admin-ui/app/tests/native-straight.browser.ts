/* The LosOS app started again once a box was opened: it goes straight there,
 * and asks only when the box cannot be opened. src-tauri/src/desk.rs says
 * when there is a box to go straight to. */

import assert from './assert.ts';
import { runner } from './harness.ts';
import { Shown, boxList, calls, open, shoot, shut, typeAddress, violations, waitForCommand } from './native-page.ts';

const { check, finish } = runner();

type Start = Parameters<typeof open>;
const start = (probe: Start[4], boxes: Start[5] = 'last', locale = 'en-GB', scheme: Start[3] = 'light') =>
  open('windows', false, locale, scheme, probe, boxes);
const opened = async (page: Awaited<ReturnType<typeof open>>) => (await calls(page)).filter((call) => call.command === 'open_box');

await check('the box opened last opens with no question', async () => {
  const page = await start('known');
  await waitForCommand(page, 'open_box');
  assert.deepEqual((await opened(page)).map((call) => call.args), [{ url: 'https://homebox.local', accepted: null }]);
  assert.equal((await calls(page)).filter((call) => call.command === 'probe').length, 1, 'asked once');
  assert.equal(await page.getByRole('button', { name: 'Go there' }).count(), 0);
  assert.deepEqual(await violations(page), []);
  await page.context().close();
});

await check('a start installs no losos', async () => {
  const page = await start('known', 'last-losos');
  await waitForCommand(page, 'open_box');
  assert.ok(!(await calls(page)).some((call) => call.command === 'losos_install'));
  await page.context().close();
});

await check('with a box chosen anew, nothing opens by itself', async () => {
  const page = await start('known', 'some');
  await page.getByRole('heading', { name: 'Take me to my box, homebox' }).waitFor();
  await boxList(page);
  assert.ok(!(await calls(page)).some((call) => call.command === 'probe'));
  await page.context().close();
});

for (const [size, viewport] of Object.entries({ desktop: { width: 1280, height: 800 }, phone: { width: 390, height: 844 }, small: { width: 320, height: 568 } })) {
  for (const scheme of ['light', 'dark'] as const) {
    await check(`${size}, ${scheme}: a box slow to answer can be left for another`, async () => {
      const page = await start('waiting', 'last', 'en-GB', scheme);
      await page.setViewportSize(viewport);
      await page.getByRole('heading', { name: 'Signing in to homebox' }).waitFor();
      await shoot(page, `${size}-${scheme}-straight`);
      assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'fits');
      await typeAddress(page, 'mattbox.local');
      assert.deepEqual(await opened(page), []);
      assert.deepEqual(await violations(page), []);
      await page.context().close();
    });
  }
}

await check('a silent box is named, and the others are offered', async () => {
  const page = await start('silent');
  await page.getByRole('heading', { name: 'homebox does not answer' }).waitFor();
  await page.getByRole('button', { name: 'Look for others' }).click();
  await page.getByRole('heading', { name: 'Take me to my box, homebox' }).waitFor();
  assert.deepEqual(await opened(page), []);
  await page.context().close();
});

await check('a changed certificate opens nothing', async () => {
  const page = await start('changed');
  await page.getByText('The certificate has changed. Check it before connecting.').waitFor();
  assert.deepEqual(await opened(page), []);
  await page.context().close();
});

await check('a certificate never accepted is shown first', async () => {
  const page = await start('self-signed');
  await page.getByRole('button', { name: 'Yes, the same' }).click();
  await waitForCommand(page, 'open_box');
  assert.equal((await opened(page))[0]?.args.accepted, Shown.Pin);
  await page.context().close();
});

for (const [locale, words] of [['sk-SK', 'Prihlasujem sa do homebox'], ['de-DE', 'Ich melde dich bei homebox an']] as const) {
  await check(`it speaks ${locale}`, async () => {
    const page = await start('waiting', 'last', locale);
    await page.getByRole('heading', { name: words }).waitFor();
    await page.context().close();
  });
}

await shut();
finish();
