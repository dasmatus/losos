/* The code editors of pages, mini-apps and widgets: what they offer while
 * somebody types, what they say of a word and of a mistake. The answers come
 * from backend/code-help-core, whose own tests hold them to the languages;
 * this holds each editor to the answers.
 *
 *   bun tests/code-help.browser.ts */

import type { Locator, Page, Route } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, SHELL_ME } from './harness.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const app = { id: 'u1', name: 'Shopping', summary: '', prompt: '', source: 'function App() {\n  return <Page />;\n}\n', code: null, createdAt: 1, updatedAt: 1 };
const answers: Record<string, unknown> = {
  'setup/claim': { claimed: true },
  me: SHELL_ME,
  state: { mode: 'local', sharing: false },
  status: { state: 'idle', progress: 0, message: '' },
  settings: { hostName: 'mattbox' },
  apps: { available: true, apps: [] },
  pages: { pages: {}, style: null },
  'pages/overview': { id: 'overview', source: '# Home\n', default: '# Home\n', custom: false, defaultChanged: false, history: [] },
  builder: { available: true, model: 'qwen2.5-coder:1.5b', builds: [] },
  'user-apps': { apps: [], limits: { apps: 50, nameChars: 60, sourceBytes: 65536, dataBytes: 1048576 } },
  'user-apps/u1': { app },
  'user-apps/check': { code: null, problems: [] },
};

async function open(path: string): Promise<Page> {
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  await page.route('**/api/**', (route: Route) => {
    const asked = new URL(route.request().url()).pathname.replace(/^\/api\//, '');
    return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(answers[asked] ?? {}) });
  });
  await page.addInitScript(() => window.localStorage.setItem('losos-tour', 'seen'));
  page.setDefaultTimeout(10_000);
  await page.goto(origin + path, { waitUntil: 'networkidle' });
  return page;
}

const editor = (page: Page) => page.locator('.cm-content');
const list = (page: Page) => page.locator('.cm-tooltip-autocomplete');
const row = (page: Page, name: string): Locator =>
  list(page).locator('li').filter({ has: page.locator('.cm-completionLabel').getByText(name, { exact: true }) });

/** Types over everything, one key at a time, as a person does. */
async function type(page: Page, words: string): Promise<void> {
  // Not a click: an open list may lie over the middle of the editor.
  await editor(page).focus();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('Delete');
  await page.keyboard.type(words, { delay: 15 });
}

const names = (page: Page) => list(page).locator('.cm-completionLabel').allTextContents();

async function pageEditor(): Promise<Page> {
  const page = await open('/settings/look');
  await page.getByRole('button', { name: 'Edit Overview' }).click();
  await editor(page).getByText('Home').waitFor();
  return page;
}

async function appEditor(): Promise<Page> {
  const page = await open('/apps/u1/edit');
  await page.getByRole('tab', { name: 'Code' }).click();
  await editor(page).getByText('App').waitFor();
  return page;
}

console.log('admin-ui code help checks');

await check('a page offers its blocks, each with what it shows', async () => {
  const page = await pageEditor();
  await type(page, '# Home\n\nRec');
  await row(page, 'RecentFiles').waitFor();
  assert.equal(await row(page, 'RecentFiles').locator('svg').count(), 1);
  assert.notEqual((await page.locator('.cm-completionInfo').textContent())!.trim(), '');
  await row(page, 'RecentFiles').click();
  await editor(page).getByText('<RecentFiles />').waitFor();
  await type(page, '<Callout type="');
  await row(page, 'warning').waitFor();
  await page.close();
});

await check('ordinary text on a page is left alone', async () => {
  const page = await pageEditor();
  await type(page, 'Ask before you install ');
  await page.waitForTimeout(300);
  assert.equal(await list(page).count(), 0);
  await page.close();
});

await check('a mini-app offers the components, their props and what a list of entries has', async () => {
  const page = await appEditor();
  await type(page, 'function App() {\nconst notes = useCollection("notes");\nreturn <Pa');
  await row(page, 'Page').click();
  await editor(page).getByText('<Page title').waitFor();
  await type(page, 'function App() {\nreturn <Button on');
  await row(page, 'onClick').waitFor();
  await type(page, 'function App() {\nconst notes = useCollection("notes");\nnotes.');
  await row(page, 'items').waitFor();
  assert.ok((await names(page)).includes('add'));
  await page.close();
});

await check('a mistake in a mini-app is underlined where it stands and explained', async () => {
  const page = await appEditor();
  await editor(page).fill('function App() {\n  return <Page>{losos.metrc}</Page>;\n}');
  const flaw = editor(page).locator('.cm-flaw');
  await flaw.getByText('metrc', { exact: true }).waitFor();
  await flaw.hover();
  await page.locator('.cm-describe').getByText('metrc').first().waitFor();
  await editor(page).fill('function App() {\n  return <Page>{losos.lang}</Page>;\n}');
  await flaw.waitFor({ state: 'detached' });
  await editor(page).getByText('lang', { exact: false }).first().waitFor();
  await page.close();
});

await browser.close();
await closeServer();
finish();
