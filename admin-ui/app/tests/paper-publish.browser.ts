/* Publishing a LosOS Office document, in the browser against the real
 * bundle: Publish beside the document's name offers the writer's blog and
 * the forum; the blog gets the document's MDX without its front matter and
 * without the first heading, which becomes the post's title; the forum
 * lists only categories that take topics; a refusal from the box is shown
 * in the dialog. The forum's routes are stubbed with page.route(), which
 * answers its GraphQL API too (graph-bridge.ts). */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { json, paperCloud } from './paper-cloud.ts';
import { yroom } from './yroom.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openPaper, closeRooms } = paperCloud(browser, origin);

// A review comment stays in the document: what goes out has no mark.
const tripDoc = '---\npage:\n  size: A4\n---\n\n# Trip plan\n\nLeave <Comment id="c-a1" text="Too early?" author="Eva">early</Comment> and take water.\n';

console.log('paper publish checks');

await check('a document goes to the blog as MDX under its own heading as title', async () => {
  const room = yroom(tripDoc);
  const { page, context, errors } = await openPaper('Trip.paper', tripDoc, { room });
  const sent: Record<string, string>[] = [];
  await page.route('**/api/forum/articles', async (route) => {
    sent.push(route.request().postDataJSON() as Record<string, string>);
    await json(route, 200, { article: { slug: 'trip-plan' }, url: '/blog/matus/trip-plan' });
  });
  await page.locator('[data-action=publish]').click();
  await page.locator('[data-publish=blog]').click();
  const dialog = page.getByTestId('paper-publish');
  await dialog.waitFor();
  assert.equal(await dialog.locator('[data-field=title]').inputValue(), 'Trip plan');
  await dialog.locator('[data-field=summary]').fill('Where we go');
  await dialog.locator('[data-action=publishNow]').click();
  await page.getByText('Published on your blog', { exact: true }).waitFor();
  assert.equal(sent.length, 1);
  assert.deepEqual(sent[0], { title: 'Trip plan', summary: 'Where we go', body: 'Leave early and take water.\n' });
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('the forum takes a topic in a category that has topics, and a refusal stays in the dialog', async () => {
  const room = yroom(tripDoc);
  const { page, context, errors } = await openPaper('Trip.paper', tripDoc, { room });
  await page.route('**/api/forum/categories', (route) =>
    json(route, 200, [
      { slug: 'lounge', name: 'Lounge', kind: 'channel' },
      { slug: 'general', name: 'General', kind: 'topics' },
      { slug: 'blog-comments', name: 'Blog comments', kind: 'topics' },
    ]),
  );
  let answer = 401;
  const sent: Record<string, string>[] = [];
  await page.route('**/api/forum/topics', async (route) => {
    sent.push(route.request().postDataJSON() as Record<string, string>);
    await json(route, answer, answer === 200 ? { id: 5 } : { error: 'the box\'s connection does not allow writing' });
  });
  await page.locator('[data-action=publish]').click();
  await page.locator('[data-publish=forum]').click();
  const dialog = page.getByTestId('paper-publish');
  const category = dialog.locator('[data-field=category] select, select[data-field=category]');
  await category.waitFor();
  assert.deepEqual(await category.locator('option').allTextContents(), ['General']);
  await dialog.locator('[data-action=publishNow]').click();
  await dialog.getByRole('alert').filter({ hasText: 'your LosOS Login session ended' }).waitFor();
  answer = 409;
  await dialog.locator('[data-action=publishNow]').click();
  await dialog.getByRole('alert').filter({ hasText: 'does not allow writing' }).waitFor();
  answer = 200;
  await dialog.locator('[data-action=publishNow]').click();
  await page.getByText('Posted in the forum', { exact: true }).waitFor();
  assert.equal(sent.length, 3);
  assert.deepEqual(sent[2], { category: 'general', title: 'Trip plan', body: 'Leave early and take water.\n' });
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await browser.close();
await close();
closeRooms();
finish();
