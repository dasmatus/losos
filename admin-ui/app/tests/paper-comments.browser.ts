/* LosOS Office comments, in the browser against the real bundle: picking a
 * sentence and pressing Comment in the hover bar asks for the words, posts
 * them with the sentence to the document's chat room and only then marks
 * the sentence with them; the link in chat opens the document at that
 * sentence; a failed post says so and leaves no mark; the pane beside the
 * page lists what was said, and Resolve takes the mark off the file.
 *
 * The box's live-editing room is tests/yroom.ts and the chat route is
 * stubbed with page.route(), as in paper.browser.ts. */

import type { Page } from 'playwright';

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { json, paperCloud } from './paper-cloud.ts';
import { roomHas, select } from './paper-place.ts';
import { yroom } from './yroom.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openPaper, closeRooms } = paperCloud(browser, origin);

enum Sample {
  Trip = '# Trip plan\n\nLeave early and take water.\n\nKept as it was.\n',
}

type Sent = { fileId: number; anchor: string; quote: string; text: string; author: string };

/** Picks `words`, presses Comment and types `said` into the bar's field. */
async function comment(page: Page, words: string, said: string) {
  await select(page, words);
  const selectionBar = page.locator('[data-quick-actions]');
  await selectionBar.getByRole('button', { name: 'Comment' }).click();
  const field = selectionBar.getByRole('textbox');
  await field.fill(said);
  await field.press('Enter');
}

console.log('paper comment checks');

await check('a comment asks for the words, posts them to chat and then marks the sentence', async () => {
  const room = yroom(Sample.Trip);
  const { page, context, errors } = await openPaper('Trip.paper', Sample.Trip, { room });
  const posted: Sent[] = [];
  await page.route('**/api/chat/office-comment', async (route) => {
    posted.push(route.request().postDataJSON() as Sent);
    await json(route, 200, { room: '!office:mattbox.local', eventId: '$comment1', permalink: '/cloud/office/77#comment-c-test' });
  });

  await comment(page, 'as it was.', 'Say why it stays');
  await roomHas(room, (t) => t.includes('>as it was.</Comment>'), 'the comment mark was written into the file');
  assert.equal(posted.length, 1, JSON.stringify(posted));
  const sent = posted[0]!;
  assert.equal(sent.fileId, 77);
  assert.equal(sent.quote, 'as it was.');
  assert.equal(sent.text, 'Say why it stays');
  assert.equal(sent.author, 'Matus');
  assert.match(sent.anchor, /^c-[a-z0-9]+(?:-[a-z0-9]+)*$/, 'the anchor is a plain mark id');
  assert.ok(room.text().includes(`<Comment id="${sent.anchor}" text="Say why it stays" author="Matus"`), room.text());
  assert.match(room.text(), /author="Matus" date="\d{4}-\d\d-\d\d">/, 'the mark carries the day, as the parser reads it back');
  const pane = page.getByTestId('paper-comments');
  await pane.getByText('Say why it stays').waitFor();
  await pane.getByText('“as it was.”').waitFor();

  // Following the event's link reopens the file at that sentence.
  await page.goto(`${origin}/cloud/office/77#comment-${sent.anchor}`);
  await page.locator('[data-testid=paper-editor][data-ready]').waitFor();
  await page.locator('[data-testid=office-saved][data-connection=live]').waitFor();
  const highlight = page.locator('.paper-comment-target');
  await highlight.waitFor();
  assert.equal(await highlight.first().textContent(), 'as it was.', 'the linked sentence is highlighted');
  assert.equal(await page.evaluate(() => getSelection()?.toString()), 'as it was.');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('Resolve takes the comment off the file and out of the pane', async () => {
  const doc = '# Trip plan\n\nLeave <Comment id="c-a1" text="Too early?" author="Eva">early</Comment> and take water.\n';
  const room = yroom(doc);
  const { page, context, errors } = await openPaper('Trip.paper', doc, { room });
  const pane = page.getByTestId('paper-comments');
  await pane.getByText('Too early?').waitFor();
  await pane.getByRole('button', { name: 'Resolve' }).click();
  await roomHas(room, (t) => t.includes('Leave early and take water.') && !t.includes('<Comment'), 'the mark is gone from the file');
  await pane.waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a failed comment post says so and leaves no mark', async () => {
  const room = yroom(Sample.Trip);
  const { page, context, errors } = await openPaper('Trip.paper', Sample.Trip, { room });
  let calls = 0;
  await page.route('**/api/chat/office-comment', async (route) => {
    calls += 1;
    await json(route, 500, { error: 'chat is off' });
  });

  await comment(page, 'as it was.', 'Say why');
  await page.locator('[role=alert]').filter({ hasText: 'could not be posted' }).waitFor();
  assert.equal(calls, 1);
  await new Promise((r) => setTimeout(r, 100));
  assert.equal(room.text().includes('<Comment'), false, 'a failed post left no mark in the file');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await browser.close();
await close();
closeRooms();
finish();
