/* The LosOS app's frontend (src/native, bundled to dist-native/ by
 * scripts/build-native.ts) in Chromium, with Tauri's `window.__TAURI__`
 * replaced by a fake that answers the app's commands the way
 * src-tauri/src/lib.rs does. The page runs under the app's own
 * CSP (tauri.conf.json), so an inline style or an injected <style> fails
 * here first.
 *
 * Checks: a typed address with a public certificate opens with accepted
 * null; a self-signed box asks for its fingerprint before the web UI
 * loads, "They match" opens with that certificate; a changed certificate
 * shows the error and opens nothing; found and saved boxes go through
 * probe before open_box; Connect renders in en, sk and de.
 *
 * LOSOS_SHOTS=<dir> also writes a screenshot of each screen there. */

import assert from './assert.ts';
import { runner } from './harness.ts';
import { calls, open, shoot, Shown, shut, violations, waitForCommand } from './native-page.ts';

const { check, finish } = runner();

const KNOWN_COMMANDS = ['hosts', 'discover', 'probe', 'open_box', 'set_title', 'set_glass', 'desk', 'losos_state'];

for (const platform of ['macos', 'windows']) {
  await check(`${platform}: a typed address with a public certificate opens with accepted null`, async () => {
    const page = await open(platform, false, 'en-GB', 'light', 'public');
    await page.getByRole('button', { name: /mattbox\.local/ }).waitFor();
    await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
    await page.getByRole('button', { name: 'Continue' }).click();
    await waitForCommand(page, 'open_box');
    const made = await calls(page);
    const probeAt = made.findIndex((c) => c.command === 'probe');
    const openAt = made.findIndex((c) => c.command === 'open_box');
    assert.ok(probeAt >= 0, 'probe ran first');
    assert.ok(openAt > probeAt, 'probe before open_box');
    assert.equal(made[probeAt]?.args.url, 'mattbox.local');
    assert.deepEqual(made[openAt]?.args, { url: Shown.Box, accepted: null }, 'open_box called with accepted null');
    assert.equal(await page.getByText('Check the certificate').count(), 0, 'no certificate step');
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a self-signed box shows its fingerprint before the web UI loads`, async () => {
    const page = await open(platform, false);
    await page.getByRole('button', { name: /mattbox\.local/ }).waitFor();
    await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
    await shoot(page, `${platform}-connect`);
    await page.getByRole('button', { name: 'Continue' }).click();
    await page.getByText('Check the certificate').waitFor();
    await page.getByText('A1B2 C3D4 E5F6').waitFor();
    assert.ok(!(await calls(page)).some((c) => c.command === 'open_box'), 'no web UI before the fingerprint is confirmed');
    await shoot(page, `${platform}-certificate`);
    await page.getByRole('button', { name: 'They match' }).click();
    await waitForCommand(page, 'open_box');
    const made = await calls(page);
    const opened = made.find((c) => c.command === 'open_box');
    assert.equal(opened?.args.url, Shown.Box, 'the box URL loads in this window');
    assert.equal(opened?.args.accepted, Shown.Pin, 'open_box called with that certificate');
    assert.ok(!made.some((c) => !KNOWN_COMMANDS.includes(c.command)), 'no other commands');
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a changed certificate shows the error and opens nothing`, async () => {
    const page = await open(platform, false, 'en-GB', 'light', 'changed');
    await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
    await page.getByRole('button', { name: 'Continue' }).click();
    await page.getByText('The certificate has changed. Check it before connecting.').waitFor();
    const made = await calls(page);
    assert.ok(made.some((c) => c.command === 'probe'), 'probe ran');
    assert.ok(!made.some((c) => c.command === 'open_box'), 'no open_box on a changed certificate');
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a box found on the network still needs its certificate confirmed before the web UI`, async () => {
    const page = await open(platform, false);
    await page.getByRole('button', { name: /officebox\.local/ }).click();
    await page.getByText('Check the certificate').waitFor();
    const made = await calls(page);
    const probeAt = made.findIndex((c) => c.command === 'probe' && c.args.url === 'https://officebox.local');
    assert.ok(made.some((c) => c.command === 'discover'), 'the Connect screen looks on the network');
    assert.ok(probeAt >= 0, 'a found box goes through probe');
    assert.equal(made.find((c) => c.command === 'probe')?.args.url, 'https://officebox.local');
    assert.ok(!made.some((c) => c.command === 'open_box'), 'being found trusts nothing');
    await page.getByRole('button', { name: 'They match' }).click();
    await waitForCommand(page, 'open_box');
    const after = await calls(page);
    const openAt = after.findIndex((c) => c.command === 'open_box');
    assert.ok(openAt > probeAt, 'probe before open_box');
    assert.equal(after[openAt]?.args.url, 'https://officebox.local');
    assert.equal(after[openAt]?.args.accepted, Shown.Pin);
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  await check(`${platform}: a saved box tap goes through probe`, async () => {
    const page = await open(platform, false, 'en-GB', 'light', 'public');
    await page.getByRole('button', { name: /homebox\.local/ }).waitFor();
    await page.getByRole('button', { name: /homebox\.local/ }).click();
    await waitForCommand(page, 'open_box');
    const made = await calls(page);
    const probeAt = made.findIndex((c) => c.command === 'probe' && c.args.url === 'https://homebox.local');
    const openAt = made.findIndex((c) => c.command === 'open_box');
    assert.ok(probeAt >= 0, 'a saved box tap goes through probe');
    assert.ok(openAt > probeAt, 'probe before open_box');
    assert.equal(made[openAt]?.args.url, 'https://homebox.local');
    assert.deepEqual(await violations(page), []);
    await page.context().close();
  });

  for (const [locale, nearby] of [['en-GB', 'On this network'], ['sk', 'V tejto sieti'], ['de', 'In diesem Netzwerk']]) {
    await check(`${platform}: the Connect screen lists saved and found boxes in ${locale}`, async () => {
      const page = await open(platform, false, locale);
      await page.getByText(nearby, { exact: true }).waitFor();
      await page.getByText('officebox.local').waitFor();
      await page.getByText('homebox.local').waitFor();
      await page.waitForTimeout(800); // let the SPA set's rise-in settle before the picture
      await shoot(page, `${platform}-connect-${locale.slice(0, 2)}`);
      await page.context().close();
    });
  }
}

await check('macos: primary buttons are tinted, not white on white', async () => {
  const page = await open('macos', false);
  await page.getByRole('textbox', { name: 'Box address' }).fill('mattbox.local');
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByText('Check the certificate').waitFor();
  const reading = await page.getByRole('button', { name: 'They match' }).evaluate((button) => {
    const tint = button.querySelector('[data-slot="liquid-glass-tint"]') ?? button;
    const tintStyle = getComputedStyle(tint);
    return {
      background: tintStyle.backgroundColor,
      color: getComputedStyle(button).color,
    };
  });
  const transparent = reading.background === 'transparent' || reading.background === 'rgba(0, 0, 0, 0)';
  const white = reading.background === 'rgb(255, 255, 255)' || reading.background === 'rgba(255, 255, 255, 1)';
  assert.ok(!transparent, `background is transparent: ${reading.background}`);
  assert.ok(!white, `background is white: ${reading.background}`);
  assert.ok(reading.color !== reading.background, `label colour equals background: ${reading.color}`);
  await page.context().close();
});

await shut();
finish();
