/* A document's look in LosOS Office's editor (src/cloud/office/paper/
 * setup.ts, layout.ts, use-look.ts), in a real browser under the admin
 * page's CSP.
 *
 * What is checked: a template keeps its title page centred and the rest
 * justified while lines are added on both sides of the first page break
 * and more chapters start pages of their own; a document naming a
 * template in LosOS Cloud takes that template's margins and font, and its
 * own keys win; "New document from template" makes a document beside the
 * template that names it; and none of it adds a policy violation. The
 * Cloud is stubbed (paper-cloud.ts). */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { entry, paperCloud } from './paper-cloud.ts';
import { caretAfter } from './paper-place.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openCloud, openPaper } = paperCloud(browser, origin);

const text$ = (page: Page) => page.locator('[data-testid=paper-editor] .ProseMirror');
const aligns = (page: Page) =>
  text$(page).evaluate((root) => [...root.children].filter((e) => e.tagName === 'P').map((e) => `${e.textContent}:${getComputedStyle(e).textAlign}`));

const stnTemplate = `---
template: stn-01-6910
---

Institute

# Topic

Author

<PageBreak />

## Chapter one

Body one.

<PageBreak />

## Chapter two

Body two.
`;

console.log('office templates checks');

await check('a template keeps its title page and its body apart while it is edited', async () => {
  const { page, context, errors, room } = await openPaper('Thesis.tmplt', stnTemplate);
  try {
    await page.locator('.paper-title-block').first().waitFor();
    assert.deepEqual(await aligns(page), ['Institute:center', 'Author:center', 'Body one.:justify', 'Body two.:justify']);
    await caretAfter(page, 'Author');
    await page.keyboard.press('Enter');
    await page.keyboard.type('Year');
    await caretAfter(page, 'Body one.');
    await page.keyboard.press('Enter');
    await page.keyboard.type('More body.');
    await page.waitForFunction(() => document.querySelectorAll('.paper-title-block').length === 4, null, { timeout: 5000 });
    assert.deepEqual(await aligns(page), ['Institute:center', 'Author:center', 'Year:center', 'Body one.:justify', 'More body.:justify', 'Body two.:justify']);
    const font = await text$(page).evaluate((e) => getComputedStyle(e).fontFamily);
    assert.ok(font.startsWith('"Times New Roman"'), font);
    const pad = await page.locator('[data-testid=paper-page]').evaluate((e) => getComputedStyle(e).paddingRight);
    assert.equal(Math.round(parseFloat(pad)), Math.round((15 / 25.4) * 96));
    assert.deepEqual(await page.evaluate(() => window.__violations), []);
    assert.deepEqual(errors, []);
  } finally {
    await context.close();
    room.close();
  }
});

const lookTemplate = `---
page:
  margins: { top: 30mm, right: 20mm, bottom: 30mm, left: 35mm }
  font: Georgia
  align: justify
---

# Look
`;

await check("a document takes its template's look from LosOS Cloud, its own keys first", async () => {
  const doc = `---\ntemplate: ../Templates/Look.tmplt\npage:\n  align: left\n---\n\n# Report\n\nText.\n`;
  const files = [entry(90, 'Templates/Look.tmplt', 'text/vnd.losos.tmplt')];
  const { page, context, errors, room } = await openPaper('Work/Report.paper', doc, { files, templates: { 90: lookTemplate } });
  try {
    const pageEl = page.locator('[data-testid=paper-page]');
    await page.waitForFunction(() => document.querySelector('[data-testid=paper-page]')?.getAttribute('data-paper-look') === 'true', null, { timeout: 5000 });
    const left = await pageEl.evaluate((e) => getComputedStyle(e).paddingLeft);
    assert.equal(Math.round(parseFloat(left)), Math.round((35 / 25.4) * 96));
    const font = await text$(page).evaluate((e) => getComputedStyle(e).fontFamily);
    assert.ok(font.startsWith('Georgia'), font);
    assert.deepEqual(await aligns(page), ['Text.:left']);
    assert.deepEqual(errors, []);
  } finally {
    await context.close();
    room.close();
  }
});

await check('"New document from template" makes a document that names the template', async () => {
  const template = entry(91, 'Templates/Letter.tmplt', 'text/vnd.losos.tmplt');
  const { page, context, errors, made } = await openCloud('/cloud/office/new?template=91', {
    byId: { 91: template },
    templates: { 91: lookTemplate },
  });
  try {
    await page.waitForFunction(() => location.pathname.startsWith('/cloud/office/5'), null, { timeout: 5000 });
    assert.equal(made.length, 1);
    assert.equal(made[0]!.path, 'Templates/Letter.paperx');
    assert.equal(made[0]!.pack, '1');
    assert.equal(made[0]!.body, '---\ntemplate: "/Templates/Letter.tmplt"\n---\n\n# Look\n');
    assert.deepEqual(errors, []);
  } finally {
    await context.close();
  }
});

await browser.close();
await close();
finish();
