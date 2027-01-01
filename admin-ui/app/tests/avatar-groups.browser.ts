/* The groups of faces (src/components/ui/avatar-group.tsx): who types in a
 * group chat, who works on a repository, whom a pull request is given to,
 * and who has the issues of a project and took part in one.
 * AVATAR_SHOTS=<folder> keeps pictures. */

import type { Locator, Page } from 'playwright';
import assert from './assert.ts';
import { chatBox, Id, sync } from './chat-homeserver.ts';
import { answerPulls } from './repos-pulls-fixtures.ts';
import { browser, check, closeServer, finish, json, open, origin } from './tracker-page.ts';

const people = ['eva', 'jan', 'nina', 'peter', 'zuzana'];
const title = (name: string) => name.charAt(0).toUpperCase() + name.slice(1);

async function shot(page: Page, name: string): Promise<void> {
  if (Bun.env.AVATAR_SHOTS) await page.screenshot({ path: `${Bun.env.AVATAR_SHOTS}/${name}.png` });
}

/** How far each circle of a group starts after the one before it, as a share
 *  of that one's width: three quarters, for they overlap by a quarter. */
function steps(group: Locator): Promise<number[]> {
  return group.evaluate((element) => {
    const boxes = [...element.children].map((child) => child.getBoundingClientRect());
    return boxes.slice(0, -1).map((box, i) => Math.round((((boxes[i + 1]?.x ?? 0) - box.x) / box.width) * 100));
  });
}

type Room = { state: { events: object[] }; ephemeral: { events: object[] } };

/** The first sync, with four more people in Holiday and `typing` in every room. */
function firstSync(typing: string[]): object {
  const first = structuredClone(sync) as unknown as { rooms: { join: Record<string, Room> } };
  for (const room of Object.values(first.rooms.join)) room.ephemeral.events.push({ type: 'm.typing', content: { user_ids: typing } });
  for (const name of people.slice(1)) {
    first.rooms.join[Id.Holiday]?.state.events.push({
      type: 'm.room.member',
      sender: Id.Me,
      state_key: `@${name}:mattbox.local`,
      event_id: `$${name}`,
      origin_server_ts: 1,
      content: { membership: 'join', displayname: title(name) },
    });
  }
  return first;
}

async function chat(typing: string[], width = 1280): Promise<Page> {
  const context = await browser.newContext({ viewport: { width, height: 860 }, locale: 'en-US' });
  await context.addInitScript(() => ['losos-tour', 'losos-tour:matus'].forEach((key) => localStorage.setItem(key, 'seen')));
  const page = await context.newPage();
  await chatBox(page);
  await page.route(
    (url) => url.pathname.endsWith('/sync') && !url.searchParams.has('since'),
    (route) => json(route, 200, firstSync(typing.map((name) => `@${name}:mattbox.local`))),
  );
  await page.goto(`${origin}/chat/`);
  return page;
}

const line = (page: Page) => page.locator('[data-typing-line]');
const row = (page: Page, name: string) => page.locator('[data-slot=sidebar] [data-slot=sidebar-menu-sub-button]').filter({ hasText: name });

await check('a group chat shows the faces of the people typing, in the room and in the list', async () => {
  const page = await chat(people);
  await row(page, 'Holiday').click({ timeout: 30_000 });
  await line(page).getByText('Eva, Jan, Nina, Peter, Zuzana are typing…').waitFor();
  const group = line(page).locator('[data-slot=avatar-group]');
  assert.equal(await group.locator('[data-slot=avatar]').count(), 3);
  assert.equal(await group.locator('[data-slot=avatar-group-count]').innerText(), '+2');
  assert.deepEqual(await steps(group), [75, 75, 75]);
  const listed = row(page, 'Holiday').locator('[data-slot=avatar-group]');
  assert.equal(await listed.locator('[data-slot=avatar]').count(), 1);
  assert.equal(await listed.locator('[data-slot=avatar-group-count]').innerText(), '+4');
  await shot(page, 'typing');
  await page.context().close();
});

await check('a direct chat says who types without a face, and nobody typing leaves no group', async () => {
  const page = await chat(['eva']);
  await row(page, 'Eva').click({ timeout: 30_000 });
  await line(page).getByText('Eva is typing…').waitFor();
  assert.equal(await line(page).locator('[data-slot=avatar-group]').count(), 0);
  await page.context().close();
  const quiet = await chat([]);
  await row(quiet, 'Holiday').click({ timeout: 30_000 });
  await line(quiet).waitFor();
  assert.equal(await quiet.locator('[data-typing-faces]').count(), 0);
  await quiet.context().close();
});

await check('a phone shows the faces before the words in the list', async () => {
  const page = await chat(['eva', 'jan'], 390);
  await page.getByText('Eva, Jan are typing…').locator('visible=true').first().waitFor({ timeout: 30_000 });
  assert.equal(await page.locator('[data-typing-faces]').locator('visible=true').first().locator('[data-slot=avatar]').count(), 2);
  await shot(page, 'typing-phone');
  await page.context().close();
});

const ofRepository = '[data-people-group]:not([data-pull] *)';

/** LosOS Repos's pull request list, the repository shared with `shared`. */
async function pulls(shared: string[], push = true): Promise<Page> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 860 }, locale: 'en-US' });
  const given = shared.map((login, id) => ({ id, login, full_name: title(login), email: '', is_admin: false, is_bot: false, permission: 'write' }));
  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/profiles', (route) => json(route, 200, { people: [] }));
  await page.route('**/repos/api/v1/**', (route) => {
    const url = new URL(route.request().url());
    const path = url.pathname.slice('/repos/api/v1'.length);
    if (path.endsWith('/collaborators')) return json(route, 200, given);
    const body = answerPulls(path, url.searchParams, []);
    if (path === '/repos/notshared/notes') return json(route, 200, { ...(body as object), permissions: { admin: push, push, pull: true } });
    return body === undefined ? json(route, 404, { message: 'no stand-in' }) : json(route, 200, body);
  });
  await page.goto(`${origin}/repos/notshared/notes/pulls`);
  await page.locator('[data-pull="22"]').waitFor();
  return page;
}

await check('a repository shows who works on it, and a pull request whom it is given to', async () => {
  const page = await pulls(people);
  const here = page.locator(ofRepository);
  assert.equal(await here.locator('[data-slot=avatar-group-count]').innerText(), '+2', 'the owner counts too');
  assert.equal(await here.locator('[data-slot=avatar]').count(), 4);
  await here.hover();
  await page.locator('[data-slot="hint-popup"]', { hasText: 'Eva, Jan, Nina, Peter, Zuzana' }).waitFor();
  assert.equal(await page.locator('[data-pull="22"] [data-people-group] [data-slot=avatar]').count(), 2);
  assert.equal(await page.locator('[data-pull="12"] [data-people-group]').count(), 0, 'given to nobody');
  await shot(page, 'repository');
  await page.close();
});

await check('a repository shared with nobody, or read by someone who may not push, has no group', async () => {
  for (const page of [await pulls([]), await pulls(people, false)]) {
    await page.waitForLoadState('networkidle');
    assert.equal(await page.locator(ofRepository).count(), 0);
    await page.close();
  }
});

await check('a project shows who has its issues, and an issue who took part', async () => {
  const { page, settle } = await open('/issues/p/BT?open=BT-3');
  const has = page.locator('[data-tracker-scope] [data-people-group]').first();
  const logins = await has.locator('[data-person]').evaluateAll((all) => all.map((x) => x.getAttribute('data-person')));
  assert.deepEqual(logins, ['notshared', 'eva']);
  const took = page.locator('[data-timeline] [data-people-group]');
  assert.equal(await took.locator('[data-slot=avatar]').count(), 2, 'who made it and who has it');
  await took.hover();
  await page.locator('[data-slot="hint-popup"]', { hasText: 'Took part: Matus, Eva' }).waitFor();
  await shot(page, 'issues');
  await settle();
  await page.close();
});

await browser.close();
closeServer();
finish();
