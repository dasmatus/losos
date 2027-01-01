/* Deleting a repository in its Settings: the button, the name it asks for,
 * and the same name used again. TalkBox stands in for the box. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { fixtureRepo } from './repos-fixtures.ts';
import { shot, TalkBox } from './repos-talk-box.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

/** The box with one repository, whose import from GitHub stopped. */
class DeleteBox extends TalkBox {
  private here = true;
  private stopped = true;
  private deleted = 0;
  constructor(
    private readonly admin = true,
    private readonly refusal: string | null = null,
  ) {
    super();
  }

  /** How many times the page asked to delete it. */
  asked(): number {
    return this.deleted;
  }

  private repo() {
    const importing = this.stopped ? { source: 'octo/notes', site: 'GitHub', phase: 'failed', count: 0, trouble: 'network' } : null;
    return { ...fixtureRepo(), chat_room: null, importing, permissions: { admin: this.admin, push: true, pull: true } };
  }

  override async stand(page: Page): Promise<void> {
    await super.stand(page);
    const api = '**/repos/api/v1';
    await page.route(`${api}/repos/notshared/notes`, (route) => {
      if (route.request().method() === 'DELETE') {
        this.deleted += 1;
        if (this.refusal !== null) return route.fulfill({ status: 403, json: { message: this.refusal } });
        this.here = false;
        return route.fulfill({ status: 204, body: '' });
      }
      return this.here ? route.fulfill({ json: this.repo() }) : route.fulfill({ status: 404, json: { message: 'no such repository' } });
    });
    await page.route(`${api}/repos/notshared/notes/contents*`, (route) => route.fulfill({ json: { type: 'dir', path: '', entries: [] } }));
    await page.route(`${api}/user/repos`, (route) => route.fulfill({ json: this.here ? [this.repo()] : [] }));
    const found = { site: 'GitHub', source: 'octo/notes', profile: false, repos: [] };
    await page.route(`${api}/user/repos/import/find`, (route) => route.fulfill({ json: found }));
    await page.route(`${api}/user/repos/import`, (route) => {
      this.here = true;
      this.stopped = false;
      return route.fulfill({ status: 201, json: this.repo() });
    });
  }
}

async function settings(box: DeleteBox) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), 'a'.repeat(64));
  await box.stand(page);
  await page.goto(`${origin}/repos/notshared/notes/settings`);
  const done = async () => {
    assert.deepEqual(errors, [], `page errors: ${errors.join('\n')}`);
    await page.close();
  };
  return { page, done };
}

const form = (page: Page) => page.locator('[data-delete-repo-form]');
const confirm = (page: Page) => form(page).getByRole('button', { name: 'Delete', exact: true });

await check('it is deleted once its name is typed, and can be imported again', async () => {
  const box = new DeleteBox();
  const { page, done } = await settings(box);
  await page.getByRole('button', { name: 'Delete this repository' }).click();
  await form(page).getByText('Delete matus / notes?').waitFor();
  assert.equal(await confirm(page).isDisabled(), true, 'nothing typed yet');
  await form(page).getByLabel('Type notes to confirm').fill('note');
  assert.equal(await confirm(page).isDisabled(), true, 'another name');
  await form(page).getByLabel('Type notes to confirm').fill('notes');
  await shot(page, 'delete-form');
  await confirm(page).click();
  await page.getByText('No repositories yet').waitFor();
  assert.match(page.url(), /\/repos\/?$/u);
  assert.equal(box.asked(), 1);

  await page.getByRole('button', { name: 'Import from VCS' }).click();
  await page.getByLabel('Address', { exact: true }).fill('octo/notes');
  await page.locator('[data-import-form]').getByRole('button', { name: 'Import', exact: true }).click();
  await page.getByText('This folder is empty.').waitFor();
  assert.equal(await page.locator('[data-import="failed"]').count(), 0, 'the notice of the one before is gone');
  await done();
});

await check('Cancel deletes nothing', async () => {
  const box = new DeleteBox();
  const { page, done } = await settings(box);
  await page.locator('[data-delete-repo]').click();
  await form(page).getByLabel('Type notes to confirm').fill('notes');
  await form(page).getByRole('button', { name: 'Cancel' }).click();
  await form(page).waitFor({ state: 'detached' });
  assert.equal(box.asked(), 0);
  await done();
});

await check('a refusal is said under the name', async () => {
  const { page, done } = await settings(new DeleteBox(true, 'Only administrators may.'));
  await page.locator('[data-delete-repo]').click();
  await form(page).getByLabel('Type notes to confirm').fill('notes');
  await confirm(page).click();
  await form(page).getByText('Only administrators may.').waitFor();
  await done();
});

await check('someone who does not administer it finds no button', async () => {
  const { page, done } = await settings(new DeleteBox(false));
  await page.getByRole('main').getByText(/not here|no such|not found|nothing/iu).first().waitFor();
  assert.equal(await page.locator('[data-delete-repo]').count(), 0);
  await done();
});

await browser.close();
await closeServer();
finish();
