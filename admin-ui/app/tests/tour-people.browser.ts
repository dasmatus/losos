/* The member's tour (src/tour/): what someone signed in who does not run
 * the box sees, the first time they sign in here. A welcome, a step for
 * each of Office, Repos, chat, their picture and their own sign-in that
 * the box has and they may open, and where to find the tour again, with
 * nothing about running the box. It is owed per person (`losos-tour:<name>`
 * in localStorage), apart from the owner's, and the menu under their name
 * opens it again. Same box as tour.browser.ts (tour-box.ts).
 */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { neverEmpty, pictureText, stored, titlesOf, tour, tourBox, violations, walk } from './tour-box.ts';
import { EVA, MEMBER } from './tour-fixtures.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openApp, violationsAtLoad } = tourBox(browser, origin);

console.log('admin-ui member tour checks');

const owedTo = (page: Page, name: string) => page.evaluate((key) => window.localStorage.getItem(key), `losos-tour:${name}`);

await check('a member signing in here for the first time gets their own tour, with nothing about running the box', async () => {
  const baseline = await violationsAtLoad('/');
  const { page, context, errors } = await openApp({ tour: 'seen', box: { me: { ...EVA, picture: null }, repos: true, office: true } });
  await tour(page).waitFor({ timeout: 5000 });
  await tour(page).getByText(`1 of ${MEMBER.length}`).waitFor({ timeout: 5000 });
  assert.deepEqual(await titlesOf(page), MEMBER);
  const text = await pictureText(page);
  for (const word of ['Storage', 'Mesh', 'History', 'About', 'Users']) assert.ok(!text.includes(word), `${word} in a member's picture`);
  await tour(page).getByRole('button', { name: 'Done' }).click();
  await tour(page).waitFor({ state: 'detached', timeout: 3000 });
  assert.equal(await owedTo(page, 'eva'), 'seen');
  assert.equal(await stored(page), 'seen', "the owner's mark was touched");
  await page.reload({ waitUntil: 'networkidle' });
  await page.waitForTimeout(500);
  assert.equal(await tour(page).count(), 0, "the member's tour came back after a reload");
  assert.deepEqual(await violations(page), baseline, 'the tour added CSP violations');
  assert.deepEqual(errors, []);
  await context.close();
});

await check("a member on a box with none of the features has the welcome and the way back, and walks it to the last step", async () => {
  const { page, context, errors } = await openApp({ tour: null, box: { me: { ...EVA, standalone: false, shared: [], sections: [] } } });
  await tour(page).waitFor({ timeout: 5000 });
  await walk(page, ['Welcome to this box', 'Find this tour again']);
  await tour(page).getByRole('button', { name: 'Done' }).click();
  await tour(page).waitFor({ state: 'detached', timeout: 3000 });
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a member who has seen their tour is not shown it, and the menu under their name opens it again', async () => {
  const { page, context, errors } = await openApp({ tour: null, box: { me: EVA } });
  await page.evaluate(() => window.localStorage.setItem('losos-tour:eva', 'seen'));
  await page.reload({ waitUntil: 'networkidle' });
  await page.waitForTimeout(500);
  assert.equal(await tour(page).count(), 0, 'the tour opened for a member who had seen it');
  await page.getByTestId('signed-in-avatar').first().click();
  await page.getByTestId('take-tour').click();
  await tour(page).getByRole('heading', { name: 'Welcome to this box' }).waitFor({ timeout: 5000 });
  await tour(page).getByRole('button', { name: 'Skip the tour' }).click();
  await tour(page).waitFor({ state: 'detached', timeout: 3000 });
  assert.equal(await owedTo(page, 'eva'), 'seen');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('the last member step never shows the tour it opens as an empty box', async () => {
  const { page, context } = await openApp({ tour: null, box: { me: { ...EVA, standalone: false, shared: [], sections: [] } }, clock: true });
  await tour(page).waitFor({ timeout: 5000 });
  await tour(page).getByRole('button', { name: 'Next' }).click();
  await tour(page).getByRole('heading', { name: 'Find this tour again', exact: true }).waitFor({ timeout: 3000 });
  await neverEmpty(page, 'again-window', 'Welcome to this box', 'height', 100);
  await context.close();
});

await browser.close();
await closeServer();
finish();
