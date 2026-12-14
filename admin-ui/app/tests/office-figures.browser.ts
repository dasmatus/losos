/* Numbered figures and GitHub Flavored Markdown in LosOS Office's editor
 * (src/cloud/office/paper/figures.ts, gfm.ts), in a real browser under
 * the admin page's CSP.
 *
 * What is checked: captions carry their numbers in the document's
 * language and renumber as a figure is added; a reference shows the
 * number it points at, and a missing one is marked; a list of figures
 * lists them; Insert → Numbered figure puts a caption around the table the
 * cursor is in and the file has it; a click on a task's box ticks it in
 * the file; an address typed and followed by a space becomes a link,
 * written bare; and none of it adds a policy violation. The Cloud is
 * stubbed (paper-cloud.ts). */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { paperCloud } from './paper-cloud.ts';
import { caretAfter, roomHas } from './paper-place.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openPaper, closeRooms } = paperCloud(browser, origin);

const page$ = (page: Page) => page.locator('[data-testid=paper-editor] .ProseMirror');
const labels = (page: Page) =>
  page$(page).evaluate((root) => [...root.querySelectorAll('figure .mdx-caption-label, .paper-table-caption .mdx-caption-label')].map((e) => e.textContent ?? ''));

const DOC = `---
lang: sk
---

# Figures

See <Ref to="ports" /> and <Ref to="gone" />.

<Figure caption="Ports" id="ports">
| Port | Service |
| --- | --- |
| 80 | nginx |
</Figure>

<Table caption="Budget">
<Row header><Cell>Item</Cell></Row>
</Table>

| Day | Where |
| --- | --- |
| 1 | Lake |

- [ ] pack the tent

<ListOfFigures kind="table" title="Tables" />

End here.
`;

console.log('office figures checks');

await check('captions are numbered in the language of the document, and references name them', async () => {
  const { page, context, errors, room } = await openPaper('Figures.paper', DOC);
  await page$(page).locator('figure[data-label]').first().waitFor();
  assert.deepEqual(await labels(page), ['Tabuľka 1:', 'Tabuľka 2:']);
  const refs = await page$(page).locator('.mdx-ref').evaluateAll((as) => as.map((a) => [a.getAttribute('data-label'), a.className]));
  assert.deepEqual(refs, [
    ['Tabuľka 1', 'mdx-ref'],
    ['gone', 'mdx-ref is-missing'],
  ]);
  const listed = await page$(page).locator('.paper-lof-list li').allTextContents();
  assert.deepEqual(listed, ['Tabuľka 1: Ports', 'Tabuľka 2: Budget']);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('Insert → Numbered figure captions the table the cursor is in, and the numbers move', async () => {
  const { page, context, errors, room } = await openPaper('Figures.paper', DOC);
  await caretAfter(page, 'Lake');
  await page.getByTestId('paper-insert').click();
  await page.locator('[data-insert="figureBox"]').click();
  await roomHas(room, (t) => /<Figure caption="Caption">\n\| Day \| Where \|/.test(t), 'the table was wrapped in a figure');
  await page.waitForFunction(() => document.querySelectorAll('.paper-lof-list li').length === 3, null, { timeout: 5000 });
  assert.deepEqual(await labels(page), ['Tabuľka 1:', 'Tabuľka 2:', 'Tabuľka 3:']);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a click on a task box ticks it in the file', async () => {
  const { page, context, errors, room } = await openPaper('Figures.paper', DOC);
  const item = page$(page).locator('li.paper-task');
  const box = (await item.boundingBox())!;
  await page.mouse.click(box.x - 10, box.y + box.height / 2);
  await roomHas(room, (t) => t.includes('- [x] pack the tent'), 'the task was ticked');
  assert.equal(await item.getAttribute('data-checked'), 'true');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('an address typed and followed by a space becomes a link, written bare', async () => {
  const { page, context, errors, room } = await openPaper('Figures.paper', DOC);
  await caretAfter(page, 'End here.');
  await page.keyboard.type(' Docs at https://losos.dasmat.us/handbook and more');
  await roomHas(room, (t) => t.includes('End here. Docs at https://losos.dasmat.us/handbook and more'), 'the address was written bare');
  const link = page$(page).locator('a.paper-link');
  assert.equal(await link.getAttribute('data-href'), 'https://losos.dasmat.us/handbook');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await browser.close();
await close();
closeRooms();
finish();
