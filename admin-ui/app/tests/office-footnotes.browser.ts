/* Footnotes "pod čiarou" in LosOS Office's editor
 * (src/cloud/office/paper/footnotes.ts) and Export PDF (pdf.ts), in a real
 * browser under the admin page's CSP.
 *
 * What is checked: every citation takes the next number in reading order,
 * as losos-mdx and the PDF number them, so a source cited twice has two
 * numbers and its note lists both; a citation of a note nobody wrote stays
 * text; the notes stand under a short rule; and View → Export PDF sends
 * the text as it stands to the box and saves what comes back as
 * `<name>.pdf`. The Cloud is stubbed (paper-cloud.ts). */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { paperCloud } from './paper-cloud.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openPaper, closeRooms } = paperCloud(browser, origin);

const page$ = (page: Page) => page.locator('[data-testid=paper-editor] .ProseMirror');

const DOC = `# Report

Text one[^a] and two[^b], again[^a]. Nobody wrote[^x].

[^a]: Novák, J. Kniha. 2020.

[^b]: Second source.
`;

console.log('office footnotes checks');

await check('citations are numbered through the document, and each note lists its numbers', async () => {
  const { page, context, errors, room } = await openPaper('Report.paper', DOC);
  await page$(page).locator('.paper-footnote[data-numbers]').first().waitFor();
  const calls = await page$(page)
    .locator('.paper-footnote-ref')
    .evaluateAll((sups) => sups.map((s) => [s.getAttribute('data-number'), getComputedStyle(s, '::after').content]));
  assert.deepEqual(calls, [
    ['1', '"1"'],
    ['2', '"2"'],
    ['3', '"3"'],
  ]);
  // Each number stands raised, by the line's own font: the label it hides
  // has no size, so a raise measured in its own em would be none.
  const raise = await page$(page)
    .locator('.paper-footnote-ref')
    .first()
    .evaluate((sup) => [getComputedStyle(sup).verticalAlign, getComputedStyle(sup).top]);
  assert.deepEqual(raise, ['super', '0px']);
  const notes = await page$(page)
    .locator('.paper-footnote')
    .evaluateAll((divs) => divs.map((d) => getComputedStyle(d, '::after').content));
  assert.deepEqual(notes, ['"1, 3."', '"2."']);
  // The first note stands under a short rule; the next one does not.
  const rules = await page$(page)
    .locator('.paper-footnote')
    .evaluateAll((divs) => divs.map((d) => getComputedStyle(d, '::before').borderTopWidth));
  assert.deepEqual(rules, ['1px', '0px']);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('Export PDF sends the text to the box and saves the PDF', async () => {
  const { page, context, errors, room } = await openPaper('Report.paper', DOC);
  await page$(page).locator('.paper-footnote').first().waitFor();
  let sent = '';
  await page.route('**/cloud/api/office/pdf/**', async (route) => {
    sent = route.request().postData() ?? '';
    await route.fulfill({ status: 200, contentType: 'application/pdf', body: '%PDF-1.7 stub' });
  });
  await page.locator('[data-tab="view"]').click();
  const download = page.waitForEvent('download');
  await page.locator('[data-action="pdf"]').click();
  assert.equal((await download).suggestedFilename(), 'Report.pdf');
  assert.ok(sent.includes('Text one[^a] and two[^b], again[^a].'), sent);
  assert.ok(sent.includes('[^a]: Novák, J. Kniha. 2020.'), sent);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await browser.close();
await close();
closeRooms();
finish();
