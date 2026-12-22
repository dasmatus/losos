/* The card a person's name or picture opens (src/people/): their profile in
 * miniature, adding them to contacts, and what the reader shares with them
 * in LosOS Chat, Mail and Forum. The real dist/ bundle under the appliance
 * CSP, met in Mail and on the Users pane, every app stubbed. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes, SHELL_ME } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

const eva = { name: 'Eva', email: 'eva@box.home.arpa' };
const shop = { name: 'Shop', email: 'news@shop.example' };
const mail = (id: string, from: typeof eva, subject: string) => ({
  id, threadId: id, subject, from: [from], to: [{ name: 'Matus', email: 'matus@box.home.arpa' }], cc: [], replyTo: [],
  receivedAt: '2026-12-15T17:04:00Z', preview: 'See you at the lake.', seen: true, flagged: false, hasAttachment: false,
  pgp: null, mailboxIds: ['a'], text: 'See you at the lake.', hasHtml: false, attachments: [], messageId: [], references: [],
});
const inbox = [mail('m1', eva, 'Photos from the lake'), mail('m2', shop, 'Winter sale'), mail('m3', { name: 'Matus', email: 'matus@box.home.arpa' }, 'Note to self')];
const profile = (name: string, displayName: string) => ({
  name, displayName, pronouns: '', about: 'Keeps the family photos in order', accent: 'violet', accentChosen: true, picture: null, banner: null, role: 'member',
});

interface Saved { name: string; emails: { value: string }[]; matrix?: string }
interface Box { saved: Saved[]; asked: string[] }

/** A box with every app the card reads, and Shop in the book already. */
async function apps(page: Page): Promise<Box> {
  const box: Box = { saved: [], asked: [] };
  const book: object[] = [{ id: 'c9', name: 'Shop', emails: [{ value: 'News@shop.example', label: '' }] }];
  await shellRoutes(page, { ...SHELL_ME, shared: ['mail', 'chat', 'contacts'] });
  await page.route('**/api/profiles', (route) => json(route, 200, { people: [profile('matus', 'Matus'), profile('eva', 'Eva')] }));
  await page.route('**/api/profiles/eva', (route) => {
    const accolades = ['Survived the office printer', 'Climbed Rysy', 'Best soup', 'Ate the last slice'].map((title) => ({ emblem: '🏆', title, note: '' }));
    return json(route, 200, { ...profile('eva', 'Eva'), page: { accolades, words: { title: '', body: '' }, showcases: ['accolades'] } });
  });
  await page.route('**/api/mail', (route) =>
    json(route, 200, {
      address: 'matus@box.home.arpa', name: 'Matus',
      mailboxes: [{ id: 'a', name: 'Inbox', role: 'inbox', parentId: null, total: 2, unread: 0 }],
      people: [{ name: 'eva', displayName: 'Eva', address: eva.email }],
    }),
  );
  await page.route('**/api/mail/messages?*', (route) => json(route, 200, { messages: inbox, total: 2, position: 0 }));
  await page.route('**/api/mail/messages/*', (route) =>
    json(route, 200, inbox.find((m) => route.request().url().endsWith(m.id))),
  );
  await page.route('**/api/mail/with?*', (route) => {
    box.asked.push(new URL(route.request().url()).search);
    return json(route, 200, { address: eva.email, messages: route.request().url().includes('eva') ? [inbox[0]] : [] });
  });
  await page.route('**/api/contacts/suggest?*', (route) =>
    json(route, 200, { contacts: [{ key: 'box:eva', source: 'box', name: 'Eva', emails: [eva.email], matrixId: '@eva:box' }] }),
  );
  await page.route('**/api/chat', (route) => json(route, 200, { serverName: 'box' }));
  await page.route('**/api/chat/rooms?*', (route) =>
    json(route, 200, { rooms: [{ id: '!d:box', name: null, direct: true, at: Date.now() - 60_000 }, { id: '!g:box', name: 'Family', direct: false, at: null }] }),
  );
  await page.route('**/api/forum/people/*', (route) =>
    json(route, 200, { items: [{ kind: 'topic', title: 'Who has the ladder?', excerpt: 'It was in the shed.', url: '/forum/t/4', at: 1_765_000_000 }] }),
  );
  await page.route('**/cloud/api/contacts', (route) => {
    if (route.request().method() !== 'POST') return json(route, 200, { contacts: book });
    const fields = route.request().postDataJSON() as Saved;
    box.saved.push(fields);
    return json(route, 201, { id: 'c1', ...fields });
  });
  return box;
}

async function open(path: string, viewport = { width: 1280, height: 900 }) {
  const context = await browser.newContext({ viewport, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  page.on('console', (line) => {
    if (/Content Security Policy/i.test(line.text())) errors.push(line.text());
  });
  const box = await apps(page);
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, box, errors };
}

const card = (page: Page) => page.getByTestId('person-card');

await check('a sender opens as their small profile with what the two share', async () => {
  const { page, box, errors } = await open('/mail?message=m1');
  assert.equal(new URL(page.url()).search, '', 'the message stays in the address');
  await page.getByTestId('person-name').filter({ hasText: 'Eva' }).click();
  await card(page).getByTestId('profile-card-handle').getByText('@eva').waitFor();
  assert.equal(await card(page).getByTestId('profile-card-name').innerText(), 'Eva');
  const chat = card(page).getByTestId('person-card-chat').getByTestId('person-card-item');
  await chat.first().waitFor();
  assert.equal(await chat.count(), 2);
  assert.equal(await chat.first().getAttribute('href'), '/chat/#/room/!d%3Abox');
  const letter = card(page).getByTestId('person-card-mail').getByTestId('person-card-item');
  await letter.getByText('Photos from the lake').waitFor();
  assert.equal(await letter.getAttribute('href'), '/mail?message=m1');
  const topic = card(page).getByTestId('person-card-forum').getByTestId('person-card-item');
  await topic.getByText('Who has the ladder?').waitFor();
  assert.equal(await topic.getAttribute('href'), '/forum/t/4');
  const proud = card(page).getByTestId('person-card-accolades').getByRole('listitem');
  await proud.first().getByText('Survived the office printer').waitFor();
  assert.equal(await proud.count(), 3, 'the card has room for the first three');
  assert.equal(await card(page).getByTestId('person-card-page').getAttribute('href'), '/people/eva');
  assert.deepEqual(box.asked, ['?address=eva%40box.home.arpa']);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('one press adds them to contacts with their mail and chat address', async () => {
  const { page, box, errors } = await open('/mail?message=m1');
  await page.getByTestId('person-picture').click();
  await card(page).getByTestId('person-card-add').click();
  await card(page).getByTestId('person-card-in-book').waitFor();
  assert.deepEqual(box.saved, [{ name: 'Eva', emails: [{ value: eva.email, label: '' }], matrix: '@eva:box' }]);
  assert.equal(await card(page).getByTestId('person-card-in-book').getAttribute('href'), '/contacts?id=c1');
  await page.keyboard.press('Escape');
  await card(page).waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await page.close();
});

await check('someone from elsewhere shows by address, and is known to be in the book', async () => {
  const { page } = await open('/mail?message=m2');
  await page.getByTestId('person-name').filter({ hasText: 'Shop' }).click();
  await card(page).getByTestId('profile-card-handle').getByText('news@shop.example').waitFor();
  await card(page).getByTestId('person-card-in-book').waitFor();
  assert.equal(await card(page).getByTestId('person-card-in-book').getAttribute('href'), '/contacts?id=c9');
  await card(page).getByText('Nothing in common yet.').waitFor();
  assert.equal(await card(page).getByTestId('person-card-forum').count(), 0);
  await page.close();
});

await check('your own name leads to your profile, with nobody to add', async () => {
  const { page } = await open('/mail?message=m3');
  await page.getByTestId('person-name').filter({ hasText: 'Matus' }).click();
  const edit = card(page).getByRole('link', { name: 'Edit your profile' });
  await edit.waitFor();
  assert.equal(await edit.getAttribute('href'), '/settings/account');
  assert.equal(await card(page).getByTestId('person-card-add').count(), 0);
  assert.equal(await card(page).getByTestId('person-card-mail').count(), 0);
  await page.close();
});

await check('the card fits a phone', async () => {
  const { page } = await open('/mail?message=m1', { width: 360, height: 640 });
  await page.getByTestId('person-name').filter({ hasText: 'Eva' }).click();
  await card(page).getByTestId('person-card-forum').waitFor();
  await page.waitForTimeout(300);
  const drawn = await card(page).boundingBox();
  assert.ok(drawn !== null && drawn.x >= 0 && drawn.x + drawn.width <= 360, `off the side: ${JSON.stringify(drawn)}`);
  assert.ok(drawn.y >= 0 && drawn.y + drawn.height <= 640, `off the page: ${JSON.stringify(drawn)}`);
  await page.close();
});

await browser.close();
await close();
finish();
