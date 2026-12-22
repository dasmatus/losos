/* Store: skills an assistant can carry, and the repositories they come
 * from; and the document templates. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { openStore, rowOf } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

await check('every repository\'s skills are one table', async () => {
  const { page, clean } = await openStore(ground, { view: 'skills' });
  for (const [name, source] of [['code-review', 'backnotprop/pstack'], ['typescript-errors', 'mattpocock/skills']] as const) {
    await rowOf(page, name).waitFor();
    assert.match(await rowOf(page, name).innerText(), new RegExp(source));
  }
  assert.equal(await page.getByRole('checkbox').count(), 0, 'nothing to tick before Install');
  await clean();
});

await check('a skill is installed to an assistant and removed', async () => {
  const { page, sent, clean } = await openStore(ground, { view: 'skills' });
  await rowOf(page, 'brand-guidelines').getByTestId('store-install').click();
  const place = page.getByTestId('store-install-place');
  assert.deepEqual(await place.locator('option').allInnerTexts(), ['Loso', 'Helper'], 'one assistant at a time');
  await page.getByTestId('store-install-confirm').click();
  await rowOf(page, 'brand-guidelines').getByTestId('store-remove').click();
  await rowOf(page, 'brand-guidelines').getByTestId('store-remove').waitFor({ state: 'detached' });
  assert.equal(sent[0]?.assistantSlug, 'loso');
  await clean();
});

await check('a repository is checked, added, kept and taken away', async () => {
  const { page, hits, clean } = await openStore(ground, { view: 'skills' });
  await page.getByTestId('store-skills-add').click();
  const field = page.getByTestId('store-skills-repo');
  const hint = page.locator('[data-slot="hint-popup"]');
  await field.click();
  assert.equal(await hint.count(), 0, 'a hint covers the dialog it opened in');
  await page.keyboard.press('Shift+Tab');
  await page.keyboard.press('Tab');
  await hint.waitFor();
  await field.fill('not-a-repository');
  await page.getByTestId('store-skills-repo-add').click();
  assert.equal(await field.getAttribute('aria-invalid'), 'true');
  await field.fill('https://github.com/octo/skills');
  await page.getByTestId('store-skills-repo-add').click();
  await rowOf(page, 'house-style').waitFor();
  assert.ok(hits.includes('GET /api/store/skills?sources=octo%2Fskills'), 'the box reads it');

  await page.reload({ waitUntil: 'networkidle' });
  await rowOf(page, 'house-style').waitFor();
  await page.getByTestId('store-skills-add').click();
  await page.getByTestId('store-skills-added').getByRole('button').click();
  await rowOf(page, 'house-style').waitFor({ state: 'detached' });
  await clean();
});

await check('templates are in folds by kind, and an installed one opens its folder', async () => {
  const { page, sent, clean } = await openStore(ground, { view: 'templates' });
  await rowOf(page, 'Letter, DIN 5008 form A').getByTestId('store-install').click();
  const open = rowOf(page, 'Letter, DIN 5008 form A').getByTestId('store-template-open');
  await open.waitFor();
  assert.equal(await open.getAttribute('href'), '/cloud/files/Templates/Deutschland');
  assert.equal(sent[0]?.itemId, 'template:losos:din-5008-a');
  await page.locator('[data-testid="store-templates-company"] [data-slot="accordion-trigger"]').click();
  await rowOf(page, 'Invoice').waitFor();
  await clean();
});

await browser.close();
await close();
finish();
