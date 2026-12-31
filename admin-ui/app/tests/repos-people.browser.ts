/* Whom a repository is shared with, in its Settings: the field that offers
 * the people of this box and of the paired ones, what they may do, and
 * removing them again. TalkBox stands in for the box. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { fixtureRepo } from './repos-fixtures.ts';
import { shot, TalkBox } from './repos-talk-box.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

type Asked = { method: string; login: string; permission?: string };

/** The box with one repository, two people of its own and one on a paired box. */
class PeopleBox extends TalkBox {
  private readonly shared = new Map<string, string>([['eva', 'write']]);
  private readonly asked: Asked[] = [];
  private refusal: string | null = null;

  /** Every change of who has access. */
  changes(): readonly Asked[] {
    return this.asked;
  }

  refuse(why: string): void {
    this.refusal = why;
  }

  private offered(query: string) {
    const people = [
      { key: 'box:eva', source: 'box', name: 'Eva', emails: [], account: 'eva' },
      { key: 'box:jana', source: 'box', name: 'Jana Malá', emails: [], account: 'jana' },
      { key: 'mesh:jan@kitchenbox.local', source: 'mesh', name: 'Jan Novák', emails: [], account: 'jan@kitchenbox.local', boxName: 'kitchenbox.local' },
    ];
    const text = query.toLowerCase();
    return people.filter((p) => `${p.name} ${p.key}`.toLowerCase().includes(text));
  }

  private change(route: Route) {
    const method = route.request().method();
    const login = decodeURIComponent(new URL(route.request().url()).pathname.split('/').at(-1) ?? '');
    const { permission } = method === 'PUT' ? (route.request().postDataJSON() as { permission: string }) : { permission: undefined };
    this.asked.push({ method, login, ...(permission === undefined ? {} : { permission }) });
    if (this.refusal !== null) return route.fulfill({ status: 422, json: { message: this.refusal } });
    if (permission === undefined) this.shared.delete(login);
    else this.shared.set(login, permission);
    return route.fulfill({ status: 204, body: '' });
  }

  override async stand(page: Page): Promise<void> {
    await super.stand(page);
    const repo = '**/repos/api/v1/repos/notshared/notes';
    await page.route(repo, (route) => route.fulfill({ json: { ...fixtureRepo(), chat_room: null, permissions: { admin: true, push: true, pull: true } } }));
    await page.route(`${repo}/collaborators`, (route) =>
      route.fulfill({ json: [...this.shared].map(([login, permission], id) => ({ id: id + 2, login, full_name: '', email: '', is_admin: false, is_bot: false, permission })) }),
    );
    await page.route(`${repo}/collaborators/*`, (route) => this.change(route));
    await page.route('**/api/contacts/suggest?*', (route) => {
      const asked = new URL(route.request().url()).searchParams;
      assert.equal(asked.get('want'), 'repos');
      return route.fulfill({ json: { contacts: this.offered(asked.get('q') ?? '') } });
    });
  }
}

async function settings(box: PeopleBox) {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1, locale: 'en-US' });
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  await page.addInitScript((t) => window.sessionStorage.setItem('losos-token', t), 'a'.repeat(64));
  await box.stand(page);
  await page.goto(`${origin}/repos/notshared/notes/settings`);
  const people = page.locator('[data-collaborators]');
  await people.locator('[data-collaborator="eva"]').waitFor();
  const done = async () => {
    assert.deepEqual(errors, [], `page errors: ${errors.join('\n')}`);
    await page.close();
  };
  return { page, people, field: people.getByLabel('Add someone'), add: people.getByRole('button', { name: 'Add', exact: true }), done };
}

await check('someone on a paired box is offered by name and added', async () => {
  const box = new PeopleBox();
  const { page, people, field, add, done } = await settings(box);
  assert.equal(await add.isDisabled(), true);
  await field.pressSequentially('jan');
  await people.getByRole('option', { name: /Jan Novák/u }).waitFor();
  assert.equal(await people.locator('[role=option]').count(), 2);
  const last = await people.locator('[role=option]').last().boundingBox();
  assert.ok(last !== null);
  const under = await page.evaluate(([x, y]) => document.elementFromPoint(x, y)?.closest('[role=option]')?.textContent ?? '', [last.x + 60, last.y + last.height - 4] as const);
  assert.match(under, /Jan Novák/u, 'the list is not cut off at the end of the section');
  await shot(page, 'people-offered');
  await people.getByRole('option', { name: /Jan Novák/u }).click();
  assert.equal(await field.inputValue(), 'jan@kitchenbox.local');
  assert.deepEqual(await people.getByLabel('They may').locator('option').allTextContents(), ['Read', 'Write'], 'nobody of another box administers it');
  await add.click();
  await people.locator('[data-collaborator="jan@kitchenbox.local"]').waitFor();
  assert.equal(await field.inputValue(), '');
  assert.deepEqual(box.changes(), [{ method: 'PUT', login: 'jan@kitchenbox.local', permission: 'write' }]);
  await done();
});

await check('who has access already is not offered, and a full name typed by hand works', async () => {
  const box = new PeopleBox();
  const { people, field, add, done } = await settings(box);
  await field.click();
  await people.getByRole('option', { name: /Jana Malá/u }).waitFor();
  assert.equal(await people.getByRole('option', { name: /Eva/u }).count(), 0);
  await field.fill('jana malá');
  await people.getByLabel('They may').selectOption('Administer');
  await add.click();
  await people.locator('[data-collaborator="jana"]').waitFor();
  assert.deepEqual(box.changes(), [{ method: 'PUT', login: 'jana', permission: 'admin' }]);
  await done();
});

await check('what someone may do changes in the list, and they can be removed', async () => {
  const box = new PeopleBox();
  const { people, done } = await settings(box);
  await people.getByLabel('What Eva may do').selectOption('Read');
  await people.getByRole('button', { name: 'Remove Eva' }).click();
  await people.locator('[data-collaborator="eva"]').waitFor({ state: 'detached' });
  assert.deepEqual(box.changes(), [
    { method: 'PUT', login: 'eva', permission: 'read' },
    { method: 'DELETE', login: 'eva' },
  ]);
  await done();
});

await check('a name nobody has, and a refusal, are said under the field', async () => {
  const box = new PeopleBox();
  const { people, field, add, done } = await settings(box);
  await field.fill('nobody');
  await add.click();
  await people.getByText('Nobody here or on a paired box is called nobody.').waitFor();
  assert.deepEqual(box.changes(), []);
  box.refuse('The owner already has every right.');
  await field.fill('jana');
  await add.click();
  await people.getByText('The owner already has every right.').waitFor();
  await done();
});

await browser.close();
await closeServer();
finish();
