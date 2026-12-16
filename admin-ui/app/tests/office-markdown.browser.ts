/* Markdown documents and presentations in LosOS Office
 * (src/cloud/office/markdown/), inside LosOS Cloud.
 *
 * What is checked (a new document is a .paper, tests/paper.browser.ts): a
 * .md opens at /cloud/office/<id> as LosOS's own editor, never in an
 * embedded legacy editor, under the Office bar with the name, Markdown and
 * the saved state; the formatting bar writes what Obsidian and GitHub read
 * for each of its buttons, takes a mark off again, shows the cursor's bold and
 * heading as pressed, and the read side draws the result with the notes
 * renderer; a file with `slides: true` is a presentation, with its slides
 * in a strip, the slide the cursor is in beside the text, its text centred
 * and its picture on the right, and it plays full screen with the arrows
 * and Escape; a deck longer than the window scrolls inside that strip and
 * does not grow the page; the right-click menu of a .md offers Office; and
 * none of it adds to the policy violations a plain load logs.
 *
 * The shared editor's WebSocket has no box here, so it stays offline and
 * the text is what is typed; the routes are stubbed with page.route(). */

import type { Page, Route } from 'playwright';
import assert from './assert.ts';
import { box, launch, runner, serve, stash } from './harness.ts';

declare global {
  interface Window {
    __violations: string[];
  }
}

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

const PNG = Uint8Array.fromBase64('iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAFklEQVR4nGNk+M/AwMDAxMDAwMDAAAAiHgMBvU2hBwAAAABJRU5ErkJggg==');
const PNG_FILE = await stash('picture.png', PNG);

const entry = (id: number, path: string, mime = 'text/markdown') => ({
  id,
  path,
  name: path.split('/').pop(),
  dir: false,
  size: 1,
  mtime: 1,
  etag: 'x',
  mime,
  favorite: false,
});

type Entry = ReturnType<typeof entry>;

interface CloudOptions {
  files?: Entry[];
  taken?: string[];
  byId?: Record<number, Entry>;
}

/* LosOS Cloud with a folder holding `taken` names already. Every PUT is
 * kept in `made`, with its body. */
async function openCloud(path: string, { files = [], taken = [], byId = {} }: CloudOptions = {}) {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US', colorScheme: 'dark' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  const made: { path: string; ifNew: string | null; body: string | null; entry: Entry }[] = [];
  let next = 500;
  await page.route('**/cloud/api/**', async (route: Route) => {
    const req = route.request();
    const url = new URL(req.url());
    const p = url.pathname.slice('/cloud/api'.length);
    if (p === '/me') return json(route, 200, { login: 'matus', name: 'Matus', email: '', used: 1e9, free: 9e9, product: 'LosOS Cloud' });
    if (p === '/files') return json(route, 200, { folder: { ...entry(1, ''), dir: true }, entries: files });
    if (p === '/files/content' && req.method() === 'PUT') {
      const at = url.searchParams.get('path')!;
      if (taken.includes(at)) return json(route, 409, { code: 'exists', error: 'exists' });
      const e = entry(next++, at);
      made.push({ path: at, ifNew: url.searchParams.get('ifNew'), body: req.postData(), entry: e });
      byId[e.id] = e;
      return json(route, 201, e);
    }
    if (p === '/files/content') return route.fulfill({ status: 200, contentType: 'image/png', path: PNG_FILE });
    const m = /^\/files\/by-id\/(\d+)$/.exec(p);
    if (m) return byId[Number(m[1])] ? json(route, 200, byId[Number(m[1])]) : json(route, 404, { code: 'notFound', error: 'no' });
    if (p === '/collab/doc') {
      const id = url.searchParams.get('file');
      return json(route, 200, {
        name: byId[Number(id)]?.name ?? 'x',
        owner: 'matus',
        box: 'mattbox.local',
        perm: 'edit',
        remote: false,
        me: { name: 'Matus', address: 'matus@mattbox.local' },
      });
    }
    if (p === '/notes/root') return json(route, 200, { root: null });
    if (p === '/notes/vault') {
      return json(route, 200, {
        root: '',
        name: 'Files',
        folderId: 1,
        notes: [],
        canvases: [],
        files: [{ id: 9, path: 'tomato.png', mime: 'image/png', size: 70 }],
        folders: [],
      });
    }
    if (p === '/office/open') return json(route, 500, { error: 'no embedded editor' });
    return json(route, 200, {});
  });
  // The shared editor's socket meets a plain page, so it stays offline.
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
  });
  await page.goto(origin + path);
  return { page, context, errors, made };
}

const violations = (page: Page): Promise<string[]> => page.evaluate(() => [...new Set(window.__violations)].sort());
type CodeMirrorHost = Element & {
  cmView?: { view?: { state: { doc: { toString(): string } } } };
};
const text = (page: Page): Promise<string> =>
  page.locator('.cm-content').evaluate((el: CodeMirrorHost) =>
    el.cmView?.view?.state.doc.toString() ?? [...el.querySelectorAll('.cm-line')].map((l) => l.textContent).join('\n'));
const bar = (page: Page) => page.getByTestId('md-toolbar');
const tool = (page: Page, name: string) => bar(page).getByRole('button', { name, exact: true });

/** Opens a Markdown file as LosOS Cloud would, and waits for its editor. */
async function openDoc(name: string, extra: CloudOptions = {}) {
  const byId = { 77: entry(77, name) };
  const opened = await openCloud('/cloud/office/77', { byId, ...extra });
  await opened.page.locator('[data-markdown-office]').waitFor();
  await opened.page.locator('.cm-content').waitFor();
  // Offline is "loaded" enough to type: the bar waits for a live line,
  // so a test without a box lifts the wait by reporting it.
  return opened;
}

async function type(page: Page, value: string) {
  await page.locator('.cm-content').click();
  await page.keyboard.press('Control+A');
  await page.keyboard.press('Delete');
  await page.keyboard.insertText(value);
}

/** Selects the whole text, as a person does before pressing a button. */
async function selectAll(page: Page) {
  await page.locator('.cm-content').focus();
  await page.keyboard.press('Control+A');
}

/** Puts the cursor at the end of the text. */
async function toEnd(page: Page) {
  await page.locator('.cm-content').focus();
  await page.keyboard.press('Control+End');
}

/** Puts the cursor at the end of the line that reads `line`. */
async function caretOn(page: Page, line: string) {
  await page.locator('.cm-line', { hasText: line }).first().click();
  await page.keyboard.press('End');
}

let BASELINE: string[] = [];
{
  const { page, context } = await openCloud('/cloud/files');
  await page.waitForTimeout(400);
  BASELINE = await violations(page);
  await context.close();
}

console.log('office markdown checks');

await check('the bar writes Obsidian and GitHub Markdown, and the read side draws it', async () => {
  const { page, context, errors } = await openDoc('Plan.md');
  // Offline the editor still takes typing; the bar is live once the editor is.
  await type(page, 'word');
  await page.waitForFunction(() => !((document.querySelector('[data-testid=md-toolbar] [data-action=bold]') as HTMLButtonElement | null)?.disabled), undefined, { timeout: 5000 }).catch(() => {});
  const cases: [string, string][] = [
    ['Bold', '**word**'],
    ['Italic', '*word*'],
    ['Strikethrough', '~~word~~'],
    ['Highlight', '==word=='],
    ['Code', '`word`'],
    ['Subscript', '<sub>word</sub>'],
    ['Superscript', '<sup>word</sup>'],
    ['Key', '<kbd>word</kbd>'],
    ['Hidden comment', '%%word%%'],
    ['Formula in the line', '$word$'],
    ['Bulleted list', '- word'],
    ['Numbered list', '1. word'],
    ['Task list', '- [ ] word'],
    ['Quote', '> word'],
    ['Link to a note', '[[word]]'],
    ['Embed a note or file', '![[word]]'],
    ['Tag', '#word'],
    ['Link', '[word](https://)'],
    ['Picture', '![word](picture.png)'],
  ];
  for (const [name, want] of cases) {
    await type(page, 'word');
    await selectAll(page);
    await tool(page, name).click();
    assert.equal(await text(page), want, name);
  }
  // A mark already there comes off again.
  await type(page, 'word');
  await selectAll(page);
  await tool(page, 'Bold').click();
  assert.equal(await tool(page, 'Bold').getAttribute('aria-pressed'), 'true');
  await tool(page, 'Bold').click();
  assert.equal(await text(page), 'word');
  // Blocks land on lines of their own.
  for (const [name, want] of [
    ['Code block', /^word\n\n```\ncode\n```$/],
    ['Formula on its own', /^word\n\n\$\$\nE = mc\^2\n\$\$$/],
    ['Table', /^word\n\n\| Column 1 \| Column 2 \|\n\| --- \| --- \|\n\| {2}\| {2}\|$/],
    ['Folded section', /^word\n\n<details>\n<summary>More<\/summary>\n\ntext\n\n<\/details>$/],
    ['Line across', /^word\n\n---$/],
    ['Footnote', /^word\[\^1\]\n\n\[\^1\]: The footnote$/],
    ['Block link target', /^word \^[0-9a-f]{6}$/],
    ['Properties', /^---\ntags: \n---\n\nword$/],
  ] as [string, RegExp][]) {
    await type(page, 'word');
    await toEnd(page);
    await tool(page, name).click();
    assert.match(await text(page), want, name);
  }
  // Headings from the list, and back to text.
  await type(page, 'word');
  await bar(page).getByLabel('Paragraph style').selectOption('2');
  assert.equal(await text(page), '## word');
  assert.equal(await bar(page).getByLabel('Paragraph style').inputValue(), '2');
  await bar(page).getByLabel('Paragraph style').selectOption('0');
  assert.equal(await text(page), 'word');
  // Callouts, GitHub's alerts and Obsidian's.
  await type(page, 'word');
  await selectAll(page);
  await bar(page).getByLabel('Callout').selectOption('warning');
  assert.equal(await text(page), '> [!warning]\n> word');

  // The read side is the notes renderer.
  await type(page, '# Plan\n\n**bold** ==marked== [[Missing]] #garden\n\n> [!tip] Water\n> Every morning\n\n- [x] done\n\n$x^2$');
  const read = page.getByTestId('md-read');
  await read.locator('h1', { hasText: 'Plan' }).waitFor();
  await read.locator('strong', { hasText: 'bold' }).waitFor();
  await read.locator('mark', { hasText: 'marked' }).waitFor();
  await read.locator('a.wikilink.is-unresolved', { hasText: 'Missing' }).waitFor();
  await read.locator('a.tag', { hasText: '#garden' }).waitFor();
  await read.locator('.callout[data-callout="tip"]').waitFor();
  await read.locator('input.task-box[checked]').waitFor();
  await read.locator('math').first().waitFor();
  // Write and Read take the whole width.
  await page.getByRole('radio', { name: 'Read' }).or(page.locator('[data-layout=read]')).first().click();
  assert.equal(await page.locator('.cm-content').isVisible(), false);
  await page.locator('[data-layout=write]').click();
  assert.equal(await read.count(), 0);
  assert.deepEqual(errors, []);
  await context.close();
});

const DECK = '---\nslides: true\n---\n\n# Kickoff\n\nMatus, October\n\n---\n\n## The garden\n\n- Beds\n- Water\n\n![tomatoes](tomato.png)\n\n---\n\n## Thanks';

await check('the emoji button puts an emoji in at the cursor', async () => {
  const { page, context, errors } = await openDoc('Plan.md');
  await type(page, 'Lift off');
  await toEnd(page);
  await bar(page).getByRole('button', { name: 'Emoji', exact: true }).click();
  await page.locator('[data-slot=emoji-picker]').getByRole('searchbox').fill('rocket');
  await page.keyboard.press('Enter');
  await page.locator('[data-slot=emoji-picker]').waitFor({ state: 'detached' });
  assert.equal(await text(page), 'Lift off🚀');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a presentation lays out its slides: text centred, the picture on the right', async () => {
  const { page, context, errors } = await openDoc('Kickoff.md');
  await type(page, DECK);
  await page.locator('[data-markdown-office][data-deck]').waitFor();
  await page.getByTestId('office-bar').getByText('Slides', { exact: true }).waitFor();
  const strip = page.getByTestId('md-strip');
  assert.equal(await strip.locator(':scope > li').count(), 3);
  // The stage follows the cursor: put it on the second slide.
  await caretOn(page, '## The garden');
  const stage = page.getByTestId('md-stage');
  await stage.locator('h2', { hasText: 'The garden' }).waitFor();
  await strip.locator(':scope > li').nth(1).locator('button[aria-current=true]').waitFor();
  // The picture pane mounts after the file's fetch rounds trips; without
  // this wait the img's boundingBox() comes back null on a loaded runner
  // (the run of 2026-11-10 13:42 lost exactly this race), and the layout
  // assertions below read boxes, not presences.
  await stage.locator('.md-slide-pictures img').waitFor();
  const textBox = await box(stage.locator('.md-slide-text'));
  const picBox = await box(stage.locator('.md-slide-pictures img'));
  assert.ok(picBox.x > textBox.x + textBox.width - 1, `picture at ${picBox.x}, text ends at ${textBox.x + textBox.width}`);
  assert.equal(await stage.locator('.md-slide-text img').count(), 0);
  assert.equal(await stage.locator('.md-slide-text').evaluate((el: HTMLElement) => getComputedStyle(el).textAlign), 'center');
  // The heading sits in the middle of its column.
  const h = await box(stage.locator('.md-slide-text h2'));
  const mid = textBox.x + textBox.width / 2;
  assert.ok(Math.abs(h.x + h.width / 2 - mid) < 4, `heading centre ${h.x + h.width / 2}, column centre ${mid}`);
  // A slide without a picture is one centred column.
  await strip.locator(':scope > li').nth(0).locator('button').click();
  await stage.locator('h1', { hasText: 'Kickoff' }).waitFor();
  assert.equal(await stage.locator('.md-slide-inner[data-pictures]').count(), 0);
  // The bar adds a slide.
  await tool(page, 'New slide').click();
  await page.waitForFunction(() => document.querySelectorAll('[data-testid=md-strip] > li').length === 4);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a long presentation scrolls inside the strip and does not grow the page', async () => {
  const body = Array.from({ length: 14 }, (_, i) => `## Slide ${i + 1}\n\nOne line.`).join('\n\n---\n\n');
  const { page, context, errors } = await openDoc('Long.md');
  await type(page, `---\nslides: true\n---\n\n${body}`);
  await page.locator('[data-markdown-office][data-deck]').waitFor();
  const strip = page.getByTestId('md-strip');
  await page.waitForFunction(() => document.querySelectorAll('[data-testid=md-strip] > li').length === 14);
  // The cursor lands on the last slide, and the strip follows it. Give
  // that scroll a moment, then the check drives the strip itself.
  await strip.locator(':scope > li').last().locator('button[aria-current=true]').waitFor();
  await page.waitForTimeout(100);
  const frame = await strip.evaluate((el: HTMLElement) => {
    const style = getComputedStyle(el);
    const own = el.getBoundingClientRect();
    const office = el.closest('[data-markdown-office]')!.getBoundingClientRect();
    const root = document.documentElement;
    return {
      overflowY: style.overflowY,
      scrolls: el.scrollHeight > el.clientHeight + 1,
      inside: own.top >= office.top - 1 && own.bottom <= office.bottom + 1,
      pageStill: root.scrollHeight <= root.clientHeight + 1 && window.scrollY === 0,
    };
  });
  assert.ok(frame.overflowY === 'auto' || frame.overflowY === 'scroll', `overflow-y is ${frame.overflowY}`);
  assert.equal(frame.scrolls, true, 'the strip is taller than the room it has');
  assert.equal(frame.inside, true, 'the strip stays inside the office');
  assert.equal(frame.pageStill, true, 'the page itself does not grow');
  // Either end is reached by scrolling the strip. The window stays put.
  await strip.evaluate((el: HTMLElement) => {
    el.scrollTop = 0;
  });
  const top = await strip.evaluate((el: HTMLElement) => {
    const own = el.getBoundingClientRect();
    const first = el.firstElementChild!.getBoundingClientRect();
    const last = el.lastElementChild!.getBoundingClientRect();
    return {
      firstSeen: first.top >= own.top - 1 && first.bottom <= own.bottom + 1,
      lastCut: last.bottom > own.bottom + 1,
      y: window.scrollY,
    };
  });
  assert.equal(top.firstSeen, true, 'the first slide is in the strip');
  assert.equal(top.lastCut, true, 'the last slide is below the strip');
  assert.equal(top.y, 0);
  await strip.evaluate((el: HTMLElement) => {
    el.scrollTop = el.scrollHeight;
  });
  const bottom = await strip.evaluate((el: HTMLElement) => {
    const own = el.getBoundingClientRect();
    const last = el.lastElementChild!.getBoundingClientRect();
    return { lastSeen: last.top < own.bottom && last.bottom <= own.bottom + 2, y: window.scrollY };
  });
  assert.equal(bottom.lastSeen, true, 'scrolling the strip brings the last slide in');
  assert.equal(bottom.y, 0);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a presentation plays full screen, and the keys move through it', async () => {
  const { page, context } = await openDoc('Kickoff.md');
  await type(page, DECK);
  await page.locator('[data-markdown-office][data-deck]').waitFor();
  await caretOn(page, '# Kickoff');
  await page.getByTestId('md-present').click();
  const show = page.getByTestId('md-presenter');
  await show.waitFor();
  await show.getByTestId('md-present-count').getByText('1 / 3').waitFor();
  await page.keyboard.press('ArrowRight');
  await show.getByTestId('md-present-count').getByText('2 / 3').waitFor();
  await show.locator('.md-slide-pictures img').waitFor();
  await page.keyboard.press('End');
  await show.getByTestId('md-present-count').getByText('3 / 3').waitFor();
  await page.keyboard.press('Escape');
  await show.waitFor({ state: 'detached' });
  await context.close();
});

await check('deck keys duplicate, move and delete the slide under the caret, and Ctrl / opens the shortcut sheet', async () => {
  const { page, context } = await openDoc('Kickoff.md');
  await type(page, DECK);
  await page.locator('[data-markdown-office][data-deck]').waitFor();
  const strip = page.getByTestId('md-strip');
  const titles = async () => (await strip.locator(':scope > li').allInnerTexts()).map((t) => t.replace(/\s+/g, ' ').trim());
  await caretOn(page, '## The garden');
  await page.keyboard.press('Control+Shift+D');
  await page.waitForFunction(() => document.querySelectorAll('[data-testid="md-strip"] > li').length === 4);
  await page.keyboard.press('Control+Shift+ArrowDown');
  await page.keyboard.press('Control+Shift+Backspace');
  await page.waitForFunction(() => document.querySelectorAll('[data-testid="md-strip"] > li').length === 3);
  const after = await titles();
  assert.ok(after[0]!.includes('Kickoff') && after[1]!.includes('The garden') && after[2]!.includes('Thanks'), after.join(' | '));
  await page.keyboard.press('Control+/');
  await page.getByTestId('md-shortcuts').waitFor();
  await page.keyboard.press('Escape');
  await page.getByTestId('md-shortcuts').waitFor({ state: 'hidden' });
  await context.close();
});

await check('a Markdown file offers Office in its menu, and adds no policy violations', async () => {
  const files = [entry(78, 'Plan.md'), entry(79, 'todo.txt', 'text/plain')];
  const { page, context } = await openCloud('/cloud/files', { files, byId: { 78: files[0]! } });
  const row = page.locator('[data-entry="Plan.md"]');
  await row.waitFor();
  await row.click({ button: 'right' });
  const item = page.getByRole('menuitem', { name: 'Open in LosOS Office' });
  await item.waitFor();
  // A /cloud/ opener stays in this document (entry-menu navigate).
  await item.click();
  await page.waitForURL(/\/cloud\/office\/78$/);
  assert.deepEqual(await violations(page), BASELINE);
  await context.close();
});

await check('the page menu offers what fits the link under the pointer', async () => {
  const { page, context, errors } = await openDoc('Plan.md');
  await type(page, 'See [the guide](https://example.com/guide)\nfirst.');
  const menu = page.getByTestId('paper-page-menu');
  await page.locator('.cm-line', { hasText: 'first.' }).click({ button: 'right' });
  await menu.waitFor();
  assert.equal(await menu.getByRole('menuitem', { name: 'Open link' }).count(), 0, 'plain text has no link items');
  await menu.getByRole('menuitem', { name: 'Bold' }).waitFor();
  await page.keyboard.press('Escape');

  await page.locator('.cm-content').getByText('the guide').click({ button: 'right' });
  await menu.getByRole('menuitem', { name: 'Open link' }).waitFor();
  await menu.getByRole('menuitem', { name: 'Copy link address' }).waitFor();
  await menu.getByRole('menuitem', { name: 'Bold' }).waitFor();
  assert.deepEqual(errors, []);
  await context.close();
});

await browser.close();
await closeServer();
finish();
