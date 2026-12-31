/* A person's profile page at /people/<name> (src/people/page/): the
 * accolades and words they put on it, arranging its parts, and how a
 * reader sees it. The real dist/ bundle under the appliance CSP, with a
 * stub that keeps the page as lososd does. */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, shellRoutes, SHELL_ME } from './harness.ts';

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Kept { accolades: { emblem: string; title: string; note: string }[]; words: { title: string; body: string }; showcases: string[] }
const blank = (): Kept => ({ accolades: [], words: { title: '', body: '' }, showcases: ['accolades', 'words', 'forum', 'repos'] });
const evas: Kept = {
  accolades: [
    { emblem: '🖨️', title: 'Survived the office printer', note: 'Three paper jams, no casualties.' },
    { emblem: '🏔️', title: 'Climbed Rysy in the rain', note: '' },
    { emblem: '🦆', title: 'Rubber duck of the year', note: '' },
    { emblem: '🍰', title: 'Ate the last slice', note: '' },
  ],
  words: { title: 'Now growing', body: 'Beans.\nMore beans.' },
  showcases: ['words', 'accolades', 'forum'],
};
const profile = (name: string, displayName: string, page: Kept) => ({
  name, displayName, pronouns: '', about: '', accent: 'violet', accentChosen: true, picture: null, banner: null, role: 'member', page,
});

async function open(path: string, mine: Kept = blank(), viewport = { width: 1280, height: 900 }, locked: string[] = []) {
  const context = await browser.newContext({ viewport, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  const saved: Partial<Kept>[] = [];
  page.on('pageerror', (error) => errors.push(String(error)));
  page.on('console', (line) => {
    if (/Content Security Policy/i.test(line.text())) errors.push(line.text());
  });
  await shellRoutes(page, { ...SHELL_ME, shared: ['contacts'], locked });
  const people = () => [profile(SHELL_ME.name, 'Matus', mine), profile('eva', 'Eva', evas)];
  await page.route('**/api/profiles', (route) => json(route, 200, { people: people() }));
  await page.route('**/api/profiles/*', (route) => {
    const found = people().find((person) => route.request().url().endsWith(`/${person.name}`));
    return found === undefined ? json(route, 404, { error: 'no account' }) : json(route, 200, found);
  });
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/status', (route) => json(route, 200, { state: 'idle', progress: 0, message: '' }));
  await page.route('**/api/settings', (route) =>
    json(route, 200, { sharingMyStorage: false, hostName: 'mattbox', clusterEnable: false, shareCompute: false, computeWindowStart: '23:00', computeWindowEnd: '07:00' }),
  );
  await page.route('**/api/account', (route) =>
    json(route, 200, { name: SHELL_ME.name, displayName: 'Matus', factors: { app: false, passkeys: [] }, passwordSetAt: null, passwordExpiresAt: null, rules: { twoFactor: false, passwordDays: 0 }, locked }),
  );
  await page.route('**/api/account/page', (route) => {
    const change = route.request().postDataJSON() as Partial<Kept>;
    if (change.accolades?.some((one) => one.title === 'Refused')) return json(route, 400, { error: 'the box said no' });
    saved.push(change);
    Object.assign(mine, change);
    return json(route, 200, people()[0]);
  });
  await page.route('**/api/contacts/suggest?*', (route) => json(route, 200, { contacts: [{ key: 'box:eva', source: 'box', name: 'Eva', emails: [] }] }));
  await page.route('**/cloud/api/contacts', (route) => json(route, 200, { contacts: [] }));
  await page.route('**/api/forum/people/*', (route) =>
    json(route, 200, [{ kind: 'topic', title: 'Who has the ladder?', excerpt: 'It was in the shed.', url: '/forum/t/4', at: 1_765_000_000 }]),
  );
  await page.route('**/repos/api/v1/user/repos', (route) => json(route, 200, []));
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, errors, saved };
}

const order = (page: Page) => page.getByTestId('showcases').getByRole('region').evaluateAll((all) => all.map((one) => one.getAttribute('data-testid')));

await check('a reader sees the parts in the order their owner gave them', async () => {
  const { page, errors } = await open('/people/eva');
  await page.getByTestId('showcase-forum').getByText('Who has the ladder?').waitFor();
  assert.deepEqual(await order(page), ['showcase-words', 'showcase-accolades', 'showcase-forum']);
  assert.equal(await page.getByTestId('accolade').count(), 4);
  await page.getByRole('heading', { name: 'Now growing' }).waitFor();
  await page.getByTestId('person-card-add').waitFor();
  assert.equal(await page.getByTestId('profile-arrange').count(), 0, 'a reader arranges nothing');
  await page.getByRole('button', { name: 'Report' }).click();
  await page.getByTestId('report-dialog').waitFor();
  assert.deepEqual(errors, []);
  await page.close();
});

await check('an accolade is written with its emoji, and put first', async () => {
  const { page, errors, saved } = await open(`/people/${SHELL_ME.name}?edit`);
  await page.getByTestId('accolade-add').click();
  await page.getByTestId('accolade-title').fill('Fastest rebuild');
  await page.getByTestId('accolade-emblem').click();
  await page.getByRole('searchbox').or(page.locator('[data-slot=popover-content] input')).first().fill('duck');
  await page.locator('[data-slot=popover-content]').getByRole('gridcell').or(page.locator('[data-slot=popover-content] button', { hasText: '🦆' })).first().click();
  await page.getByTestId('accolade-note').fill('Four hours\nflat.');
  await page.getByTestId('accolade-save').click();
  await page.getByTestId('accolade-dialog').waitFor({ state: 'detached' });
  assert.deepEqual(saved[0], { accolades: [{ emblem: '🦆', title: 'Fastest rebuild', note: 'Four hours flat.' }] });
  await page.getByTestId('accolade-add').click();
  await page.getByTestId('accolade-title').fill('Best soup');
  await page.getByTestId('accolade-save').click();
  await page.getByTestId('accolade').filter({ hasText: 'Best soup' }).getByRole('button', { name: 'Move Best soup up' }).click();
  await page.getByTestId('accolade').first().getByText('Best soup').waitFor();
  await page.getByRole('button', { name: 'Delete Fastest rebuild' }).click();
  await page.getByTestId('accolade').filter({ hasText: 'Fastest rebuild' }).waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await page.close();
});

await check('a refused accolade stays in the dialog to be fixed', async () => {
  const { page } = await open(`/people/${SHELL_ME.name}?edit`);
  await page.getByTestId('accolade-add').click();
  await page.getByTestId('accolade-title').fill('Refused');
  await page.getByTestId('accolade-save').click();
  await page.getByText('the box said no').first().waitFor();
  assert.equal(await page.getByTestId('accolade-title').inputValue(), 'Refused');
  await page.close();
});

await check('the parts of a page move, hide and come back', async () => {
  const { page, saved } = await open(`/people/${SHELL_ME.name}`);
  await page.getByTestId('profile-arrange').click();
  await page.getByRole('button', { name: 'Move Forum up' }).click();
  await page.waitForFunction(() => document.querySelectorAll('[data-testid^=showcase-]')[1]?.getAttribute('data-testid') === 'showcase-forum');
  assert.deepEqual(saved[0], { showcases: ['accolades', 'forum', 'words', 'repos'] });
  await page.getByRole('button', { name: 'Hide Repositories' }).click();
  await page.getByTestId('showcase-add-repos').click();
  await page.getByTestId('showcase-repos').waitFor();
  await page.getByTestId('words-title').fill('Now reading');
  await page.getByTestId('words-body').fill('The handbook.');
  await page.getByTestId('words-save').click();
  await page.getByTestId('profile-arrange').click();
  await page.getByTestId('showcase-words').getByText('The handbook.').waitFor();
  await page.getByTestId('showcase-repos').waitFor({ state: 'detached' });
  assert.deepEqual(await order(page), ['showcase-forum', 'showcase-words'], 'empty parts stay off the page');
  await page.close();
});

await check('an address with nobody behind it says so', async () => {
  const { page } = await open('/people/nobody');
  await page.getByText('Nobody on this box is called nobody.').waitFor();
  await page.close();
});

await check('your name in the sidebar and Your account both lead to your page', async () => {
  const { page, errors } = await open('/settings/account');
  const own = `/people/${SHELL_ME.name}`;
  await page.getByTestId('profile-arrange-link').click();
  await page.getByTestId('accolade-add').waitFor();
  assert.equal(new URL(page.url()).pathname, own);
  await page.goto(`${origin}/`, { waitUntil: 'networkidle' });
  await page.getByTestId('signed-in-as').click();
  await page.getByRole('menuitem', { name: 'Your profile' }).click();
  await page.getByTestId('profile-arrange').waitFor();
  assert.equal(new URL(page.url()).pathname, own);
  assert.deepEqual(errors, []);
  await page.close();
});

await check('someone a sign-in rule holds is offered no page they cannot open', async () => {
  const { page } = await open('/settings/account', blank(), undefined, ['password']);
  await page.getByTestId('profile-card').waitFor();
  assert.equal(await page.getByTestId('profile-arrange-link').count(), 0);
  await page.getByTestId('signed-in-as').click();
  await page.locator('[data-slot=person-menu]').waitFor();
  assert.equal(await page.getByTestId('person-menu-profile').count(), 0);
  await page.close();
});

await check('the page fits a phone, arranged or not', async () => {
  for (const path of ['/people/eva', `/people/${SHELL_ME.name}?edit`]) {
    const { page } = await open(path, structuredClone(evas), { width: 360, height: 740 });
    await page.getByTestId('accolade').first().waitFor();
    const wide = await page.evaluate(() => document.documentElement.scrollWidth);
    assert.ok(wide <= 360, `${path} is ${wide} px wide`);
    await page.close();
  }
});

await browser.close();
await close();
finish();
