/* A commit's own page (src/repos/commit/): reached from any part of its row,
 * what it changed, the files at it, and taking the branch back to it. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { CommitsPage, fixtureIds, type Garden } from './repos-commits-page.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { newest, merge, first, made } = fixtureIds();
const open = (at: string, garden?: Garden) => CommitsPage.open(browser, origin, at, garden);

await check('every part of a row opens the commit, and Back returns to the list', async () => {
  const on = await open('commits');
  const row = on.page.locator('[data-commits] tbody tr').filter({ hasText: 'Water before the storm' });
  await row.waitFor();
  assert.equal(await on.page.locator('[data-commits] td[title]').count(), 0, 'no tooltip lies over the rows');
  await on.shot('list');
  for (const cell of [0, 1, 2, 3]) {
    const box = (await row.locator('td').nth(cell).boundingBox())!;
    await on.page.mouse.click(box.x + box.width - 6, box.y + box.height / 2);
    await on.page.locator(`[data-commit="${merge}"]`).waitFor();
    await on.page.goBack();
    await row.waitFor();
  }
  await row.getByRole('link').focus();
  await on.page.keyboard.press('Enter');
  await on.page.locator(`[data-commit="${merge}"]`).waitFor();
  await on.page.locator('[data-all-commits]').click();
  await row.waitFor();
  await on.close();
});

await check('a commit shows who, when, why and every change, and leads to its parents', async () => {
  const on = await open(`commits/${merge}`);
  const about = on.page.locator('[data-commit]');
  await about.getByRole('heading', { name: 'Water before the storm' }).waitFor();
  await about.getByText('- two days before').waitFor();
  await about.getByText('Eva', { exact: true }).waitFor();
  await on.page.locator('[data-file-diff="garden/core/src/bed.rs"] tr[data-row]').first().waitFor();
  assert.equal(await on.page.locator('[data-comment-line]').count(), 0, 'a line takes no comment here');
  assert.equal(await about.locator('[data-parents] a').count(), 2);
  await on.shot('commit');
  await about.locator('[data-parents] a').first().click();
  await on.page.locator(`[data-commit="${first}"]`).waitFor();
  assert.equal(await on.page.locator('[data-parents]').count(), 0, 'the first commit has no parent');
  await on.close();
});

await check('the files as they were at a commit, with no pull request to open from it', async () => {
  const on = await open(`commits/${first}`);
  await on.page.locator('[data-files-then]').click();
  await on.page.waitForURL(`**/repos/notshared/notes/tree/?ref=${first}`);
  assert.equal(await on.page.getByRole('combobox').locator('option:checked').textContent(), 'a1a1a1a');
  assert.equal(await on.page.getByRole('button', { name: 'Open a pull request' }).count(), 0);
  await on.close();
});

await check('going back asks first, says what stays, and opens the commit it made', async () => {
  const on = await open(`commits/${merge}`);
  await on.page.locator('[data-go-back]').click();
  const dialog = on.page.getByRole('dialog', { name: 'Take main back to ddddddd?' });
  await dialog.getByText('The later commit stays in the history.').waitFor();
  await on.shot('go-back');
  await dialog.getByRole('button', { name: 'Cancel' }).click();
  assert.deepEqual(on.wrote, []);
  await on.page.locator('[data-go-back]').click();
  await dialog.getByRole('button', { name: 'Go back' }).click();
  await on.page.locator(`[data-commit="${made}"]`).waitFor();
  await on.page.getByText('main is back at ddddddd').first().waitFor();
  assert.deepEqual(on.wrote, [{ branch: 'main', head_commit_id: newest }]);
  await on.close();
});

await check('a branch that moved on meanwhile stays as it is, and the page says so', async () => {
  const back = (): [number, unknown] => [409, { message: 'main has new commits. Look at them, then try again.' }];
  const on = await open(`commits/${first}`, { back });
  await on.page.locator('[data-go-back]').click();
  await on.page.getByRole('dialog').getByRole('button', { name: 'Go back' }).click();
  await on.page.getByText('main has new commits. Look at them, then try again.').first().waitFor();
  await on.page.locator(`[data-commit="${first}"]`).waitFor();
  await on.close();
});

await check('no way back for a reader, at the newest commit, or off the branch', async () => {
  for (const [at, push] of [[merge, false], [newest, true], [`${merge}?ref=old`, true]] as const) {
    const on = await open(`commits/${at}`, { push });
    await on.page.locator('[data-commit]').waitFor();
    assert.equal(await on.page.locator('[data-go-back]').count(), 0, at);
    await on.close();
  }
});

await check('an unknown commit says so, and leads back to the list', async () => {
  const on = await open('commits/0123456');
  await on.page.getByText('There is no such commit in this repository.').waitFor();
  await on.page.locator('[data-all-commits]').click();
  await on.page.locator('[data-commits]').waitFor();
  await on.close();
});

await check('it fits a phone, in German too', async () => {
  const on = await open(`commits/${merge}`, { width: 375, locale: 'de-DE' });
  await on.page.getByRole('button', { name: 'Zu diesem Commit zurückgehen' }).waitFor();
  await on.shot('phone');
  await on.close();
});

await browser.close();
await closeServer();
finish();
