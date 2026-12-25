/* The box's own password rules on the Users pane and where a password is
 * chosen: rules written in the editor or copied from the examples are a
 * draft, saved with an example password that keeps them; every form for a
 * new password then lists them, ticks them off and holds its button until
 * they are kept. The page judges with the code lososd runs, as WebAssembly.
 *
 *   bun tests/password-rules.browser.ts */

import type { Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { opener } from './password-rules-box.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const open = opener(browser, origin);
const good = 'Salmon-river-42';
const digits = 'rule "The digits add up to 25" {\n  let sum = 0;\n  for one in password.find_all("[0-9]") { sum += one.parse_int(); }\n  sum == 25\n}\n';
const noName = 'rule "No sign-in name" { !password.has(name) }\n';

const unmet = (page: Page, form: string) =>
  page.getByTestId(form).locator('[data-testid="password-rules"] li:not([data-met="true"])').count();

const editor = (page: Page) => page.getByTestId('users-password-rules').locator('.cm-content');

async function write(page: Page, script: string): Promise<void> {
  await editor(page).fill(script);
}

async function pick(page: Page, sentences: string[]): Promise<void> {
  await page.getByTestId('password-rules-examples').click();
  const list = page.getByTestId('password-rules-example-list');
  for (const sentence of sentences) await list.getByRole('button', { name: `Add the rule: ${sentence}`, exact: true }).click();
  await page.getByTestId('password-rules-examples-done').click();
}

console.log('admin-ui password rules checks');

await check('rules written and copied are saved with an example that keeps them', async () => {
  const { page, context, posts } = await open();
  const section = page.getByTestId('users-password-rules');
  await section.getByText('No rules of your own yet').waitFor();
  assert.equal(await page.getByTestId('password-rules-save').count(), 0, 'Save with nothing changed');
  await page.getByTestId('password-rules-new').click();
  await write(page, 'rule "Name a fish" { password.has(["salmon", "trout"]) }');
  await pick(page, ['The digits add up to 25', 'Contains a month of the year']);
  const save = page.getByTestId('password-rules-save');
  const example = page.getByTestId('password-rules-example');
  await example.fill(good);
  await section.getByText('Contains a month of the year', { exact: true }).waitFor();
  assert.ok(await save.isDisabled(), 'Save is on with an example that breaks two rules');
  assert.equal(await unmet(page, 'users-password-rules'), 2);
  await example.fill('Salmon-may-997');
  assert.equal(await unmet(page, 'users-password-rules'), 0);
  await save.click();
  await save.waitFor({ state: 'detached' });
  const sent = posts.at(-1) as { path: string; body: { script: string; example: string } };
  assert.equal(sent.path, 'people/password-rules');
  assert.equal(sent.body.example, 'Salmon-may-997');
  const sentences = [...sent.body.script.matchAll(/^rule "(.*)" \{/gm)].map((rule) => rule[1]);
  assert.deepEqual(sentences, ['Name a fish', 'The digits add up to 25', 'Contains a month of the year']);
  // The form below holds the next person to them at once.
  await page.getByTestId('users-form').getByText('Name a fish').waitFor();
  await context.close();
});

await check('a mistake is named with its line and holds Save', async () => {
  const { page, context } = await open({ script: noName });
  const flaw = page.getByTestId('password-rules-flaw');
  const save = page.getByTestId('password-rules-save');
  for (const [script, says] of [
    [`${noName}rule "Long" { password.len( }`, 'Line 2: '],
    ['rule "Long" {\n  password.lenght() > 2\n}', 'Line 2: there is no lenght'],
    ['rule "Long" { password.len() }', 'has to end in something true or false'],
    ['rule "Long" { loop {} }', 'too many steps'],
  ]) {
    await write(page, script);
    await flaw.filter({ hasText: says }).waitFor();
    assert.ok(await save.isDisabled(), `Save is on with: ${script}`);
  }
  await write(page, noName);
  await flaw.waitFor({ state: 'detached' });
  await context.close();
});

await check('every example shows its rule', async () => {
  const { page, context } = await open();
  await page.getByTestId('password-rules-examples').click();
  const rows = page.getByTestId('password-rules-example-list').locator('[data-example]');
  await rows.first().waitFor();
  const texts = await rows.locator('pre').allTextContents();
  assert.equal(texts.length, 19);
  for (const text of texts) assert.ok(/^rule ".+" \{\n[^]+\n\}$/.test(text), `not a rule: ${text}`);
  await context.close();
});

await check('undo drops the draft, no rules need no example, and a refusal shows', async () => {
  const { page, context, posts } = await open({ script: digits });
  await pick(page, ['Its length is a prime number']);
  await page.getByRole('button', { name: 'Undo changes' }).click();
  await page.getByTestId('password-rules-save').waitFor({ state: 'detached' });
  await write(page, '');
  await page.getByTestId('password-rules-save').click();
  await page.getByTestId('users-password-rules').getByText('No rules of your own yet').waitFor();
  assert.deepEqual(posts.at(-1)?.body, { script: '', example: '' });
  await context.close();
  const no = await open({ script: digits, refuse: 'the rules are at most 64 KiB' });
  await write(no.page, '');
  await no.page.getByTestId('password-rules-save').click();
  await no.page.getByTestId('password-rules-error').getByText('the rules are at most 64 KiB').waitFor();
  await no.context.close();
});

const script = digits + noName;

await check('a new person and a forgotten password are held to the rules', async () => {
  const { page, context, posts } = await open({ script });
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

await check('your own next password is held to the rules, and rules this page cannot read do not block', async () => {
  const { page, context, posts } = await open({ path: '/settings/account', script });
  const section = page.getByTestId('account-password');
  await section.getByText('The digits add up to 25').waitFor();
  await page.getByTestId('account-new-password').fill(good);
  const save = page.getByTestId('account-password-save');
  assert.ok(await save.isDisabled(), 'Save is on with a rule broken');
  await page.getByTestId('account-new-password').fill('Salmon-river-997');
  await save.click();
  await page.waitForFunction(() => (document.querySelector('[data-testid="account-new-password"]') as HTMLInputElement).value === '');
  assert.deepEqual(posts.at(-1), { path: 'set-password', body: { password: 'Salmon-river-997' } });
  await context.close();
  const newer = await open({ path: '/settings/account', script: 'rule "Newer" { password.sings() }' });
  await newer.page.getByTestId('account-new-password').fill(good);
  await newer.page.getByText('(the box checks this when you save)').waitFor();
  assert.ok(await newer.page.getByTestId('account-password-save').isEnabled());
  await newer.context.close();
});

await check('a read that failed is asked again, never shown as no rules', async () => {
  const down = { now: true };
  const { page, context } = await open({ script, down });
  await page.getByTestId('users-add').waitFor();
  assert.equal(await page.getByTestId('users-password-rules').count(), 0, 'rules can be edited before they are known');
  down.now = false;
  await editor(page).waitFor();
  await context.close();
});

await check('the draft holds still while it is saved', async () => {
  let answer = () => {};
  const held = new Promise<void>((done) => (answer = done));
  const { page, context } = await open({ script, held });
  await write(page, noName);
  await page.getByTestId('password-rules-example').fill('Salmon-river-1');
  await page.getByTestId('password-rules-save').click();
  await page.locator('[data-testid="password-rules-examples"]:disabled').waitFor();
  assert.equal(await editor(page).getAttribute('contenteditable'), 'false');
  answer();
  await page.locator('[data-testid="password-rules-examples"]:enabled').waitFor();
  assert.equal((await editor(page).innerText()).trim(), noName.trim());
  await context.close();
});

await check('on a phone nothing scrolls sideways', async () => {
  const { page, context } = await open({ script, viewport: { width: 390, height: 844 } });
  await pick(page, ['Its length is a prime number']);
  const wide = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  assert.equal(wide, 0);
  await context.close();
});

await browser.close();
await closeServer();
finish();
