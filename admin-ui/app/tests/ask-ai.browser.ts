/* Ask AI answers from the box alone (components/ask-ai.tsx).
 *
 * What is checked: while the box's model reasons first the dialog says it
 * is thinking it through, then draws the answer and says it came from the
 * box; an answer the box cut because it began to repeat itself says so; no
 * page asks for the in-browser model's files any more, and a copy an older
 * version left in Cache Storage is deleted; with the box's model not
 * answering, the bar over a selection offers no Ask AI at all.
 *
 *   bun tests/ask-ai.browser.ts
 */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { openDoc, pickLast, type } from './office-page.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

enum Answer {
  Text = 'The tomatoes are watered every morning.',
}

await check('the box thinks first, then answers, and says it was the box', async () => {
  const answers = [
    { id: 'a1', state: 'running', answer: '', cut: false, thinking: true },
    { id: 'a1', state: 'running', answer: '', cut: false, thinking: true },
    { id: 'a1', state: 'done', answer: Answer.Text, cut: false, repeated: true },
  ];
  const { page, context, asked } = await openDoc(browser, origin, { assistant: true, answers });
  const models: string[] = [];
  page.on('request', (req) => {
    if (new URL(req.url()).pathname.startsWith('/ai-model/')) models.push(req.url());
  });
  await type(page, 'Note: water tomatoes each morning');
  await pickLast(page, 'water tomatoes each morning'.length);
  await page.locator('[data-slot=quick-actions] [data-action="quick-ask-ai"]').click();
  const dialog = page.locator('[data-slot=ask-ai]');
  await dialog.getByRole('button', { name: 'Summarise' }).click();
  await dialog.getByText('Thinking it through…').waitFor();
  await dialog.locator('[data-slot=ai-answer]', { hasText: Answer.Text }).waitFor();
  await dialog.locator('[data-slot=ai-repeated]').waitFor();
  assert.equal(await dialog.locator('[data-slot=ai-answered-on]').textContent(), 'Answered on the box');
  assert.equal(await dialog.getByText('Answered on this device').count(), 0);
  assert.equal(asked.length, 1);
  assert.deepEqual(models, []);
  await context.close();
});

await check('the pages of the handbook it read are linked under the answer', async () => {
  const pages = [
    { title: 'Backup and erase › Restoring', href: '/handbook/manual/backup-and-erase/#restoring' },
    { title: 'Elsewhere', href: 'https://example.com/' },
  ];
  const answers = [
    { id: 'a1', state: 'running', answer: 'Open', cut: false, pages },
    { id: 'a1', state: 'done', answer: Answer.Text, cut: false, pages },
  ];
  const { page, context } = await openDoc(browser, origin, { assistant: true, answers });
  await type(page, 'How do I restore a backup?');
  await pickLast(page, 6);
  await page.locator('[data-slot=quick-actions] [data-action="quick-ask-ai"]').click();
  const dialog = page.locator('[data-slot=ask-ai]');
  await dialog.getByRole('button', { name: 'Summarise' }).click();
  await dialog.locator('[data-slot=ai-answer]', { hasText: Answer.Text }).waitFor();
  const links = dialog.locator('[data-slot=ai-handbook] a');
  assert.equal(await links.count(), 1);
  assert.equal(await links.textContent(), pages[0]!.title);
  assert.equal(await links.getAttribute('href'), pages[0]!.href);
  assert.equal(await links.getAttribute('target'), '_blank');
  await context.close();
});

await check('a copy of the old in-browser model is deleted', async () => {
  const context = await browser.newContext();
  const page = await context.newPage();
  await page.goto(`${origin}/cloud/files`);
  await page.evaluate(async () => {
    const store = await caches.open('losos-ai-model-v1');
    await store.put('/ai-model/model.onnx', new Response('weights'));
  });
  await page.reload();
  await page.waitForFunction(async () => !(await caches.has('losos-ai-model-v1')));
  await context.close();
});

await check('with the box not answering there is no Ask AI', async () => {
  const { page, context } = await openDoc(browser, origin, { assistant: true, ready: false });
  await type(page, 'nothing to ask');
  await pickLast(page, 4);
  await page.locator('[data-slot=quick-actions]').waitFor();
  assert.equal(await page.locator('[data-action="quick-ask-ai"]').count(), 0);
  await context.close();
});

await browser.close();
await closeServer();
finish();
