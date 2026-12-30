/* The Store's own page, and what all of its pages share: one title, one main
 * button, no search or tabs of their own, rows as they load. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { member, openStore, owner, rowOf } from './store-page.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const ground = { browser, origin };
const { check, finish } = runner();

const views = ['installed', 'mcp', 'services', 'automation', 'files', 'media', 'skills', 'templates', 'sharing'] as const;

await check('the Store opens on what this person has and a few things to add', async () => {
  const { page, hits, clean } = await openStore(ground);
  await page.getByRole('heading', { level: 1, name: 'Store' }).waitFor();
  assert.equal(await page.getByTestId('your-apps').count(), 1, 'your apps');
  assert.equal(await page.getByTestId('your-apps-make').count(), 1, 'one Make an app');
  const offered = page.getByTestId('store-recommended').getByTestId('store-item');
  await offered.first().waitFor();
  assert.equal(await offered.count(), 2, 'the services that are not there yet');
  assert.ok(!hits.some((hit) => hit.startsWith('GET /api/store/skills')), 'no list this page does not show');
  await clean();
});

await check('no page has a search, tabs or a second title of its own', async () => {
  for (const view of [undefined, ...views]) {
    const { page, clean } = await openStore(ground, { view });
    const store = page.getByTestId('store-shelf');
    assert.equal(await store.getAttribute('data-store-view'), view ?? 'all', 'the page asked for');
    assert.equal(await page.getByRole('heading', { level: 1 }).count(), 1, `${view}: one title`);
    assert.equal(await store.getByRole('searchbox').count(), 0, `${view}: no search box`);
    assert.equal(await store.getByRole('radiogroup').count(), 0, `${view}: no row of tabs`);
    assert.equal(await page.locator(`a[href="/apps?view=${view ?? 'mcp'}"]`).count(), 1, `${view}: once, in the sidebar`);
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    assert.ok(overflow <= 0, `${view}: scrolls sideways by ${overflow}px`);
    await clean();
  }
});

await check('a phone fits every page', async () => {
  for (const view of [undefined, ...views]) {
    const { page, clean } = await openStore(ground, { view, width: 390 });
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
    assert.ok(overflow <= 0, `${view}: scrolls sideways by ${overflow}px`);
    for (const button of await page.locator('table button').all()) {
      const at = await button.boundingBox();
      assert.ok(at === null || at.x + at.width <= 390, `${view}: a row's button is cut off`);
    }
    await clean();
  }
});

await check('the box still reading its sources shows the rows it has, and names what did not load', async () => {
  const { page, hits, clean } = await openStore(ground, {
    view: 'skills',
    list: (path, answer, asked) =>
      path !== 'skills' ? answer
      : asked === 1 ? { ...answer, items: answer.items.slice(0, 1), refreshing: true }
      : asked === 2 ? { ...answer, items: answer.items.slice(0, 2), unread: ['openai/plugins'] }
      : answer,
  });
  await rowOf(page, 'code-review').waitFor();
  await rowOf(page, 'typescript-errors').waitFor();
  assert.equal(await page.getByTestId('store-reading').count(), 0, 'no waiting line beside rows');
  const unread = page.getByTestId('store-unread');
  assert.match(await unread.innerText(), /openai\/plugins/);
  await unread.getByTestId('store-retry').click();
  await rowOf(page, 'brand-guidelines').waitFor();
  assert.ok(hits.includes('GET /api/store/skills?again=1'), 'asked the failed source again');
  assert.equal(await unread.count(), 0, 'the line goes when it loaded');
  await clean();
});

await check('a list that cannot be read says so and can be asked again', async () => {
  const { page, clean } = await openStore(ground, { view: 'mcp', list: (_path, answer, asked) => (asked === 1 ? null : answer) });
  await page.getByTestId('store-failed').getByTestId('store-retry').click();
  await rowOf(page, 'github').waitFor();
  await clean();
});

await check('what is on the page is found and installed from the search every page has', async () => {
  const { page, clean } = await openStore(ground, { view: 'mcp' });
  await rowOf(page, 'github').waitFor();
  await page.keyboard.press('Control+Shift+P');
  await page.getByRole('combobox').fill('github');
  await page.getByRole('option', { name: 'Install github' }).click();
  await page.getByTestId('store-install-dialog').getByRole('heading', { name: 'Install github' }).waitFor();
  await clean();
});

await check('somebody who is not an administrator sees no service', async () => {
  const { page, hits, clean } = await openStore(ground, { me: member() });
  await page.getByTestId('store-recommended').getByTestId('store-item').first().waitFor();
  assert.equal(await page.locator('a[href="/apps?view=services"]').count(), 0, 'no entry in the sidebar');
  assert.ok(!hits.some((hit) => hit.startsWith('GET /api/store/services')), 'the list is not asked for');
  await clean();
  const direct = await openStore(ground, { me: member(), view: 'services' });
  assert.equal(await direct.page.getByTestId('store-shelf').getAttribute('data-store-view'), 'all', 'lands on the Store');
  await direct.clean();
});

await check('Installed lists everything, and a service is an administrator\'s to remove', async () => {
  const theirs = await openStore(ground, { me: member(), view: 'installed' });
  const row = (name: string) => theirs.page.getByTestId('store-installed-item').filter({ hasText: name });
  await row('Jellyfin').waitFor();
  assert.equal(await row('Jellyfin').getByTestId('store-remove').count(), 0, 'not a member\'s');
  assert.equal(await row('filesystem').getByTestId('store-remove').count(), 1, 'an add-on is');
  await theirs.clean();

  const { page, hits, clean } = await openStore(ground, { me: owner(), view: 'installed' });
  await page.getByTestId('store-installed-item').filter({ hasText: 'Jellyfin' }).getByTestId('store-remove').click();
  await page.locator('[data-toast][data-tone="success"]').first().waitFor();
  assert.ok(hits.includes('DELETE /api/store/installed/installed-2'));
  await page.getByTestId('store-installed-item').filter({ hasText: 'Jellyfin' }).waitFor({ state: 'detached' });
  assert.equal(await page.getByTestId('store-installed-item').count(), 1, 'the other row stays');
  await clean();
  const bare = await openStore(ground, { view: 'installed', installed: [] });
  await bare.page.getByText('Nothing installed yet').waitFor();
  await bare.clean();
});

await browser.close();
await close();
finish();
