/* Import from VCS in LosOS Repos: the form, what it sends, and the notice
 * above the repository until everything is here. TalkBox stands in for the
 * box. */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { fixtureRepo } from './repos-fixtures.ts';
import { shot, TalkBox } from './repos-talk-box.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

type Progress = { source: string; site: string; phase: string; count: number; trouble: string | null };

/** The box with one repository, which is coming over from GitHub. */
class ImportBox extends TalkBox {
  private readonly sent: unknown[] = [];
  constructor(
    private importing: Progress | null,
    private readonly refusal: string | null = null,
  ) {
    super();
  }

  /** What the form sent. */
  asked(): readonly unknown[] {
    return this.sent;
  }

  /** The code has come. */
  reach(phase: string): void {
    this.importing = at(phase);
  }

  /** Everything is here. */
  finish(): void {
    this.importing = null;
  }

  private repo() {
    return { ...fixtureRepo(), chat_room: null, importing: this.importing };
  }

  override async stand(page: Page): Promise<void> {
    await super.stand(page);
    const api = '**/repos/api/v1';
    await page.route(`${api}/repos/notshared/notes`, (route) => route.fulfill({ json: this.repo() }));
    await page.route(`${api}/repos/notshared/notes/contents*`, (route) => {
      const beds = { name: 'beds.md', path: 'beds.md', type: 'file', sha: 'c'.repeat(40), size: 9 };
      return route.fulfill({ json: { type: 'dir', path: '', entries: this.importing?.phase === 'code' ? [] : [beds] } });
    });
    await page.route(`${api}/user/repos`, (route) => route.fulfill({ json: [this.repo()] }));
    const found = { site: 'GitHub', source: 'octo/notes', profile: false, repos: [] };
    await page.route(`${api}/user/repos/import/find`, (route) => route.fulfill({ json: found }));
    await page.route(`${api}/user/repos/import`, (route) => {
      this.sent.push(route.request().postDataJSON());
      return this.refusal === null ? route.fulfill({ status: 201, json: this.repo() }) : route.fulfill({ status: 422, json: { message: this.refusal } });
    });
  }
}

async function open(box: TalkBox, path: string) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), 'a'.repeat(64));
  await box.stand(page);
  await page.goto(`${origin}/repos${path}`);
  await page.waitForLoadState('networkidle');
  const done = async () => {
    assert.deepEqual(errors, [], `page errors: ${errors.join('\n')}`);
    await page.close();
  };
  return { page, done };
}

function at(phase: string, count = 0, trouble: string | null = null): Progress {
  return { source: 'octo/notes', site: 'GitHub', phase, count, trouble };
}

const notice = (page: Page) => page.locator('[data-import]');

await check('the form sends the address, the token and the name, and opens the repository', async () => {
  const box = new ImportBox(at('code'));
  const { page, done } = await open(box, '/');
  await page.getByRole('button', { name: 'Import from VCS' }).click();
  const form = page.locator('[data-import-form]');
  assert.equal(await form.getByRole('button', { name: 'Import', exact: true }).isDisabled(), true, 'nothing to import yet');
  await form.getByLabel('Address', { exact: true }).fill('https://github.com/octo/notes');
  assert.equal(await form.getByLabel('Name here').getAttribute('placeholder'), 'notes');
  await form.getByLabel('Token (optional)').fill('ghp_secret');
  assert.equal(await form.getByLabel('Token (optional)').getAttribute('type'), 'password');
  await shot(page, 'import-form');
  await form.getByRole('button', { name: 'Import', exact: true }).click();
  await notice(page).waitFor();
  assert.match(page.url(), /\/repos\/notshared\/notes$/u);
  assert.deepEqual(box.asked(), [{ address: 'https://github.com/octo/notes', token: 'ghp_secret', name: '', visibility: 'private' }]);
  await done();
});

await check('a refusal is said under the address', async () => {
  const { page, done } = await open(new ImportBox(null, 'GitHub shows no such repository'), '/');
  await page.getByRole('button', { name: 'Import from VCS' }).click();
  const form = page.locator('[data-import-form]');
  await form.getByLabel('Address', { exact: true }).fill('octo/gone');
  await form.getByRole('button', { name: 'Import', exact: true }).click();
  await form.getByText('GitHub shows no such repository').waitFor();
  assert.equal(await form.getByLabel('Address', { exact: true }).inputValue(), 'octo/gone', 'what was typed stays');
  await done();
});

await check('the notice counts, and goes when everything is here', async () => {
  const box = new ImportBox(at('comments', 214));
  const { page, done } = await open(box, '/notshared/notes/pulls/3');
  await notice(page).getByText('Importing octo/notes').waitFor();
  await notice(page).getByText('Comments and reviews · 214 here so far').waitFor();
  await shot(page, 'import-notice');
  box.finish();
  await notice(page).waitFor({ state: 'detached' });
  await done();
});

await check('the code page shows the files as soon as they have come', async () => {
  const box = new ImportBox(at('code'));
  const { page, done } = await open(box, '/notshared/notes');
  await page.getByText('This folder is empty.').waitFor();
  box.reach('issues');
  await page.getByRole('link', { name: 'beds.md' }).waitFor();
  await done();
});

await check('a box too busy to listen leaves the page as it was', async () => {
  const { page, done } = await open(new ImportBox(at('issues')), '/notshared/notes');
  await page.getByRole('link', { name: 'beds.md' }).waitFor();
  let unheard = 0;
  await page.route('**/repos/api/v1/repos/notshared/notes', (route) => {
    unheard += 1;
    return route.fulfill({ status: 408, json: { message: '' } });
  });
  await page.waitForTimeout(4500);
  assert.ok(unheard > 0, 'the page asked again');
  assert.ok(await page.getByRole('link', { name: 'beds.md' }).isVisible(), 'the files stay');
  await done();
});

await check('an import that stopped says why and what to do', async () => {
  const { page, done } = await open(new ImportBox(at('failed', 60, 'limit')), '/notshared/notes/pulls/3');
  await notice(page).getByText('The import of octo/notes stopped').waitFor();
  await notice(page).getByText('GitHub takes no more questions for now.').waitFor();
  await shot(page, 'import-stopped');
  await done();
});

await browser.close();
await closeServer();
finish();
