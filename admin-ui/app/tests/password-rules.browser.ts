/* The box's own password rules on the Users pane and where a password is
 * chosen: ready-made rules and one written by hand become a draft, saved
 * with an example password that keeps them; every form for a new password
 * then lists them, ticks them off and holds its button until they are kept.
 *
 *   bun tests/password-rules.browser.ts */

import type { BrowserContext, Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Rule } from '../src/lib/password-rules/types.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const good = 'Salmon-river-42';

interface Box {
  page: Page;
  context: BrowserContext;
  posts: { path: string; body: unknown }[];
}

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

async function open({
  path = '/settings/users',
  rules = [],
  refuse = null,
  viewport = { width: 1280, height: 900 },
}: { path?: string; rules?: Rule[]; refuse?: string | null; viewport?: { width: number; height: number } } = {}): Promise<Box> {
  const context = await browser.newContext({ viewport, locale: 'en-US' });
  const page = await context.newPage();
  const posts: Box['posts'] = [];
  let kept = rules;
  const eva = { name: 'eva', displayName: 'Eva Novak', email: 'eva@mattbox.home.arpa', groups: ['losos-account'], disabled: false };
  const signIn = { twoFactor: false, passwordDays: 0 };
  const answers: Record<string, unknown> = {
    'setup/claim': { claimed: true },
    me: { name: 'jan', displayName: 'Jan', groups: ['losos-admins'], admin: true, spareKey: false, sections: ['account'], standalone: true, shared: [] },
    state: { mode: 'local', sharing: false },
    settings: { hostName: 'mattbox' },
    status: { state: 'idle', progress: 0, message: '' },
    people: { standalone: true, you: 'jan', sections: ['account'], rules: signIn, roles: [], people: [eva] },
    'profiles/jan': { name: 'jan', displayName: 'Jan', pronouns: '', about: '', accent: 'teal', picture: false, banner: false, blocked: false },
    account: {
      name: 'jan', displayName: 'Jan', email: 'jan@mattbox.home.arpa', factors: { app: false, passkeys: [] },
      passwordSetAt: 1790000000, passwordExpiresAt: null, rules: signIn, locked: [],
    },
  };
  await page.route('**/api/**', (route) => {
    const asked = new URL(route.request().url()).pathname.replace(/^\/api\//, '');
    if (route.request().method() !== 'POST') {
      return json(route, 200, asked === 'password-rules' ? { rules: kept } : (answers[asked] ?? {}));
    }
    const body = JSON.parse(route.request().postData() ?? '{}');
    posts.push({ path: asked, body });
    if (asked !== 'people/password-rules') return json(route, 200, {});
    if (refuse !== null) return json(route, 400, { error: refuse });
    kept = body.rules.rules;
    return json(route, 200, { rules: kept });
  });
  await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return { page, context, posts };
}

const unmet = (page: Page, form: string) =>
  page.getByTestId(form).locator('[data-testid="password-rules"] li:not([data-met="true"])').count();

async function pick(page: Page, presets: string[]): Promise<void> {
  await page.getByTestId('password-rules-presets').click();
  const list = page.getByTestId('password-rules-preset-list');
  await list.waitFor();
  for (const sentence of presets) {
    await list.locator('[data-slot="switch"]').filter({ has: page.getByRole('switch', { name: sentence }) }).click();
  }
  await page.getByTestId('password-rules-presets-done').click();
}

console.log('admin-ui password rules checks');

await check('ready-made and written rules are saved with an example that keeps them', async () => {
  const { page, context, posts } = await open();
  const section = page.getByTestId('users-password-rules');
  await section.getByText('No rules of your own yet').waitFor();
  assert.equal(await page.getByTestId('password-rules-save').count(), 0, 'Save with nothing changed');
  await pick(page, ['The digits add up to 25', 'Contains a month of the year']);
  await page.getByTestId('password-rules-new').click();
  assert.ok(await page.getByTestId('password-rule-add').isDisabled(), 'an empty rule can be added');
  await page.getByTestId('password-rule-kind').selectOption('contains');
  await page.getByTestId('password-rule-words').fill('salmon, trout');
  await page.getByTestId('password-rule-number').fill('1');
  await page.getByTestId('password-rule-label').fill('Name a fish');
  await page.getByTestId('password-rule-add').click();
  assert.equal(await page.getByTestId('password-rule').count(), 3);
  const save = page.getByTestId('password-rules-save');
  const example = page.getByTestId('password-rules-example');
  await example.fill(good);
  assert.ok(await save.isDisabled(), 'Save is on with an example that breaks two rules');
  assert.equal(await unmet(page, 'users-password-rules'), 2);
  await example.fill('Salmon-may-997');
  assert.equal(await unmet(page, 'users-password-rules'), 0);
  await save.click();
  await save.waitFor({ state: 'detached' });
  assert.deepEqual(posts.at(-1), {
    path: 'people/password-rules',
    body: {
      rules: {
        rules: [
          { check: { kind: 'digitSum', total: 25 } },
          { check: { kind: 'month' } },
          { label: 'Name a fish', check: { kind: 'contains', any: ['salmon', 'trout'], times: 1 } },
        ],
      },
      example: 'Salmon-may-997',
    },
  });
  // The form below holds the next person to them at once.
  await page.getByTestId('users-form').getByText('Name a fish').waitFor();
  await context.close();
});

await check('a refusal shows, undo drops the draft, and removing the last rule needs no example', async () => {
  const rules: Rule[] = [{ check: { kind: 'digitSum', total: 25 } }];
  const { page, context, posts } = await open({ rules });
  await pick(page, ['Its length is a prime number']);
  await page.getByRole('button', { name: 'Undo changes' }).click();
  assert.equal(await page.getByTestId('password-rule').count(), 1);
  await page.getByRole('button', { name: 'Remove the rule: The digits add up to 25' }).click();
  await page.getByTestId('password-rules-save').click();
  await page.getByTestId('password-rules-save').waitFor({ state: 'detached' });
  assert.deepEqual(posts.at(-1)?.body, { rules: { rules: [] }, example: '' });
  await context.close();
  const no = await open({ rules, refuse: 'a box has at most 30 rules' });
  await no.page.getByRole('button', { name: /^Remove the rule/ }).click();
  await no.page.getByTestId('password-rules-save').click();
  await no.page.getByTestId('password-rules-error').getByText('a box has at most 30 rules').waitFor();
  await no.context.close();
});

const boxRules: Rule[] = [{ check: { kind: 'digitSum', total: 25 } }, { check: { kind: 'avoidsName' } }];

await check('a new person and a forgotten password are held to the rules', async () => {
  const { page, context, posts } = await open({ rules: boxRules });
  const add = page.getByTestId('users-add');
  await page.getByTestId('users-name').fill('ida');
  await page.getByTestId('users-password').fill(good);
  assert.ok(await add.isDisabled(), 'Add is on with a rule broken');
  await page.getByTestId('users-password').fill('Ida-river-997');
  assert.ok(await add.isDisabled(), 'Add is on with the name in the password');
  await page.getByTestId('users-password').fill('Salmon-river-997');
  await add.click();
  await page.waitForFunction(() => (document.querySelector('[data-testid="users-name"]') as HTMLInputElement).value === '');
  assert.equal(posts.at(-1)?.path, 'people');
  await page.getByTestId('users-person').getByRole('button', { name: 'New password' }).click();
  const dialog = page.getByRole('dialog', { name: 'New password for Eva Novak' });
  await dialog.getByLabel('Password', { exact: true }).fill('Eva-in-river-997');
  assert.ok(await dialog.getByRole('button', { name: 'Save' }).isDisabled(), 'Save is on with the name in it');
  await context.close();
});

await check('your own next password is held to the rules, and one only the box can read does not block', async () => {
  const rules: Rule[] = [...boxRules, { check: { kind: 'pattern', regex: '(?P<fish>almon)' } }];
  const { page, context, posts } = await open({ path: '/settings/account', rules });
  const section = page.getByTestId('account-password');
  await section.getByText('The digits add up to 25').waitFor();
  await page.getByTestId('account-new-password').fill(good);
  const save = page.getByTestId('account-password-save');
  assert.ok(await save.isDisabled(), 'Save is on with a rule broken');
  await page.getByTestId('account-new-password').fill('Salmon-river-997');
  await section.getByText('(the box checks this when you save)').waitFor();
  await save.click();
  await page.waitForFunction(() => (document.querySelector('[data-testid="account-new-password"]') as HTMLInputElement).value === '');
  assert.deepEqual(posts.at(-1), { path: 'set-password', body: { password: 'Salmon-river-997' } });
  await context.close();
});

await check('on a phone nothing scrolls sideways', async () => {
  const { page, context } = await open({ rules: boxRules, viewport: { width: 390, height: 844 } });
  await pick(page, ['Its length is a prime number']);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.equal(wide, 0);
  await context.close();
});

await browser.close();
await closeServer();
finish();
