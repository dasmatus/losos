/* The changed files of a pull request (src/repos/diff/) under the admin
 * page's policy: colours and marked words, the tree, both views, pictures,
 * files with only a new name or mode, comments in the split view, a link to
 * a comment, and a hundred files of which only the near ones are drawn. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { fixtureComment, fixtureManyFiles } from './repos-files-fixtures.ts';
import { FilesPages } from './repos-files-page.ts';
import { fixtureBase, fixtureHead } from './repos-fixtures.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const pages = new FilesPages(browser, origin);

const bed = 'garden/core/src/bed.rs';

await check('the code has its colours, a comment over several lines too, and the changed words are marked', async () => {
  const on = await pages.open();
  const rows = on.file(bed).locator('tr[data-row]');
  await rows.filter({ hasText: 'and never while it rains.' }).locator('.hljs-comment').first().waitFor();
  await rows.filter({ hasText: 'a storm that the forecast names.' }).locator('.hljs-comment').waitFor();
  await rows.filter({ hasText: 'pub struct Bed' }).locator('.hljs-keyword').first().waitFor();
  const marked = rows.filter({ hasText: 'use ' }).locator('[data-word]');
  assert.deepEqual(await marked.allTextContents(), ['std', 'core']);
  const colour = await on.file(bed).locator('.hljs-keyword').first().evaluate((el) => getComputedStyle(el).color);
  assert.notEqual(colour, await on.page.locator('body').evaluate((el) => getComputedStyle(el).color));
  assert.equal(await on.page.getByRole('link', { name: 'Files changed 9' }).count(), 1, 'the tab counts the files');
  await on.shot('unified-light');
  await on.close();
});

await check('the tree finds a file, marks what happened to it and goes to it', async () => {
  const on = await pages.open();
  const tree = on.page.locator('[data-file-tree]');
  await tree.getByRole('button', { name: 'core/src' }).waitFor();
  assert.equal(await tree.locator('[data-tree-file]').count(), 9);
  assert.equal(await tree.locator('[data-status="added"]').count(), 2);
  await tree.getByRole('button', { name: 'today.ts' }).getByText('Added').waitFor({ state: 'attached' });
  await tree.getByRole('button', { name: 'pictures' }).click();
  assert.equal(await tree.locator('[data-tree-file]').count(), 7, 'a folder folds');
  await tree.getByRole('searchbox').fill('water');
  assert.deepEqual(await tree.locator('[data-tree-file]').allTextContents(), ['water.shChanged']);
  await tree.getByRole('searchbox').fill('nowhere');
  await tree.getByText('No file has that name.').waitFor();
  await tree.getByRole('searchbox').fill('today');
  await tree.locator('[data-tree-file]').click();
  await on.page.waitForFunction(() => {
    const top = document.querySelector('[data-file-diff="garden/web/today.ts"]')?.getBoundingClientRect().top ?? -1;
    return top >= 0 && top < 300;
  });
  assert.ok((await tree.boundingBox())!.y >= 0, 'the tree stays in the window');
  await on.close();
});

await check('the split view is kept in the browser, and a line in it takes a comment', async () => {
  const on = await pages.open({ lines: [fixtureComment({}), fixtureComment({ id: 12, side: 'old', line: 32, body: 'This line was enough.' })] });
  await on.page.getByRole('radio', { name: 'Split' }).click();
  await on.file(bed).locator('table[data-diff-view="split"]').waitFor();
  await on.page.reload();
  const file = on.file(bed);
  await file.locator('table[data-diff-view="split"]').waitFor();
  const pair = file.locator('tr[data-split-row]').filter({ hasText: 'use core' });
  assert.equal(await pair.locator('td[data-side="old"]').textContent(), '−use std::time::Duration;');
  assert.equal(await pair.locator('td[data-side="new"]').textContent(), '+use core::time::Duration;');
  await file.locator('[data-thread="11"]').getByText('A storm two days away').waitFor();
  const [old, next] = [await file.locator('[data-thread="12"]').boundingBox(), await file.locator('[data-thread="11"]').boundingBox()];
  assert.ok(old!.x + old!.width <= next!.x, 'a thread on the old line is in the left half');
  await pair.locator('td[data-side="old"]').hover();
  await pair.locator('td[data-side="old"] [data-comment-line]').click();
  await file.locator('[data-composer] textarea').fill('Why core?');
  await file.getByRole('button', { name: 'Add to review' }).click();
  await file.locator('[data-pending]').waitFor();
  await on.shot('split-light');
  await on.page.getByRole('radio', { name: 'Unified' }).click();
  await file.locator('[data-pending]').getByText('Why core?').waitFor();
  await on.page.locator('[data-submit-review]').click();
  await on.page.getByText('Review sent', { exact: true }).first().waitFor();
  const [sent] = on.wrote as { comments: unknown }[];
  assert.deepEqual(sent?.comments, [{ path: bed, side: 'old', line: 3, body: 'Why core?' }]);
  await on.close();
});

await check('a changed picture is shown before and after, an added one alone', async () => {
  const on = await pages.open();
  const changed = on.file('garden/pictures/beds.png');
  await changed.scrollIntoViewIfNeeded();
  await on.page.waitForFunction(() => {
    const pictures = [...document.querySelectorAll<HTMLImageElement>('[data-pictures] img')];
    return pictures.length === 3 && pictures.every((picture) => picture.naturalWidth > 0);
  });
  assert.deepEqual(await changed.locator('figcaption').allTextContents(), ['Before', 'After']);
  assert.equal(await on.file('garden/pictures/shed.png').locator('figcaption').count(), 0, 'one picture alone needs no name');
  assert.equal(await changed.locator('[data-line-counts]').count(), 0, 'a picture has no lines to count');
  assert.deepEqual([...on.pictures].sort(), [
    `${fixtureBase()}/garden/pictures/beds.png`,
    `${fixtureHead()}/garden/pictures/beds.png`,
    `${fixtureHead()}/garden/pictures/shed.png`,
  ]);
  await changed.evaluate((el) => el.scrollIntoView({ block: 'start', behavior: 'instant' }));
  await on.shot('pictures-light');
  await on.close();
});

await check('a new name, a new mode and a binary file are said in words', async () => {
  const on = await pages.open();
  await on.file('garden/web/tomorrow.ts').getByText('The file has a new name. Nothing in it changed.').waitFor();
  await on.file('garden/web/tomorrow.ts').getByText('garden/web/later.ts → garden/web/tomorrow.ts').waitFor();
  await on.file('water.sh').getByText('The file can now be run as a program.').waitFor();
  await on.file('seeds.db').getByText('A binary file changed.').waitFor();
  for (const name of ['garden/web/tomorrow.ts', 'water.sh', 'seeds.db']) assert.equal(await on.file(name).locator('[data-line-counts], table, img').count(), 0);
  await on.file('garden/web/today.ts').evaluate((el) => el.scrollIntoView({ block: 'start', behavior: 'instant' }));
  await on.shot('words-light');
  await on.close();
});

await check('a hundred files: only the near ones are drawn, and the rest as the page scrolls', async () => {
  const on = await pages.open({ files: fixtureManyFiles(102, 64) });
  const undrawn = on.page.locator('[data-undrawn]');
  await on.file('crates/part-000/lib.rs').locator('.hljs-keyword').first().waitFor();
  assert.ok((await undrawn.count()) >= 95, `${await undrawn.count()} files wait`);
  const height = () => on.page.evaluate(() => document.documentElement.scrollHeight);
  const before = await height();
  await on.page.locator('[data-tree-file="crates/part-090/lib.rs"]').click();
  await on.file('crates/part-090/lib.rs').locator('.hljs-keyword').first().waitFor();
  const top = await on.file('crates/part-090/lib.rs').evaluate((el) => el.getBoundingClientRect().top);
  assert.ok(top >= 0 && top < 100, `the file is at the top of the window, not at ${top}`);
  assert.ok((await undrawn.count()) >= 88, 'what lies between is not drawn');
  assert.ok(Math.abs((await height()) - before) < 40, 'the page is as tall as it was');
  await on.close();
});

await check('a link to a comment draws its file, unfolds its thread and goes there', async () => {
  const path = 'crates/part-080/lib.rs';
  const lines = [fixtureComment({ path, line: 60, resolved: true, resolved_by: { login: 'eva' } }), fixtureComment({ id: 12, in_reply_to: 11, path, line: 60, body: 'Then leave it.' })];
  const on = await pages.open({ files: fixtureManyFiles(102, 64), lines, hash: '#comment-12' });
  await on.file(path).getByText('Then leave it.').waitFor();
  await on.page.waitForFunction(() => {
    const top = document.getElementById('comment-12')?.getBoundingClientRect().top ?? -1;
    return top > 0 && top < window.innerHeight;
  });
  await on.close();
});

await check('an open thread far down the page is there to be found', async () => {
  const on = await pages.open({ files: fixtureManyFiles(102, 64), lines: [fixtureComment({ path: 'crates/part-080/lib.rs', line: 60 })] });
  await on.page.locator('[data-thread="11"]').getByText('A storm two days away').waitFor();
  await on.close();
});

await check('a phone gets one column, the tree behind a button and no sideways scroll', async () => {
  const on = await pages.open({ width: 390 });
  await on.page.evaluate(() => localStorage.setItem('losos-repos-diff-view', 'split'));
  await on.page.reload();
  await on.file(bed).locator('table[data-diff-view="unified"]').waitFor();
  const tree = on.page.locator('[data-file-tree]');
  assert.equal(await tree.isVisible(), false);
  await on.page.locator('[data-tree-toggle]').click();
  await on.page.locator('[data-tree-toggle]').scrollIntoViewIfNeeded();
  await on.shot('phone-tree-light');
  await tree.locator('[data-tree-file="water.sh"]').click();
  assert.equal(await tree.isVisible(), false, 'the tree folds after a choice');
  await on.close();
});

await check('dark, and German', async () => {
  const on = await pages.open({ dark: true, locale: 'de-DE', lines: [fixtureComment({})] });
  await on.page.getByRole('radio', { name: 'Untereinander' }).waitFor();
  await on.file(bed).locator('[data-thread="11"]').waitFor();
  await on.shot('unified-dark');
  await on.page.getByRole('radio', { name: 'Nebeneinander' }).click();
  await on.file(bed).evaluate((el) => el.scrollIntoView({ block: 'start', behavior: 'instant' }));
  await on.shot('split-dark');
  await on.close();
});

await browser.close();
await closeServer();
finish();
