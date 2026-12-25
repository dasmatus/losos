/* Suggestions in documents: in LosOS Notes and LosOS Wiki in links and tags
 * alone, in LosOS Office and LosOS Cloud's text editor in code blocks alone,
 * and in the text itself never. Where they are is decided by
 * backend/code-help-core, which has its own tests; this holds each editor to
 * it.
 *
 *   bun tests/code-help-text.browser.ts */

import type { BrowserContext, Page } from 'playwright';
import assert from './assert.ts';
import { launch, runner, serve, SHELL_ME, shellRoutes } from './harness.ts';
import { entry, json, paperCloud } from './paper-cloud.ts';
import { editor, list, names, nothing, offered } from './suggestion-list.ts';
import { yroom } from './yroom.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const { openCloud, openPaper, closeRooms } = paperCloud(browser, origin);

// CODE_HELP_SHOTS=<dir> keeps a picture of each list.
const shot = async (page: Page, name: string) => {
  if (Bun.env.CODE_HELP_SHOTS) await page.screenshot({ path: `${Bun.env.CODE_HELP_SHOTS}/${name}.png` });
};

const note = (id: number, path: string, tags: string[] = [], aliases: string[] = []) => ({
  id, path, size: 1, mtime: 1, etag: 'e', title: null, aliases, tags, links: [], private: false,
});
const vault = {
  root: 'Notes', name: 'Notes', folderId: 7, canvases: [], folders: ['Garden'],
  notes: [note(77, 'Today.md'), note(78, 'Garden/Compost.md', ['garden/beds', 'todo'], ['Heap']), note(79, 'Garden/Tomatoes.md')],
  files: [{ id: 80, path: 'Garden/bed plan.png', mime: 'image/png', size: 1 }],
};
const texts: Record<string, string> = { 'Notes/Today.md': 'Hello', 'Notes/Garden/Compost.md': '# Layers\n\n## Green and brown\n' };

const cloudNotes = (context: BrowserContext) =>
  context.route(/\/cloud\/api\/(notes\/(vault|root)|files\/content)/, (route) => {
    const url = new URL(route.request().url());
    if (url.pathname.endsWith('/vault')) return json(route, 200, vault);
    if (url.pathname.endsWith('/root')) return json(route, 200, { root: null });
    return route.fulfill({ status: 200, contentType: 'text/markdown', headers: { etag: 'e' }, body: texts[url.searchParams.get('path') ?? ''] ?? '' });
  });

async function openNote() {
  const room = yroom('Hello');
  const opened = await openCloud('/cloud/notes?vault=Notes&note=Today.md&view=edit', { byId: { 77: entry(77, 'Notes/Today.md', 'text/markdown') }, room, routes: async (context) => void (await cloudNotes(context)) });
  await editor(opened.page).getByText('Hello').waitFor();
  return { ...opened, room };
}

async function openMarkdown(path: string) {
  const room = yroom('Hello');
  const opened = await openCloud(path, { byId: { 77: entry(77, 'README.md', 'text/markdown') }, room, routes: async (context) => void (await cloudNotes(context)) });
  await editor(opened.page).getByText('Hello').waitFor();
  return { ...opened, room };
}

console.log('admin-ui code help in documents');

await check('a note offers notes, headings and tags in links and tags alone', async () => {
  const { page, context, errors, room } = await openNote();
  await offered(page, 'Turn the [[', 'Compost');
  assert.deepEqual((await names(page)).sort(), ['Compost', 'Heap', 'Today', 'Tomatoes', 'bed plan.png']);
  await shot(page, 'notes-link');
  await page.keyboard.type('Comp');
  await page.waitForTimeout(150);
  await page.keyboard.press('Enter');
  await editor(page).getByText('Turn the [[Compost]]').waitFor();
  await offered(page, '[[Compost#', 'Green and brown');
  await shot(page, 'notes-heading');
  await offered(page, 'Water them #', 'garden/beds');
  await shot(page, 'notes-tag');
  await page.keyboard.type('gar');
  await page.waitForTimeout(150);
  await page.keyboard.press('Tab');
  await editor(page).getByText('Water them #garden/beds').waitFor();
  for (const words of ['Compost and the tod', '# Head', '<di', '```js\nlosos.', '```\n[[']) await nothing(page, words);
  assert.deepEqual(errors, []);
  room.close();
  await context.close();
});

await check('a wiki page offers the pages from its own folder and the tags of the space', async () => {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US', colorScheme: 'light' });
  const page = await context.newPage();
  await shellRoutes(page, SHELL_ME);
  const pages = ['Guides', 'Guides/Kernel', 'Guides/Getting-started', 'Home'];
  const at = { sha: 'c', date: '2026-10-21T09:00:00Z', author: 'M', subject: 'Update' };
  await page.route('**/repos/api/v1/**', (route) => {
    const url = new URL(route.request().url());
    const path = decodeURIComponent(url.pathname);
    if (path.endsWith('/user')) return json(route, 200, { id: 1, login: 'notshared', full_name: 'M' });
    if (path.endsWith('/wiki/search')) {
      const hit = { owner: 'notshared', repo: 'garden', page: 'Home', title: 'Home', line: 1, text: 'Ask first #kernel/config', html_url: '' };
      return json(route, 200, { hits: '#kernel/config'.startsWith(url.searchParams.get('q') ?? '') ? [hit] : [] });
    }
    if (path.endsWith('/wiki')) {
      const shown = pages.map((name) => ({ name, title: name, path: `${name}.md`, size: 1 }));
      return json(route, 200, { exists: true, writable: true, clone_url: '', branch: 'main', home: 'Home', updated: at, pages: shown });
    }
    const name = path.split('/wiki/pages/')[1] ?? 'Home';
    return json(route, 200, { name, title: name, path: `${name}.md`, sha: 'a', commit: 'd', text: 'Hello', updated: at, history: [], sidebar: null, sidebar_page: null, footer: null, footer_page: null });
  });
  await page.goto(`${origin}/wikis/notshared/garden/Guides/Kernel`);
  await page.locator('[data-wiki-edit]').click();
  await editor(page).getByText('Hello').waitFor();
  await offered(page, 'See [[', 'Guides/Getting started');
  await shot(page, 'wiki-link');
  await page.keyboard.type('Get');
  await page.waitForTimeout(150);
  await page.keyboard.press('Enter');
  await editor(page).getByText('See [[Getting started]]', { exact: true }).waitFor();
  await page.keyboard.type(' or [[Hom');
  await list(page).getByText('Home', { exact: true }).waitFor();
  await page.keyboard.press('Enter');
  await editor(page).getByText('See [[Getting started]] or [[../Home|Home]]', { exact: true }).waitFor();
  await offered(page, 'Build it #ker', 'kernel/config');
  await shot(page, 'wiki-tag');
  for (const words of ['Getting sta', '# Gui', '<di', '```js\nlosos.']) await nothing(page, words);
  await context.close();
});

for (const [name, path] of [['LosOS Office', '/cloud/office/77'], ["LosOS Cloud's text editor", '/cloud/edit/77']] as const) {
  await check(`Markdown in ${name} offers the language of a code block, and nothing else`, async () => {
    const { page, context, errors, room } = await openMarkdown(path);
    await offered(page, 'Hi\n\n```j', 'jsx');
    await offered(page, 'Hi\n\n```js\nconst day = await losos.', 'metric');
    await shot(page, path.includes('office') ? 'markdown-script' : 'text-script');
    await page.keyboard.type('met');
    await page.waitForTimeout(150);
    await page.keyboard.press('Enter');
    await list(page).getByText('uptime.days', { exact: true }).first().waitFor();
    await offered(page, '```css\na { back', 'background-color');
    await offered(page, '```html\n<butt', 'button');
    for (const words of ['See [[', 'A tag #', 'losos.', '<butt', '```python\nlosos.']) await nothing(page, words);
    assert.deepEqual(errors, []);
    room.close();
    await context.close();
  });
}

await check('a document offers the language of a code block, and nothing else', async () => {
  const { page, context, errors, room } = await openPaper('Clock.paper', 'Hello\n\n```js\nlet day = 1;\n```\n');
  const code = page.locator('.ProseMirror pre');
  await code.click();
  await page.keyboard.press('End');
  await page.keyboard.type(' await losos.', { delay: 15 });
  await list(page).getByText('metric', { exact: true }).waitFor();
  await page.keyboard.type('m', { delay: 15 });
  await page.waitForTimeout(200);
  await shot(page, 'paper-script');
  assert.equal((await names(page))[0], 'metric');
  await page.keyboard.press('Tab');
  await list(page).getByText('uptime.days', { exact: true }).first().waitFor();
  await page.keyboard.press('Escape');
  assert.equal(await list(page).count(), 0);
  await code.getByText('await losos.metric("")').waitFor();
  await list(page).waitFor({ state: 'detached' });
  await page.keyboard.press('Control+Space');
  await page.keyboard.type('uptime.da', { delay: 15 });
  await page.waitForTimeout(200);
  await page.keyboard.press('Enter');
  await page.waitForFunction(() => document.querySelector('.ProseMirror pre')?.textContent?.includes('losos.metric("uptime.days")'));
  await page.locator('.ProseMirror p').first().click();
  for (const words of [' losos.', ' [[', ' #']) {
    await page.keyboard.type(words, { delay: 15 });
    await page.waitForTimeout(300);
    assert.equal(await list(page).count(), 0, words);
  }
  assert.deepEqual(errors, []);
  room.close();
  await context.close();
});

closeRooms();
await browser.close();
await closeServer();
finish();
