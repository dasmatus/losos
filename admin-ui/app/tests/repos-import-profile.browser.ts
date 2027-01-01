/* Import from VCS with the address of an organisation: all it has to choose
 * from, and what is sent for the chosen ones. TalkBox stands in for the
 * box. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { fixtureRepo } from './repos-fixtures.ts';
import { shot, TalkBox } from './repos-talk-box.ts';
import { nameIn } from '../src/repos/import-name.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const one = (name: string, more: object = {}) => ({
  name,
  source: `gitlab.com/octo/${name}`,
  description: `About ${name}`,
  private: false,
  fork: false,
  taken: false,
  ...more,
});

/** A box that finds an organisation with four repositories. */
class ProfileBox extends TalkBox {
  private readonly sent: unknown[] = [];

  /** What the list sent. */
  asked(): readonly unknown[] {
    return this.sent;
  }

  override async stand(page: Page): Promise<void> {
    await super.stand(page);
    const api = '**/repos/api/v1/user/repos';
    await page.route(api, (route) => route.fulfill({ json: [] }));
    await page.route(`${api}/import/find`, (route) => {
      const repos = [one('garden'), one('shed', { private: true }), one('pond', { fork: true }), one('notes', { taken: true })];
      return route.fulfill({ json: { site: 'GitLab', source: 'gitlab.com/octo', profile: true, repos } });
    });
    await page.route(`${api}/import/many`, (route) => {
      this.sent.push(route.request().postDataJSON());
      const left = [{ name: 'shed', why: 'the disk is full' }];
      return route.fulfill({ status: 201, json: { repos: [{ ...fixtureRepo(), name: 'garden' }], left } });
    });
  }
}

await check('an organisation shows its repositories, and the ticked ones are imported', async () => {
  const box = new ProfileBox();
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), 'a'.repeat(64));
  await box.stand(page);
  await page.goto(`${origin}/repos/`);
  await page.getByRole('button', { name: 'Import from VCS' }).click();
  const form = page.locator('[data-import-form]');
  await form.getByLabel('Address', { exact: true }).fill('https://gitlab.com/octo');
  await form.getByRole('button', { name: 'Import', exact: true }).click();

  const list = page.locator('[data-import-choice]');
  await list.getByText('Repositories of gitlab.com/octo').waitFor();
  const tickOf = (name: RegExp) => list.getByRole('checkbox', { name });
  assert.equal(await tickOf(/^notes/u).isDisabled(), true, 'its name is taken');
  assert.equal(await tickOf(/^notes/u).isChecked(), false);
  assert.equal(await tickOf(/^All/u).isChecked(), true);
  await tickOf(/^pond/u).uncheck();
  assert.equal(await tickOf(/^All/u).isChecked(), false);
  await list.getByRole('radio', { name: 'Public' }).or(list.getByRole('button', { name: 'Public' })).first().click();
  await list.getByText('Repositories that are private there stay private here.').waitFor();
  await shot(page, 'import-profile');
  await list.getByRole('button', { name: 'Import 2 repositories' }).click();
  await page.getByText('shed was left out: the disk is full').waitFor();
  await list.waitFor({ state: 'hidden' });
  await page.getByRole('button', { name: 'Import from VCS' }).click();
  assert.equal(await form.getByLabel('Address', { exact: true }).inputValue(), '', 'the next import starts anew');
  assert.deepEqual(box.asked(), [{ address: 'https://gitlab.com/octo', token: '', names: ['garden', 'shed'], visibility: 'public' }]);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('the name is read out of addresses of every site', async () => {
  const names = [
    ['octo/notes', 'notes'],
    ['https://github.com/octo/notes/pulls', 'notes'],
    ['https://gitlab.com/group/team/notes/-/issues', 'notes'],
    ['git@git.example.org:octo/notes.git', 'notes'],
    ['https://codeberg.org/octo/notes?tab=x', 'notes'],
    ['https://gitlab.com/octo', ''],
    ['https://github.com/octo/', ''],
    ['', ''],
  ];
  for (const [address = '', name = ''] of names) assert.equal(nameIn(address), name, address);
});

await browser.close();
await closeServer();
finish();
