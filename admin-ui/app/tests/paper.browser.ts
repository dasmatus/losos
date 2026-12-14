/* LosOS Office's own documents, presentations and templates
 * (src/cloud/office/paper/), inside LosOS Cloud: `.paper`, `.slides` and
 * `.tmplt`, MDX edited as it looks.
 *
 * What is checked: the files bar's New document, New presentation and New
 * template make "Untitled document.paperx" (the next free name when it is
 * taken), "Untitled presentation.slidesx" and "Untitled template.tmpltx",
 * packed by the box from the text the editor itself would write, and open them at
 * /cloud/office/<id> in the editor, never in an embedded legacy editor; the
 * page draws a document's headings, marks, lists, table, callout and
 * footnote, with the bar above it; the bar's buttons and the Insert menu
 * change the shared text the box keeps, a block nobody touched staying byte
 * for byte; a component's fields come up under the bar when it is selected;
 * a selected sentence posts a chat comment from the hover selection bar and
 * its link opens the mark, while a failed post says so and leaves no mark;
 * the hover bar's other formatting acts and the page menu act on the picked
 * words; find and replace, shortcuts, ribbon tabs, zoom, the slide strip and
 * presenter work; Page setup writes the page into the front matter and the
 * page takes its size; two people on one file see each other's typing; a
 * presentation has its slides in a strip and plays full screen, and a
 * strip longer than the window scrolls inside itself instead of growing
 * the page; a document with script in it runs none of it and keeps it as
 * written; the file's menu offers Office; and none of it adds to the
 * policy violations a plain load logs.
 *
 * The box's live-editing room is tests/yroom.ts, reached through the
 * harness's routeWebSocket on the whole context, so a tab an opener opens
 * reaches it too; the HTTP routes are stubbed with page.route(). */

import { type BrowserContext, type Page, type Route } from 'playwright';

declare global {
  interface Window {
    __violations: string[];
    __ran?: string | number;
  }
}

import assert from './assert.ts';
import { launch, routeWebSocket, runner, serve } from './harness.ts';
import { yroom } from './yroom.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

type Room = ReturnType<typeof yroom>;

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

interface Entry {
  id: number;
  path: string;
  name: string;
  dir: boolean;
  size: number;
  mtime: number;
  etag: string;
  mime: string;
  favorite: boolean;
}

const mimeOf = (name: string): string =>
  name.endsWith('.slidesx')
    ? 'application/vnd.losos.slides+tar+xz'
    : name.endsWith('.tmpltx')
      ? 'application/vnd.losos.tmplt+tar+xz'
      : name.endsWith('.paperx')
        ? 'application/vnd.losos.paper+tar+xz'
        : name.endsWith('.slides')
          ? 'text/vnd.losos.slides'
          : name.endsWith('.tmplt')
            ? 'text/vnd.losos.tmplt'
            : 'text/vnd.losos.paper';

const entry = (id: number, path: string, mime = 'text/vnd.losos.paper'): Entry => ({
  id,
  path,
  name: path.split('/').pop()!,
  dir: false,
  size: 1,
  mtime: 1,
  etag: 'x',
  mime,
  favorite: false,
});

interface Made {
  path: string;
  ifNew: string | null;
  pack: string | null;
  body: string | null;
  entry: Entry;
}

/* LosOS Cloud for one person, with a folder holding `taken` names already
 * and `files` listed. Every PUT is kept in `made`, with its body. A room
 * named in `room` answers the live-editing socket. */
async function openCloud(
  path: string,
  {
    files = [],
    taken = [],
    byId = {},
    room = null,
    login = 'matus',
    name = 'Matus',
    perm = 'edit',
  }: { files?: Entry[]; taken?: string[]; byId?: Record<string, Entry>; room?: Room | null; login?: string; name?: string; perm?: string } = {},
): Promise<{ page: Page; context: BrowserContext; errors: string[]; made: Made[] }> {
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US', colorScheme: 'light' });
  const errors: string[] = [];
  // Every tab of the context, the ones an opener opens included.
  context.on('page', (p) => {
    p.on('pageerror', (e) => errors.push(String(e)));
    p.on('dialog', (d) => {
      errors.push(`dialog: ${d.message()}`);
      void d.dismiss();
    });
  });
  const page = await context.newPage();
  const made: Made[] = [];
  let next = 500;
  await context.route('**/cloud/api/**', async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const p = url.pathname.slice('/cloud/api'.length);
    if (p === '/me') return json(route, 200, { login, name, email: '', used: 1e9, free: 9e9, product: 'LosOS Cloud' });
    if (p === '/files') return json(route, 200, { folder: { ...entry(1, ''), dir: true }, entries: files });
    if (p === '/files/content' && req.method() === 'PUT') {
      const at = url.searchParams.get('path') ?? '';
      if (taken.includes(at)) return json(route, 409, { code: 'exists', error: 'exists' });
      const e = entry(next++, at, mimeOf(at));
      made.push({ path: at, ifNew: url.searchParams.get('ifNew'), pack: url.searchParams.get('pack'), body: req.postData(), entry: e });
      byId[e.id] = e;
      return json(route, 201, e);
    }
    const m = /^\/files\/by-id\/(\d+)$/.exec(p);
    if (m) {
      const id = Number(m[1]);
      return byId[id] ? json(route, 200, byId[id]) : json(route, 404, { code: 'notFound', error: 'no' });
    }
    if (p === '/collab/doc') {
      const id = url.searchParams.get('file');
      return json(route, 200, {
        name: byId[id ?? '']?.name ?? 'x',
        owner: 'matus',
        box: 'mattbox.local',
        perm,
        remote: false,
        me: { name, address: `${login}@mattbox.local` },
      });
    }
    if (p === '/office/open') return json(route, 500, { error: 'no embedded editor' });
    return json(route, 200, {});
  });
  if (room !== null) await routeWebSocket(context as unknown as Page, /\/cloud\/api\/collab\/ws/, (ws) => room.connect(ws, login));
  await context.addInitScript(() => {
    window.__violations = [];
    document.addEventListener('securitypolicyviolation', (e) => window.__violations.push(`${e.violatedDirective} ${e.blockedURI}`));
  });
  await page.goto(origin + path);
  return { page, context, errors, made };
}

const violations = (page: Page) => page.evaluate(() => [...new Set(window.__violations)].sort());
const text = (page: Page) => page.locator('[data-testid=paper-editor] .ProseMirror');
const bar = (page: Page) => page.getByTestId('paper-toolbar');
const action = (page: Page, key: string) => bar(page).locator(`[data-action="${key}"]`);

/* Every room a check opened, closed once at the end: a room's awareness
 * keeps a timer, and one left open (a check that failed before its own
 * room.close(), or one that never called it) keeps the process alive. */
const rooms = new Set<Room>();

/** Opens `name` from a room holding `source`, and waits until the page is
 * live and drawn. */
async function openPaper(name: string, source: string, extra: { room?: Room; login?: string; name?: string } = {}) {
  const room = extra.room ?? yroom(source);
  rooms.add(room);
  const byId: Record<string, Entry> = { 77: entry(77, name, mimeOf(name)) };
  const opened = await openCloud('/cloud/office/77', { byId, room, ...extra });
  await opened.page.locator('[data-paper-office]').waitFor();
  await opened.page.locator('[data-testid=paper-editor][data-ready]').waitFor();
  await opened.page.locator('[data-testid=office-saved][data-connection=live]').waitFor();
  return { ...opened, room };
}

/** Selects `words` in the page, or with `caret` puts the cursor right after
 * them, and waits until the editor has taken that selection in. Focusing the
 * page first and then waiting matters on a slow machine: the editor puts its
 * own selection back a moment after it gets focus, and a keystroke before it
 * reads the new one lands where the old one was. */
async function place(page: Page, words: string, caret?: boolean) {
  for (let tries = 0; tries < 25; tries++) {
    const held = await page.evaluate(
      async ([w, caret]: [string, boolean | undefined]) => {
        const frame = () => new Promise<void>((r) => requestAnimationFrame(() => r()));
        const root = document.querySelector<HTMLElement>('[data-testid=paper-editor] .ProseMirror')!;
        if (document.activeElement !== root) {
          root.focus();
          await frame();
          await new Promise<void>((r) => setTimeout(r, 150));
        }
        const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
        for (let n = walk.nextNode(); n !== null; n = walk.nextNode()) {
          const at = (n as Text).data.indexOf(w);
          if (at < 0) continue;
          const r = document.createRange();
          r.setStart(n, caret ? at + w.length : at);
          r.setEnd(n, at + w.length);
          const changed = new Promise<void>((done) => document.addEventListener('selectionchange', () => done(), { once: true }));
          const s = getSelection()!;
          s.removeAllRanges();
          s.addRange(r);
          await changed;
          await frame();
          await new Promise<void>((done) => setTimeout(done, 150));
          // Still ours once the editor has had its turn. Compared by the text
          // before each end, not by node: the editor may draw the same place
          // as the end of the text node before it.
          const now = getSelection()!;
          if (now.rangeCount !== 1) return false;
          const before = (node: Node, offset: number): number => {
            const upTo = document.createRange();
            upTo.setStart(root, 0);
            upTo.setEnd(node, offset);
            return upTo.toString().length;
          };
          const got = now.getRangeAt(0);
          return (
            before(got.startContainer, got.startOffset) === before(r.startContainer, r.startOffset) &&
            before(got.endContainer, got.endOffset) === before(r.endContainer, r.endOffset)
          );
        }
        throw new Error(`no "${w}" on the page`);
      },
      [words, caret] as [string, boolean | undefined],
    );
    if (held) return;
  }
  throw new Error(`the editor kept its own selection over "${words}"`);
}

/** Puts the cursor right after `words` in the page. */
const caretAfter = (page: Page, words: string) => place(page, words, true);

/** Selects `words` in the page, as a person drags over them. */
const select = (page: Page, words: string) => place(page, words, false);

/** Waits until the room's text passes `test`. */
async function roomHas(room: Room, test: (t: string) => boolean, what: string) {
  const until = Date.now() + 5000;
  while (Date.now() < until) {
    if (test(room.text())) return;
    await new Promise((r) => setTimeout(r, 50));
  }
  assert.fail(`${what}; the room holds:\n${room.text()}`);
}

const SAMPLE = `# Trip plan

Leave **early** and take *water*.

- Tent
- Stove

| Day | Where |
| --- | --- |
| 1 | Lake |

<Callout type="warning" title="Weather">
Check the forecast.
</Callout>

Kept as it was.[^1]

[^1]: The note.
`;

let BASELINE: string[] = [];
{
  const { page, context } = await openCloud('/cloud/files');
  await page.waitForTimeout(400);
  BASELINE = await violations(page);
  await context.close();
}

console.log('paper checks');

await check('New document makes the next free Untitled document.paperx, packed by the box, and opens it in Office', async () => {
  const { page, context, errors, made } = await openCloud('/cloud/files', { taken: ['Untitled document.paperx'] });
  await page.getByRole('button', { name: 'New document' }).click();
  await page.waitForURL(/\/cloud\/office\/\d+$/);
  assert.equal(made.length, 1, JSON.stringify(made));
  assert.equal(made[0]!.path, 'Untitled document 2.paperx');
  assert.equal(made[0]!.ifNew, '1');
  assert.equal(made[0]!.pack, '1', 'the box packs the starter text');
  assert.equal(made[0]!.body, '# Untitled document\n');
  await page.locator('[data-paper-office=paper]').waitFor();
  await page.getByRole('heading', { level: 1, name: 'Untitled document 2.paperx' }).waitFor();
  await page.getByTestId('office-bar').getByText('Document', { exact: true }).waitFor();
  assert.equal(await page.locator('iframe').count(), 0, 'never an embedded editor');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('New presentation starts with a title slide and one more', async () => {
  const { page, context, made } = await openCloud('/cloud/files');
  await page.getByRole('button', { name: 'New presentation' }).click();
  await page.waitForURL(/\/cloud\/office\/\d+$/);
  assert.equal(made[0]!.path, 'Untitled presentation.slidesx');
  assert.equal(made[0]!.pack, '1');
  assert.match(made[0]!.body!, /^<Slide layout="title">\n# Untitled presentation\n\n.+\n<\/Slide>\n\n<Slide layout="content">\n## .+\n\n- .+\n<\/Slide>\n$/);
  await page.locator('[data-paper-office=slides]').waitFor();
  await context.close();
});

await check('New template starts with a title page in the STN stylesheet', async () => {
  const { page, context, made } = await openCloud('/cloud/files');
  await page.getByRole('button', { name: 'New template' }).click();
  await page.waitForURL(/\/cloud\/office\/\d+$/);
  assert.equal(made[0]!.path, 'Untitled template.tmpltx');
  assert.equal(made[0]!.pack, '1');
  assert.equal(
    made[0]!.body,
    '# Untitled template\n\nYour name and the date\n\n<PageBreak />\n\n## The first point\n\nWhat it is about\n',
  );
  await page.locator('[data-paper-office=tmplt]').waitFor();
  await page.getByTestId('office-bar').getByText('Template', { exact: true }).waitFor();
  await page.locator('[data-testid=paper-editor][data-ready]').waitFor();
  const look = await page.getByTestId('paper-page').evaluate((el) => {
    const sheet = getComputedStyle(el);
    const text = getComputedStyle(el.querySelector('.paper-text')!);
    return { left: sheet.paddingLeft, font: text.fontFamily, size: text.fontSize, spacing: text.lineHeight, align: text.textAlign };
  });
  assert.ok(Math.abs(parseFloat(look.left) - (25 * 96) / 25.4) < 1, `left margin: ${look.left}`);
  assert.ok(look.font.includes('Times New Roman'), look.font);
  assert.equal(look.size, '16px'); // 12 pt
  assert.equal(look.spacing, '24px'); // 1.5 × 12 pt
  assert.equal(look.align, 'justify');
  await context.close();
});

await check('the page draws the document as it looks, under the bar', async () => {
  const { page, context, errors, room } = await openPaper('Trip.paper', SAMPLE);
  const pm = text(page);
  await pm.getByRole('heading', { level: 1, name: 'Trip plan' }).waitFor();
  assert.equal(await pm.locator('strong', { hasText: 'early' }).count(), 1);
  assert.equal(await pm.locator('em', { hasText: 'water' }).count(), 1);
  assert.equal(await pm.locator('li').count(), 2);
  assert.equal(await pm.locator('table td', { hasText: 'Lake' }).count(), 1);
  await pm.getByText('Check the forecast.').waitFor();
  assert.ok(await bar(page).isVisible());
  // The bar is above the page, as in a word processor.
  const barBox = await bar(page).boundingBox();
  const pageBox = await page.getByTestId('paper-page').boundingBox();
  assert.ok(barBox!.y + barBox!.height <= pageBox!.y, 'the bar sits above the page');
  // Opening a file changes nothing in it.
  await page.waitForTimeout(300);
  assert.equal(room.text(), SAMPLE);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('the bar writes MDX into the shared text, and leaves the rest byte for byte', async () => {
  const { page, context, errors, room } = await openPaper('Trip.paper', SAMPLE);
  await select(page, 'Kept');
  await action(page, 'strong').click();
  await roomHas(room, (t) => t.includes('**Kept** as it was.'), 'Bold wrote **Kept**');
  assert.equal(await action(page, 'strong').getAttribute('aria-pressed'), 'true');
  // Everything before the changed paragraph is the file's own text.
  const head = SAMPLE.slice(0, SAMPLE.indexOf('Kept as it was.'));
  assert.ok(room.text().startsWith(head), room.text());
  assert.ok(room.text().endsWith('[^1]: The note.\n'), room.text());

  await select(page, 'water');
  await action(page, 'em').click();
  await roomHas(room, (t) => t.includes('Leave **early** and take water.'), 'Italic came off');

  // The style menu makes a heading.
  await caretAfter(page, 'as it was.');
  await page.getByTestId('paper-style').selectOption('2');
  await roomHas(room, (t) => t.includes('## **Kept** as it was.'), 'the paragraph became a heading');

  // Undo takes it back.
  await action(page, 'undo').click();
  await roomHas(room, (t) => t.includes('\n**Kept** as it was.') && !t.includes('## **Kept**'), 'undo took the heading back');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('Insert puts a component in, its fields come up, and the file has it', async () => {
  const { page, context, errors, room } = await openPaper('Trip.paper', SAMPLE);
  const insert = async (id: string) => {
    await page.getByTestId('paper-insert').click();
    await page.locator(`[data-insert="${id}"]`).click();
  };

  await caretAfter(page, 'as it was.');
  await insert('callout');
  await roomHas(room, (t) => /<Callout type="note">\n[^]*\n<\/Callout>/.test(t), 'a callout was written');
  const fields = page.getByTestId('paper-fields');
  await fields.waitFor();
  assert.equal(await fields.getAttribute('data-target'), 'callout');
  await fields.locator('select[data-field=type], [data-field=type] select').selectOption('tip');
  await roomHas(room, (t) => t.includes('<Callout type="tip">'), 'the kind changed to tip');

  await caretAfter(page, 'as it was.');
  await insert('table');
  await roomHas(room, (t) => /\n\| .* \|\n\| --- \|/.test(t.slice(t.indexOf('as it was.'))), 'a pipe table was written');
  await page.getByTestId('paper-table-tools').waitFor();

  await caretAfter(page, 'as it was.');
  await insert('pageBreak');
  await roomHas(room, (t) => t.includes('<PageBreak />'), 'a page break was written');

  await caretAfter(page, 'as it was.');
  await insert('date');
  await roomHas(room, (t) => /<Date value="\d{4}-\d\d-\d\d" format="long" \/>/.test(t), 'a date was written');

  // What was there before is still the file's own text.
  assert.ok(room.text().startsWith(SAMPLE.slice(0, SAMPLE.indexOf('<Callout'))), room.text());
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a selected sentence posts a chat comment and a link opens the mark', async () => {
  const room = yroom(SAMPLE);
  const { page, context, errors } = await openPaper('Trip.paper', SAMPLE, { room });
  const posted: { fileId: number; anchor: string; quote: string; author: string }[] = [];
  await page.route('**/api/chat/office-comment', async (route) => {
    posted.push(route.request().postDataJSON() as typeof posted[number]);
    await json(route, 200, {
      room: '!office:mattbox.local',
      eventId: '$comment1',
      permalink: '/cloud/office/77#comment-c-test',
    });
  });

  await select(page, 'as it was.');
  // The Comment action lives in the shared hover selection bar now.
  const selectionBar = page.locator('[data-quick-actions]');
  await selectionBar.waitFor();
  assert.equal(await page.evaluate(() => getSelection()?.toString()), 'as it was.');
  await selectionBar.getByRole('button', { name: 'Comment' }).click();

  assert.equal(posted.length, 1, JSON.stringify(posted));
  const sent = posted[0]!;
  assert.equal(sent.fileId, 77);
  assert.equal(sent.quote, 'as it was.');
  assert.equal(sent.author, 'Matus');
  assert.match(sent.anchor, /^c-[a-z0-9]+(?:-[a-z0-9]+)*$/, 'the anchor is a plain mark id');
  await roomHas(
    room,
    (t) => t.includes(`<Comment id="${sent.anchor}" text="as it was." author="Matus"`) && t.includes(`>as it was.</Comment>`),
    'the comment mark was written into the file',
  );
  assert.deepEqual(errors, []);

  // Following the event's link reopens the file at that sentence.
  await page.goto(`${origin}/cloud/office/77#comment-${sent.anchor}`);
  await page.locator('[data-testid=paper-editor][data-ready]').waitFor();
  await page.locator('[data-testid=office-saved][data-connection=live]').waitFor();
  await page.locator(`[data-comment-id="${sent.anchor}"]`).waitFor();
  const highlight = page.locator('.paper-comment-target');
  await highlight.waitFor();
  assert.equal(await highlight.first().textContent(), 'as it was.', 'the linked sentence is highlighted');
  assert.equal(await page.evaluate(() => getSelection()?.toString()), 'as it was.');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a failed comment post says so and leaves no mark', async () => {
  const room = yroom(SAMPLE);
  const { page, context, errors } = await openPaper('Trip.paper', SAMPLE, { room });
  let calls = 0;
  await page.route('**/api/chat/office-comment', async (route) => {
    calls += 1;
    await json(route, 500, { error: 'chat is off' });
  });

  await select(page, 'as it was.');
  await page.locator('[data-quick-actions]').getByRole('button', { name: 'Comment' }).click();
  await page.locator('[role=alert]').filter({ hasText: 'could not be posted' }).waitFor();
  assert.equal(calls, 1);
  await new Promise((r) => setTimeout(r, 100));
  assert.equal(room.text().includes('<Comment'), false, 'a failed post left no mark in the file');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('equations are MathML and dates words, from losos-mdx, as the HTML without script has them', async () => {
  const doc = 'Half is $\\frac{1}{2}$.\n\n<Equation tex="e = mc^2" />\n\nDue <Date value="2026-10-28" format="long" />.\n';
  const { page, context, errors, room } = await openPaper('Maths.paper', doc);
  const paper = page.getByTestId('paper-editor');
  await paper.locator('.paper-math math mfrac').waitFor();
  await paper.locator('.paper-equation math[display=block] annotation[encoding="application/x-tex"]').waitFor({ state: 'attached' });
  assert.equal(await paper.locator('time.mdx-date').textContent(), '28 October 2026');
  assert.equal(await paper.locator('code.language-math').count(), 0);
  assert.equal(room.text(), doc, 'drawing them changed nothing in the file');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();

  // A document in German has its dates in German, whoever reads it.
  const de = await openPaper('Termin.paper', '---\nlang: de\n---\nAm <Date value="2026-03-04" format="long" />.\n');
  assert.equal(await de.page.getByTestId('paper-editor').locator('time.mdx-date').textContent(), '4. März 2026');
  assert.deepEqual(de.errors, []);
  await de.context.close();
  de.room.close();
});

await check('Page setup writes the page into the front matter and the page takes its size', async () => {
  const { page, context, errors, room } = await openPaper('Trip.paper', SAMPLE);
  assert.equal(await page.getByTestId('paper-page').getAttribute('data-size'), 'A4');
  const portrait = await page.getByTestId('paper-page').boundingBox();
  await action(page, 'pageSetup').click();
  const dialog = page.getByTestId('paper-page-setup');
  await dialog.locator('select[data-field=size]').selectOption('Letter');
  await dialog.locator('select[data-field=orientation]').selectOption('landscape');
  await dialog.locator('[data-action=apply]').click();
  await roomHas(room, (t) => t.startsWith('---\n') && /size: Letter/.test(t) && /orientation: landscape/.test(t), 'the front matter has the page');
  assert.ok(room.text().endsWith(SAMPLE), 'the document under it is unchanged');
  await page.locator('[data-testid=paper-page][data-size=Letter][data-orientation=landscape]').waitFor();
  const landscape = await page.getByTestId('paper-page').boundingBox();
  assert.ok(landscape!.width > portrait!.width, `${landscape!.width} > ${portrait!.width}`);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('two people on one document see each other type', async () => {
  const room = yroom(SAMPLE);
  const a = await openPaper('Trip.paper', SAMPLE, { room });
  const b = await openPaper('Trip.paper', SAMPLE, { room, login: 'eva', name: 'Eva' });
  await caretAfter(a.page, 'Stove');
  await a.page.keyboard.press('Enter');
  await a.page.keyboard.insertText('Matches');
  await text(b.page).locator('li', { hasText: 'Matches' }).waitFor();
  await caretAfter(b.page, 'The note.');
  await b.page.keyboard.insertText(' From Eva.');
  await text(a.page).getByText('The note. From Eva.').waitFor();
  await roomHas(room, (t) => t.includes('- Stove\n- Matches\n') && t.includes('[^1]: The note. From Eva.'), 'both changes are in the file');
  await a.page.getByTestId('office-bar').locator('[data-face]').nth(1).waitFor();
  for (const { context, errors } of [a, b]) {
    assert.deepEqual(errors, []);
    await context.close();
  }
  room.close();
});

const DECK = `<Slide layout="title">
# Trip plan

Matus
</Slide>

<Slide layout="content">
## Gear

- Tent
- Stove

<Notes>
Mention the stove.
</Notes>
</Slide>

<Slide layout="content">
## Route
</Slide>
`;

await check('a presentation has its slides in a strip and plays full screen', async () => {
  const { page, context, errors, room } = await openPaper('Trip.slides', DECK);
  const strip = page.getByTestId('paper-filmstrip');
  await strip.waitFor();
  assert.equal(await strip.locator('button').count(), 3);
  // A new slide from the bar lands in the file.
  await caretAfter(page, 'Route');
  await bar(page).locator('[data-action=slide]').click();
  await roomHas(room, (t) => (t.match(/<Slide/g) ?? []).length === 4, 'a fourth slide was written');
  await page.waitForFunction(() => document.querySelectorAll('[data-testid=paper-filmstrip] button').length === 4);

  // Present starts at the slide the cursor is in, the new fourth one.
  await page.getByTestId('paper-present').click();
  const presenter = page.getByTestId('paper-presenter');
  await presenter.waitFor();
  await presenter.getByText('4 / 4').waitFor();
  await page.keyboard.press('Home');
  await presenter.getByRole('heading', { name: 'Trip plan' }).waitFor();
  await page.keyboard.press('ArrowRight');
  await presenter.getByRole('heading', { name: 'Gear' }).waitFor();
  await page.keyboard.press('Escape');
  await presenter.waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a real PowerPoint deck converts into slides that open in the strip', async () => {
  const built = await Bun.build({
    entrypoints: [new URL('./fixtures/office/expose-html-to-mdx.ts', import.meta.url).pathname],
    format: 'iife',
    target: 'browser',
  });
  const js = await built.outputs[0]!.text();
  const scratch = await browser.newPage();
  await scratch.setContent('<!doctype html><title>x</title>');
  await scratch.addScriptTag({ content: js });
  const out = await scratch.evaluate(
    (html) => {
      const r = (globalThis as any).htmlToMdx(html);
      return { body: r.body as string, problems: r.problems as string[], media: Object.keys(r.media) };
    },
    await Bun.file(new URL('./fixtures/office/deck.html', import.meta.url)).text(),
  );
  await scratch.close();

  assert.deepEqual(out.problems, []);
  assert.deepEqual([...out.media].sort(), ['image1.png', 'image2.png', 'image3.png']);
  const body = out.body;
  assert.equal((body.match(/<Slide/g) ?? []).length, 4, body);
  const firstHeading = body.split('\n').find((line) => line.startsWith('#'));
  assert.equal(firstHeading, '# Udalosti zo života itakov IV', body);
  assert.ok(body.indexOf('# Udalosti zo života itakov IV') < body.indexOf('Ostrava, 2026'), 'heading before subtitle');
  assert.ok(body.includes('- Prvý bod\n  - Druhý bod'), body);
  const lastSlide = body.slice(body.lastIndexOf('<Slide'));
  assert.ok(lastSlide.includes('<Figure src="image3.png"'), lastSlide);
  assert.ok(!lastSlide.split('\n').some((line) => line.startsWith('#')), lastSlide);
  const notesAt = body.indexOf('<Notes>');
  const notesEnd = body.indexOf('</Notes>');
  assert.ok(notesAt >= 0 && notesEnd > notesAt, body);
  assert.ok(body.indexOf('Úvod') > notesAt && body.indexOf('Úvod') < notesEnd, body);
  assert.ok(!body.includes('\\<number\\>'), body);

  const { page, context, errors, room } = await openPaper('Udalosti zo zivota itakov IV_OST.slides', out.body);
  const strip = page.getByTestId('paper-filmstrip');
  await strip.waitFor();
  assert.equal(await strip.locator('button').count(), 4);
  await page.getByTestId('paper-present').click();
  await page.keyboard.press('Home');
  await page.getByTestId('paper-presenter').getByRole('heading', { name: 'Udalosti zo života itakov IV' }).waitFor();
  await page.keyboard.press('Escape');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a long presentation scrolls inside the strip and does not grow the page', async () => {
  const many = Array.from({ length: 16 }, (_, i) => `<Slide layout="content">\n## Slide ${i + 1}\n\nWords.\n</Slide>`).join('\n\n');
  const { page, context, errors, room } = await openPaper('Long.slides', many);
  const strip = page.getByTestId('paper-filmstrip');
  await page.waitForFunction(() => document.querySelectorAll('[data-testid=paper-filmstrip] button').length === 16);
  const frame = await strip.evaluate((el) => {
    const style = getComputedStyle(el);
    const own = el.getBoundingClientRect();
    const office = el.closest('[data-paper-office]')!.getBoundingClientRect();
    const root = document.documentElement;
    const last = el.lastElementChild!.getBoundingClientRect();
    return {
      overflowY: style.overflowY,
      scrolls: el.scrollHeight > el.clientHeight + 1,
      inside: own.top >= office.top - 1 && own.bottom <= office.bottom + 1,
      pageStill: root.scrollHeight <= root.clientHeight + 1 && window.scrollY === 0,
      lastCut: last.bottom > own.bottom + 1,
    };
  });
  assert.ok(frame.overflowY === 'auto' || frame.overflowY === 'scroll', `overflow-y is ${frame.overflowY}`);
  assert.equal(frame.scrolls, true, 'the strip is taller than the room it has');
  assert.equal(frame.inside, true, 'the strip stays inside the office');
  assert.equal(frame.pageStill, true, 'the page itself does not grow');
  assert.equal(frame.lastCut, true, 'the last slide starts below the strip');
  await strip.evaluate((el) => {
    el.scrollTop = el.scrollHeight;
  });
  const bottom = await strip.evaluate((el) => {
    const own = el.getBoundingClientRect();
    const last = el.lastElementChild!.getBoundingClientRect();
    return { lastSeen: last.top < own.bottom && last.bottom <= own.bottom + 2, y: window.scrollY };
  });
  assert.equal(bottom.lastSeen, true, 'scrolling the strip brings the last slide in');
  assert.equal(bottom.y, 0);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('script in a document runs nowhere and is kept as written', async () => {
  const HOSTILE = `# Hello

<script>window.__ran = 1</script>

<img src="x" onerror="window.__ran = 2" />

{window.__ran = 3}

<Callout type="note" onClick="window.__ran = 4">Boo</Callout>

<a href="javascript:window.__ran = 5">click</a>

export const x = (window.__ran = 6)
`;
  const { page, context, errors, room } = await openPaper('Bad.paper', HOSTILE);
  await text(page).getByRole('heading', { name: 'Hello' }).waitFor();
  await page.waitForTimeout(500);
  // Clicking everything on the page still runs nothing.
  for (const el of await text(page).locator('a, img, .paper-raw').all()) await el.click({ force: true }).catch(() => {});
  await page.waitForTimeout(300);
  assert.equal(await page.evaluate(() => window.__ran), undefined, 'nothing ran');
  assert.equal(await text(page).locator('script, img[onerror], [onclick]').count(), 0);
  assert.ok((await text(page).locator('.paper-raw').count()) >= 3, 'the elements are kept as written');
  assert.equal(room.text(), HOSTILE, 'the file is untouched');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a .paper opens in Office from its menu, with its text one item away, adding no policy violations', async () => {
  const files = [entry(77, 'Trip.paper'), entry(78, 'Talk.slides', 'text/vnd.losos.slides')];
  const room = yroom(SAMPLE);
  const { page, context, errors } = await openCloud('/cloud/files', { files, byId: { 77: files[0]!, 78: files[1]! }, room });
  const row = page.locator('[data-entry="Trip.paper"]');
  await row.waitFor();
  await row.click({ button: 'right' });
  // Office is the file's own opener; its source stays one item away.
  await page.getByRole('menuitem', { name: 'Edit together' }).waitFor();
  const item = page.getByRole('menuitem', { name: 'Open', exact: true });
  await item.waitFor();
  // A /cloud/ opener stays in this document (entry-menu navigate).
  await item.click();
  await page.waitForURL(/\/cloud\/office\/77$/);
  await page.locator('[data-testid=paper-editor][data-ready]').waitFor();
  await page.locator('[data-testid=office-saved][data-connection=live]').waitFor();
  await page.waitForTimeout(400);
  assert.deepEqual(await violations(page), BASELINE);
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('the ribbon tabs reach the tools without moving the Home bar', async () => {
  const { page, context, errors, room } = await openPaper('Trip.paper', SAMPLE);
  const tabs = page.getByTestId('paper-toolbar').locator('xpath=..').getByRole('tab');
  assert.equal(await tabs.count(), 4, 'Home, Insert, Format and View');
  assert.equal(await tabs.nth(0).getAttribute('aria-selected'), 'true', 'Home opens');
  // Home keeps the bar the earlier checks use: undo, a style and the insert menu.
  await action(page, 'undo').waitFor();
  await page.getByTestId('paper-insert').waitFor();
  await page.getByTestId('paper-style').waitFor();

  await select(page, 'early');
  await tabs.nth(2).click();
  assert.equal(await tabs.nth(2).getAttribute('aria-selected'), 'true');
  await action(page, 'clearFormatting').click();
  await roomHas(room, (t) => t.includes('Leave early and take') && !t.includes('**early**'), 'clear formatting took the bold off');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('find and replace walks the matches and writes only the replacements', async () => {
  const { page, context, errors, room } = await openPaper('Trip.paper', SAMPLE);
  await action(page, 'find').click();
  const find = page.getByTestId('paper-find');
  await find.waitFor();
  await page.getByTestId('paper-find-input').fill('Lake');
  await page.getByTestId('paper-find-count').getByText('1/1').waitFor();
  assert.equal(await page.locator('.paper-find-hit, .paper-find-current').count() > 0, true, 'the match is painted on the page');

  await page.getByTestId('paper-find-replace-toggle').click();
  await page.getByTestId('paper-find-replace-input').fill('River');
  await page.getByTestId('paper-find-replace').click();
  await roomHas(room, (t) => t.includes('| 1 | River |') && !t.includes('Lake'), 'one match was replaced');
  await page.getByTestId('paper-find-count').getByText('No matches found').waitFor();
  assert.equal(room.text().startsWith(SAMPLE.slice(0, SAMPLE.indexOf('| 1 |'))), true, 'the rest is byte for byte');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('the find bar works like Firefox: as you type, enter walks, escape returns to the page', async () => {
  const { page, context, errors } = await openPaper('Words.paper', 'One lake, two lake, three lake.\n');
  await text(page).click();
  await page.keyboard.press('Control+f');
  const find = page.getByTestId('paper-find');
  await find.waitFor();
  const input = page.getByTestId('paper-find-input');
  assert.equal(await input.evaluate((el) => document.activeElement === el), true, 'Ctrl F focuses the box');

  await input.fill('lake');
  await page.getByTestId('paper-find-count').getByText('1/3').waitFor();
  assert.equal(await page.locator('.paper-find-hit, .paper-find-current').count(), 3, 'every match is painted as you type');
  assert.equal(await page.locator('.paper-find-current').first().textContent(), 'lake', 'the first match is the current one');
  assert.equal(await input.evaluate((el) => document.activeElement === el), true, 'typing keeps the box focused');
  await page.keyboard.press('Enter');
  await page.getByTestId('paper-find-count').getByText('2/3').waitFor();
  await page.keyboard.press('Shift+Enter');
  await page.getByTestId('paper-find-count').getByText('1/3').waitFor();

  await page.keyboard.press('Escape');
  await find.waitFor({ state: 'detached' });
  assert.equal(await page.evaluate(() => document.activeElement?.classList.contains('ProseMirror')), true, 'Escape gives the page focus back');

  await page.keyboard.press('Control+f');
  await find.waitFor();
  const picked = await input.evaluate((el) => [el.selectionStart, el.selectionEnd, el.value]);
  assert.deepEqual(picked, [0, 4, 'lake'], 'Ctrl F again selects the last search');
  await page.getByTestId('paper-find-close').click();
  await find.waitFor({ state: 'detached' });
  assert.equal(await page.evaluate(() => document.activeElement?.classList.contains('ProseMirror')), true, 'close gives the page focus back');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('the status bar counts the words and the View tab zooms the page', async () => {
  const { page, context, errors } = await openPaper('Trip.paper', SAMPLE);
  const status = page.getByTestId('paper-status');
  await status.waitFor();
  assert.match(await page.getByTestId('paper-words').textContent() ?? '', /\d+ words/);
  assert.match(await page.getByTestId('paper-characters').textContent() ?? '', /\d+ characters/);
  assert.match(await page.getByTestId('paper-pages').textContent() ?? '', /1 page/);
  assert.equal(await page.getByTestId('paper-status-zoom').textContent(), '100%');
  const before = await page.getByTestId('paper-page').boundingBox();

  const tabs = page.getByRole('tab');
  await tabs.nth(3).click();
  await action(page, 'zoomIn').click();
  assert.equal(await page.getByTestId('paper-status-zoom').textContent(), '110%');
  const after = await page.getByTestId('paper-page').boundingBox();
  assert.ok(after!.width > before!.width, `${after!.width} > ${before!.width}`);
  await action(page, 'fit').click();
  assert.equal(await page.getByTestId('paper-status-zoom').textContent(), '100%');
  assert.deepEqual(errors, []);
  await context.close();
});

await check('the slide strip duplicates, moves and deletes a slide from its menu', async () => {
  const { page, context, errors, room } = await openPaper('Trip.slides', DECK);
  const strip = page.getByTestId('paper-filmstrip');
  await strip.waitFor();
  await strip.locator('[data-slide-index="0"]').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Duplicate slide' }).click();
  await roomHas(room, (t) => (t.match(/<Slide/g) ?? []).length === 4, 'a copy of the first slide was written');
  await page.waitForFunction(() => document.querySelectorAll('[data-testid=paper-filmstrip] [data-slide-index]').length === 4);

  // The copy has the same title, so move it (the second slide) and look
  // for the second "Trip plan" turning up after Gear.
  await strip.locator('[data-slide-index="1"]').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Move slide down' }).click();
  await roomHas(room, (t) => t.lastIndexOf('Trip plan') > t.indexOf('Gear'), 'the copy moved after Gear');

  await strip.locator('[data-slide-index="3"]').click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Delete slide' }).click();
  await roomHas(room, (t) => (t.match(/<Slide/g) ?? []).length === 3, 'the last slide was removed');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('the presenter shows the next slide and a clock', async () => {
  const { page, context, errors } = await openPaper('Trip.slides', DECK);
  await page.getByTestId('paper-present').click();
  const presenter = page.getByTestId('paper-presenter');
  await presenter.waitFor();
  await presenter.getByTestId('paper-present-next').waitFor();
  // Present starts where the cursor is, which is the last slide on a fresh
  // open. Go to the first one; the console then shows the slide after it.
  await page.keyboard.press('Home');
  await presenter.getByText('Gear', { exact: true }).first().waitFor();
  await presenter.getByTestId('paper-present-timer').getByText(/^\d\d:\d\d$/).waitFor();
  await page.keyboard.press('ArrowRight');
  await presenter.getByText('Route', { exact: true }).first().waitFor();
  await page.keyboard.press('ArrowRight');
  await presenter.getByText('Last slide').waitFor();
  await page.keyboard.press('Escape');
  await presenter.waitFor({ state: 'detached' });
  assert.deepEqual(errors, []);
  await context.close();
});

await check('Google-style keys set styles and lists, open find and replace, and show the shortcut sheet', async () => {
  const { page, context, errors, room } = await openPaper('Trip.paper', SAMPLE);
  await select(page, 'Kept');
  await page.keyboard.press('Control+Alt+2');
  await roomHas(room, (t) => t.includes('## Kept as it was.'), 'Ctrl Alt 2 made it a heading');
  await page.keyboard.press('Control+0');
  await roomHas(room, (t) => !t.includes('## Kept') && t.includes('\nKept as it was.'), 'Ctrl 0 made it body text');

  await caretAfter(page, 'as it was.');
  await page.keyboard.press('Control+Shift+8');
  await roomHas(room, (t) => t.includes('- Kept as it was.'), 'Ctrl Shift 8 made a bullet');
  await page.keyboard.press('Control+Shift+7');
  await roomHas(room, (t) => t.includes('1. Kept as it was.'), 'Ctrl Shift 7 made a numbered list');

  await page.keyboard.press('Control+h');
  await page.getByTestId('paper-find').waitFor();
  await page.getByTestId('paper-find-replace-input').waitFor();
  await page.keyboard.press('Escape');
  await page.getByTestId('paper-find').waitFor({ state: 'detached' });
  await page.keyboard.press('Control+/');
  await page.getByTestId('paper-shortcuts').waitFor();
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('the hover bar and the page menu act on the selected words', async () => {
  const { page, context, errors, room } = await openPaper('Trip.paper', SAMPLE);
  await select(page, 'water');
  const bar = page.locator('[data-quick-actions]');
  await bar.waitFor();
  await bar.locator('[data-action="strong"]').click();
  await roomHas(room, (t) => t.includes('take ***water***.'), 'the hover bar bolded the selection');

  await select(page, 'early');
  await text(page).locator('strong', { hasText: 'early' }).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Bold' }).click();
  await roomHas(room, (t) => t.includes('Leave early and take') && !t.includes('**early**'), 'the page menu removed the bold');
  await text(page).locator('strong', { hasText: 'water' }).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Keyboard shortcuts' }).waitFor();
  await page.getByRole('menuitem', { name: 'Find and replace' }).waitFor();
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('a plain document offers a packed copy, a packed one opens like any other and does not', async () => {
  const plain = await openPaper('Trip.paper', `Words here.\n\n${SAMPLE}`);
  await text(plain.page).getByText('Words here.').click({ button: 'right' });
  await plain.page.getByTestId('paper-page-menu').getByRole('menuitem', { name: 'Save a packed copy (one file with its pictures)' }).waitFor();
  if (process.env['LB12_SHOT']) await plain.page.screenshot({ path: `${process.env['LB12_SHOT']}/pack-menu.png` });
  assert.deepEqual(plain.errors, []);
  await plain.context.close();
  plain.room.close();

  const packed = await openPaper('Trip.paperx', `Words here.\n\n${SAMPLE}`);
  await text(packed.page).getByText('Words here.').click({ button: 'right' });
  await packed.page.getByTestId('paper-page-menu').waitFor();
  assert.equal(await packed.page.getByRole('menuitem', { name: /packed copy/ }).count(), 0, (await packed.page.getByRole('menuitem').allTextContents()).join('|'));
  assert.deepEqual(packed.errors, []);
  await packed.context.close();
  packed.room.close();
});

await check('the page menu offers what fits the link or the table under the pointer', async () => {
  const { page, context, errors, room } = await openPaper('Trip.paper', `See [the guide](https://example.com/guide) first.\n\n${SAMPLE}`);
  const menu = page.getByTestId('paper-page-menu');
  await text(page).getByText('first.').click({ button: 'right' });
  await menu.waitFor();
  assert.equal(await menu.getByRole('menuitem', { name: 'Open link' }).count(), 0, 'plain text has no link items');
  assert.equal(await menu.getByRole('menuitem', { name: 'Add row below' }).count(), 0, 'plain text has no table items');
  await page.keyboard.press('Escape');

  await text(page).locator('a', { hasText: 'the guide' }).click({ button: 'right' });
  await menu.getByRole('menuitem', { name: 'Open link' }).waitFor();
  await menu.getByRole('menuitem', { name: 'Copy link address' }).waitFor();
  await menu.getByRole('menuitem', { name: 'Remove link' }).click();
  await roomHas(room, (t) => t.includes('See the guide first.') && !t.includes('example.com/guide'), 'Remove link kept the words and dropped the address');

  await text(page).locator('td', { hasText: 'Lake' }).click({ button: 'right' });
  await menu.getByRole('menuitem', { name: 'Add row below' }).click();
  await roomHas(room, (t) => (t.match(/^\|/gm) ?? []).length === 4, 'Add row below made a third table row');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await check('presentation keys make, duplicate and present a slide', async () => {
  const { page, context, errors, room } = await openPaper('Trip.slides', DECK);
  await caretAfter(page, 'Route');
  await page.keyboard.press('Control+m');
  await roomHas(room, (t) => (t.match(/<Slide/g) ?? []).length === 4, 'Ctrl M made a slide');
  await page.keyboard.press('Control+Shift+d');
  await roomHas(room, (t) => (t.match(/<Slide/g) ?? []).length === 5, 'Ctrl Shift D duplicated a slide');
  await page.getByTestId('paper-filmstrip').focus();
  await page.keyboard.press('f');
  await page.getByTestId('paper-presenter').waitFor();
  await page.keyboard.press('Escape');
  assert.deepEqual(errors, []);
  await context.close();
  room.close();
});

await browser.close();
await closeServer();
for (const room of rooms) room.close();
finish();
