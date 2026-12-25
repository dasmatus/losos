/* The first-run tour (src/tour/): a step per thing the box does, in a
 * dialog, each a looping picture drawn as SVG from a frame number, over one
 * sentence. The owner's tour has six steps on every box, and one more for
 * each feature the box reports (src/tour/features.ts): Office, Repos,
 * lending memory to AI models, a name to be paid at, chat, Build with AI,
 * profiles and people, fourteen in all. The member's tour, for someone
 * who does not run the box, is checked in tour-people.browser.ts.
 *
 * What is checked: it opens over the app when this browser has it pending
 * (the wizard's Finish sets that; wizard.browser.ts follows that path), the
 * buttons, the dots and the arrow keys move between steps, Skip, Escape and
 * Done close it and it stays closed on a reload, the About pane opens it
 * again, the picture moves and holds still under prefers-reduced-motion, and
 * none of it trips the appliance's Content-Security-Policy. The scenes are
 * SVG presentation attributes and Tailwind classes only, so a style
 * attribute slipping in would show up here as a violation. (Sonner's refused
 * copy of its stylesheet is logged at every load, tour or not; what counts is
 * that the tour adds nothing to it.)
 *
 * Same arrangement as the other files: the real dist/ bundle, the API
 * stubbed with page.route() (tour-box.ts).
 */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { neverEmpty, picture, pictureText, stored, titlesOf, tour, tourBox, violations, walk, type AppBox } from './tour-box.ts';
import { ALL, DOMAINS, FULL, ME, STOCK, option, options } from './tour-fixtures.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openApp, violationsAtLoad } = tourBox(browser, origin);

console.log('admin-ui tour checks');

await check('a pending tour opens over the app at step 1, and a box with no extra features has the six steps', async () => {
  const baseline = await violationsAtLoad('/');
  const { page, context, errors } = await openApp();
  await tour(page).waitFor({ timeout: 5000 });
  await walk(page, STOCK);
  // The last step has Done and no Skip.
  assert.ok(await tour(page).getByRole('button', { name: 'Done' }).isVisible(), 'no Done on the last step');
  assert.equal(await tour(page).getByRole('button', { name: 'Skip the tour' }).count(), 0, 'Skip on the last step');
  await tour(page).getByRole('button', { name: 'Done' }).click();
  await tour(page).waitFor({ state: 'detached', timeout: 3000 });
  assert.equal(await stored(page), 'seen');
  assert.deepEqual(await violations(page), baseline, 'the tour added CSP violations');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a box with every feature has fourteen steps, in the sidebar\'s order', async () => {
  const baseline = await violationsAtLoad('/');
  const { page, context, errors } = await openApp({ box: FULL });
  await tour(page).waitFor({ timeout: 5000 });
  await tour(page).getByText('1 of 14').waitFor({ timeout: 5000 });
  await walk(page, ALL);
  await tour(page).getByRole('button', { name: 'Done' }).click();
  await tour(page).waitFor({ state: 'detached', timeout: 3000 });
  assert.deepEqual(await violations(page), baseline, 'the tour added CSP violations');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('Next holds the focus, so Enter walks the tour', async () => {
  const { page, context } = await openApp();
  await tour(page).waitFor({ timeout: 5000 });
  await page.waitForTimeout(200);
  assert.equal(await page.evaluate(() => document.activeElement?.textContent), 'Next');
  await page.keyboard.press('Enter');
  await tour(page).getByRole('heading', { name: 'Add more apps' }).waitFor({ timeout: 3000 });
  await context.close();
});

await check('each step is there only when the box reports its feature', async () => {
  const cases: [string[], AppBox][] = [
    [['Write together'], { options: options(option('office.enable', true)) }],
    [['Write together'], { me: ME, office: true }],
    [['Keep your code in Repos'], { repos: true }],
    [['Lend memory to AI models'], { options: options(option('inference.lend.enable', false)) }],
    [["Get paid at this box's name"], { domains: DOMAINS }],
    [['Chat and calls'], { me: { ...ME, shared: ['chat'] } }],
    [['Describe a widget, get a widget'], { options: options(option('builder.enable', true)) }],
    [['Put a face to your name', 'Bring your people'], { me: { ...ME, standalone: true, picture: '/api/profiles/matus/picture?v=1' } }],
    [['Put a face to your name', 'Bring your people'], { me: { ...ME, standalone: true, picture: null } }],
  ];
  for (const [added, box] of cases) {
    const title = added.join(', ');
    const { page, context, errors } = await openApp({ box });
    await tour(page).waitFor({ timeout: 5000 });
    await tour(page).getByText(`1 of ${STOCK.length + added.length}`).waitFor({ timeout: 5000 });
    const titles = await titlesOf(page);
    assert.deepEqual(titles, ALL.filter((t) => STOCK.includes(t) || added.includes(t)), `${title}: ${titles.join(' | ')}`);
    assert.equal(/Chat/.test(await pictureText(page)), title === 'Chat and calls', `${title}: Chat in the picture's sidebar`);
    assert.deepEqual(errors, []);
    await context.close();
  }
});

await check('a feature the box has but has not turned on, or this person cannot open, is not a step', async () => {
  const cases: [string, AppBox][] = [
    ['Office off', { options: options(option('office.enable', false)) }],
    ['Build with AI off', { options: options(option('builder.enable', false)) }],
    ['no options document', { options: { available: false } }],
    ['no names on the edge', { domains: { ...DOMAINS, names: [] } }],
    ['an edge without wallets', { domains: { ...DOMAINS, names: undefined } }],
    ['no official edge', { domains: { available: false, reason: 'noOfficialEdge' } }],
    ['no shared apps', { me: { ...ME, shared: [] } }],
    ['the spare key has no Your account', { me: { ...ME, name: null, displayName: null, spareKey: true, picture: null } }],
    ['a box whose sign-in runs elsewhere has no Your account', { me: { ...ME, standalone: false, picture: null } }],
  ];
  for (const [name, box] of cases) {
    const { page, context } = await openApp({ box });
    await tour(page).waitFor({ timeout: 5000 });
    await page.waitForTimeout(400);
    assert.ok(await tour(page).getByText(`1 of ${STOCK.length}`).isVisible(), `${name}: not 1 of ${STOCK.length}`);
    await context.close();
  }
});

await check('an answer that comes late adds its step without moving the owner', async () => {
  const { page, context } = await openApp({ box: { options: options(option('office.enable', true)) }, optionsDelay: 2500 });
  await tour(page).waitFor({ timeout: 5000 });
  await tour(page).getByRole('button', { name: 'Go to step 3', exact: true }).click();
  await tour(page).getByRole('heading', { name: 'See where the space goes' }).waitFor({ timeout: 3000 });
  await tour(page).getByText('3 of 6').waitFor({ timeout: 1000 });
  // Office answers: its step goes in before this one, and this one stays on screen.
  await tour(page).getByText('4 of 7').waitFor({ timeout: 5000 });
  assert.ok(await tour(page).getByRole('heading', { name: 'See where the space goes' }).isVisible());
  await tour(page).getByRole('button', { name: 'Back' }).click();
  await tour(page).getByRole('heading', { name: 'Write together' }).waitFor({ timeout: 3000 });
  await context.close();
});

await check('the tour is wider than the other dialogs, and still fits a phone', async () => {
  for (const [width, expected] of [[1280, 736], [390, 358]] as const) {
    const { page, context } = await openApp();
    await page.setViewportSize({ width, height: 900 });
    await tour(page).waitFor({ timeout: 5000 });
    const wide = await page.locator('dialog[open]').evaluate((el: HTMLElement) => el.offsetWidth); // not scaled as it opens
    assert.ok(Math.abs(wide - expected) <= 2, `at ${width} px the tour is ${wide} px wide, not ${expected}`);
    await context.close();
  }
});

await check('Back, the step dots and the arrow keys move between steps', async () => {
  const { page, context } = await openApp();
  await tour(page).waitFor({ timeout: 5000 });
  await tour(page).getByRole('button', { name: 'Go to step 4', exact: true }).click();
  await tour(page).getByRole('heading', { name: 'Lend it while you sleep' }).waitFor();
  assert.equal(await tour(page).getByRole('button', { name: 'Go to step 4', exact: true }).getAttribute('aria-current'), 'step');
  await tour(page).getByRole('button', { name: 'Back' }).click();
  await tour(page).getByRole('heading', { name: 'See where the space goes' }).waitFor();
  await page.keyboard.press('ArrowRight');
  await tour(page).getByRole('heading', { name: 'Lend it while you sleep' }).waitFor();
  await page.keyboard.press('ArrowLeft');
  await page.keyboard.press('ArrowLeft');
  await tour(page).getByRole('heading', { name: 'Add more apps' }).waitFor();
  // Step 1 has no Back.
  await tour(page).getByRole('button', { name: 'Go to step 1', exact: true }).click();
  assert.equal(await tour(page).getByRole('button', { name: 'Back' }).count(), 0, 'Back on step 1');
  await context.close();
});

await check('Skip closes the tour and a reload does not bring it back', async () => {
  const { page, context } = await openApp();
  await tour(page).waitFor({ timeout: 5000 });
  await tour(page).getByRole('button', { name: 'Skip the tour' }).click();
  await tour(page).waitFor({ state: 'detached', timeout: 3000 });
  assert.equal(await stored(page), 'seen');
  await page.reload({ waitUntil: 'networkidle' });
  await page.waitForTimeout(500);
  assert.equal(await tour(page).count(), 0, 'the tour came back after a reload');
  await context.close();
});

await check('Escape closes the tour the same way', async () => {
  const { page, context } = await openApp();
  await tour(page).waitFor({ timeout: 5000 });
  await page.keyboard.press('Escape');
  await tour(page).waitFor({ state: 'detached', timeout: 3000 });
  assert.equal(await stored(page), 'seen');
  await context.close();
});

await check('a box whose owner has seen the tour does not open it, and About opens it again', async () => {
  const { page, context, errors } = await openApp({ path: '/settings/about', tour: 'seen' });
  await page.waitForTimeout(500);
  assert.equal(await tour(page).count(), 0, 'the tour opened for an owner who had seen it');
  const atLoad = (await violations(page)).length;
  await page.getByRole('button', { name: 'Take the tour' }).click();
  await tour(page).getByRole('heading', { name: 'Your apps, on your box' }).waitFor({ timeout: 5000 });
  await tour(page).getByRole('button', { name: 'Skip the tour' }).click();
  await tour(page).waitFor({ state: 'detached', timeout: 3000 });
  const after = await violations(page);
  assert.equal(after.length, atLoad, `the tour added CSP violations: ${after.slice(atLoad).join(', ')}`);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('the picture moves, and holds still under prefers-reduced-motion', async () => {
  const moving = await openApp();
  await tour(moving.page).waitFor({ timeout: 5000 });
  const a = await picture(moving.page);
  await moving.page.waitForTimeout(600);
  assert.notEqual(await picture(moving.page), a, 'the scene did not move');
  await moving.context.close();

  const still = await openApp({ reducedMotion: 'reduce' });
  await tour(still.page).waitFor({ timeout: 5000 });
  const b = await picture(still.page);
  await still.page.waitForTimeout(600);
  assert.equal(await picture(still.page), b, 'the scene moved under reduced motion');
  await still.context.close();
});

await check('the Overview step never shows the Files window as an empty box, growing or folding back', async () => {
  const { page, context } = await openApp({ clock: true });
  await tour(page).waitFor({ timeout: 5000 });
  await neverEmpty(page, 'files-window', 'Files', 'width', 200);
  await context.close();
});

await check('the last step never shows the tour it opens as an empty box', async () => {
  const { page, context } = await openApp({ clock: true });
  await tour(page).waitFor({ timeout: 5000 });
  for (let i = 1; i < STOCK.length; i++) await tour(page).getByRole('button', { name: 'Next' }).click();
  await tour(page).getByRole('heading', { name: STOCK[STOCK.length - 1], exact: true }).waitFor({ timeout: 3000 });
  await neverEmpty(page, 'tour-window', 'Your apps, on your box', 'height', 100);
  await context.close();
});

await check('the tour follows the language on screen', async () => {
  const { page, context } = await openApp({ locale: 'sk-SK' });
  await tour(page).waitFor({ timeout: 5000 });
  const text = await tour(page).innerText();
  assert.ok(/1 z 6/.test(text), `the count is not in Slovak:\n${text}`);
  assert.ok(!/Your apps, on your box/.test(text), `the title stayed in English:\n${text}`);
  await context.close();
});

await browser.close();
await closeServer();
finish();
