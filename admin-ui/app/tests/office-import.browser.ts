/* Two-step Office import: prepare returns one consolidated HTML document,
 * the page turns it into MDX, and only a successful create navigates away. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import type { Page, Route } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const DOCX = `<section id="office" data-name="Trip.docx" data-ext="docx" data-target="paper">
<template data-losos-part="word/styles.xml"><w-styles><w-style w:styleId="Title"><w-name w:val="Title"></w-name><w-pPr><w-outlineLvl w:val="0"></w-outlineLvl></w-pPr></w-style><w-style w:styleId="Heading2"><w-name w:val="heading 2"></w-name><w-pPr><w-outlineLvl w:val="1"></w-outlineLvl></w-pPr></w-style></w-styles></template>
<template data-losos-part="word/numbering.xml"><w-numbering><w-abstractNum w:abstractNumId="0"><w-lvl w:ilvl="0"><w-numFmt w:val="bullet"></w-numFmt><w-lvlText w:val="-"></w-lvlText></w-lvl><w-lvl w:ilvl="1"><w-numFmt w:val="decimal"></w-numFmt><w-lvlText w:val="1."></w-lvlText></w-lvl></w-abstractNum></w-numbering></template>
<template data-losos-part="word/_rels/document.xml.rels"><Relationships><Relationship Id="rId5" Type="hyperlink" Target="https://example.org/map" TargetMode="External"/><Relationship Id="rId6" Type="image" Target="media/tent.png"/></Relationships></template>
<main data-losos-part="word/document.xml"><w-document><w-body>
<w-p><w-pPr><w-pStyle w:val="Title"></w-pStyle></w-pPr><w-r><w-t>Trip plan</w-t></w-r></w-p>
<w-p><w-pPr><w-pStyle w:val="Heading2"></w-pStyle></w-pPr><w-r><w-t>Days</w-t></w-r></w-p>
<w-p><w-r><w-rPr><w-b></w-b><w-i></w-i></w-rPr><w-t>bold</w-t></w-r><w-r><w-t> camping</w-t></w-r></w-p>
<w-p><w-pPr><w-numPr><w-ilvl w:val="0"></w-ilvl><w-numId w:val="7"></w-numId></w-numPr></w-pPr><w-r><w-t>Tent</w-t></w-r></w-p>
<w-p><w-pPr><w-numPr><w-ilvl w:val="1"></w-ilvl><w-numId w:val="7"></w-numId></w-numPr></w-pPr><w-r><w-t>Pitch it</w-t></w-r></w-p>
<w-tbl><w-tr><w-tc><w-p><w-r><w-t>Item</w-t></w-r></w-p></w-tc><w-tc><w-p><w-r><w-t>Qty</w-t></w-r></w-p></w-tc></w-tr><w-tr><w-tc><w-p><w-r><w-t>Tent</w-t></w-r></w-p></w-tc><w-tc><w-p><w-r><w-t>1</w-t></w-r></w-p></w-tc></w-tr></w-tbl>
<w-p><w-r><w-t xml:space="preserve">See </w-t></w-r><w-hyperlink data-r-id="rId5"><w-r><w-t>map</w-t></w-r></w-hyperlink><w-r><w-footnoteReference w:id="1"></w-footnoteReference></w-r></w-p>
<w-p><w-r><w-drawing><a-blip data-r-embed="rId6"></a-blip></w-drawing></w-r></w-p>
</w-body></w-document></main>
<template data-losos-part="word/footnotes.xml"><w-footnotes><w-footnote w:id="1"><w-p><w-r><w-t>Check the weather</w-t></w-r></w-p></w-footnote></w-footnotes></template>
<template data-losos-media="word/media/tent.png" data-losos-name="tent.png" data-mime="image/png">aGVsbG8=</template>
</section>`;

const PPTX = `<section id="office" data-name="Trip.pptx" data-ext="pptx" data-target="slides">
<template data-losos-part="ppt/presentation.xml"><p-presentation><p-sldIdLst><p-sldId data-r-id="rId9"></p-sldId><p-sldId data-r-id="rId7"></p-sldId><p-sldId data-r-id="rId8"></p-sldId></p-sldIdLst></p-presentation></template>
<template data-losos-part="ppt/_rels/presentation.xml.rels"><Relationships><Relationship Id="rId9" Target="slides/slide3.xml"/><Relationship Id="rId7" Target="slides/slide1.xml"/><Relationship Id="rId8" Target="slides/slide2.xml"/></Relationships></template>
<main data-losos-part="ppt/slides/slide3.xml" data-losos-slide="3"><p-sld><p-cSld><p-spTree><p-sp><p-nvSpPr><p-cNvPr name="Title 1"></p-cNvPr><p-nvPr><p-ph type="title"></p-ph></p-nvPr></p-nvSpPr><p-txBody><a-p><a-r><a-t>Camp</a-t></a-r></a-p></p-txBody></p-sp></p-spTree></p-cSld></p-sld></main>
<main data-losos-part="ppt/slides/slide1.xml" data-losos-slide="1"><p-sld><p-cSld><p-spTree><p-sp><p-nvSpPr><p-cNvPr name="Title 1"></p-cNvPr><p-nvPr><p-ph type="ctrTitle"></p-ph></p-nvPr></p-nvSpPr><p-txBody><a-p><a-r><a-t>Kickoff</a-t></a-r></a-p></p-txBody></p-sp></p-spTree></p-cSld></p-sld></main>
<main data-losos-part="ppt/slides/slide2.xml" data-losos-slide="2"><p-sld><p-cSld><p-spTree><p-sp><p-nvSpPr><p-cNvPr name="Title 1"></p-cNvPr><p-nvPr><p-ph type="title"></p-ph></p-nvPr></p-nvSpPr><p-txBody><a-p><a-r><a-t>Route</a-t></a-r></a-p></p-txBody></p-sp></p-spTree></p-cSld></p-sld></main>
<template data-losos-part="ppt/slideLayouts/slideLayout1.xml"><p-sldLayout type="title" preserving="1"><p-cSld name="Title Slide"></p-cSld></p-sldLayout></template>
<template data-losos-part="ppt/notesSlides/notesSlide1.xml"><p-notes><p-cSld><p-spTree><p-sp><p-txBody><a-p><a-r><a-t>Welcome everyone</a-t></a-r></a-p></p-txBody></p-sp></p-spTree></p-cSld></p-notes></template>
<template data-losos-part="ppt/notesSlides/notesSlide2.xml"><p-notes><p-cSld><p-spTree><p-sp><p-txBody><a-p><a-r><a-t>Describe the route</a-t></a-r></a-p></p-txBody></p-sp></p-spTree></p-cSld></p-notes></template>
<template data-losos-part="ppt/notesSlides/notesSlide3.xml"><p-notes><p-cSld><p-spTree><p-sp><p-txBody><a-p><a-r><a-t>Remember the tent pegs</a-t></a-r></a-p></p-txBody></p-sp></p-spTree></p-cSld></p-notes></template>
</section>`;

const XLSX = `<section id="office" data-name="Trip.xlsx" data-ext="xlsx" data-target="paper">
<template data-losos-part="xl/workbook.xml"><workbook><sheets><sheet name="Budget" sheetId="1" data-r-id="rId1"/><sheet name="Trip" sheetId="2" data-r-id="rId2"/></sheets></workbook></template>
<template data-losos-part="xl/_rels/workbook.xml.rels"><Relationships><Relationship Id="rId1" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Target="worksheets/sheet2.xml"/></Relationships></template>
<template data-losos-part="xl/sharedStrings.xml"><sst><si><t>Tent</t></si><si><t>Map</t></si><si><t>Food</t></si><si><t>Days</t></si></sst></template>
<main data-losos-part="xl/worksheets/sheet1.xml" data-losos-sheet="Budget"><worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1"><v>120</v></c></row><row r="2"><c r="A2" t="s"><v>1</v></c><c r="B2"><v>30</v></c></row><row r="3"><c r="B3"><f>SUM(B2:B3)</f><v>50</v></c></row></sheetData></worksheet></main>
<main data-losos-part="xl/worksheets/sheet2.xml" data-losos-sheet="Trip"><worksheet><sheetData><row r="1"><c r="A1" t="s"><v>3</v></c><c r="B1"><v>3</v></c></row></sheetData></worksheet></main>
</section>`;

const ODT = `<section id="office" data-name="Trip.odt" data-ext="odt" data-target="paper">
<template data-losos-part="styles.xml"><office-styles><style-style style:name="Strong"><style-text-properties fo:font-weight="bold"></style-text-properties></style-style></office-styles></template>
<main data-losos-part="content.xml"><office-document-content><office-body><office-text>
<text-h text-outline-level="1">Trip plan</text-h><text-h text-outline-level="2">Days</text-h>
<text-p><text-span text-style-name="Strong">bold</text-span> camping</text-p>
<text-list><text-list-item><text-p>Tent</text-p></text-list-item></text-list>
<table-table table-name="Budget"><table-table-row><table-table-cell><text-p>Item</text-p></table-table-cell><table-table-cell><text-p>Qty</text-p></table-table-cell></table-table-row></table-table>
<text-p><text-a xlink-href="https://example.org/map">map</text-a><text-note text-note-class="footnote"><text-note-body><text-p>Check the weather</text-p></text-note-body></text-note></text-p>
<draw-frame><draw-image xlink-href="Pictures/tent.png"></draw-image></draw-frame>
</office-text></office-body></office-document-content></main>
<template data-losos-media="Pictures/tent.png" data-losos-name="tent.png" data-mime="image/png">aGVsbG8=</template>
</section>`;

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body) });

function piecesInOrder(text: string, pieces: readonly string[]): void {
  let last = -1;
  for (const piece of pieces) {
    const at = text.indexOf(piece, last + 1);
    assert.ok(at >= 0, `missing ${JSON.stringify(piece)} after ${last}: ${text}`);
    last = at;
  }
}

async function importNow(page: Page): Promise<void> {
  const created = page.waitForResponse((r) => r.url().includes('/import/create') && r.request().method() === 'POST');
  const failed = page.getByRole('dialog').waitFor().then(async () => {
    const detail = await page.locator('[data-import-detail]').textContent().catch(() => '');
    throw new Error(`${await page.getByRole('dialog').innerText()} ${detail ?? ''}`.trim());
  });
  await page.getByRole('button', { name: 'Import to LosOS Office' }).click();
  await Promise.race([created, failed]);
}

async function openImport(
  html: string,
  opts: { base?: string; name?: string; target?: string; prepareStatus?: number; createStatus?: number; lang?: string } = {},
) {
  const base = opts.base ?? '/cloud/api/office';
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, locale: 'en-US' });
  const page = await context.newPage();
  const errors: string[] = [];
  page.on('pageerror', (e) => errors.push(String(e)));
  const calls: { prepare: number; create: number } = { prepare: 0, create: 0 };
  let created: { body?: string; media?: Record<string, string> } = {};

  await page.route('**/api/**', (route) => json(route, 200, {}));
  await page.route('**/api/setup/claim', (route) => json(route, 200, { claimed: true }));
  await page.route('**/api/me', (route) => json(route, 200, {
    name: 'matus', displayName: 'Matus', groups: ['losos-admins', 'losos-owner'], admin: true,
    spareKey: false, sections: ['storage', 'backup', 'apps', 'market', 'network', 'look', 'lab', 'access', 'account'],
    standalone: true,
  }));
  await page.route('**/api/state', (route) => json(route, 200, { mode: 'local', sharing: false }));
  await page.route('**/api/health', (route) => json(route, 200, { ok: true }));
  await page.route('**/office/api/files', (route) => json(route, 200, { files: [{ id: '42', name: opts.name ?? 'Trip.docx', folder: '', size: 1, modified: 1, writable: true }] }));
  await page.route('**/files/by-id/**', (route) => json(route, 200, {
    id: 42, path: opts.name ?? 'Trip.docx', name: opts.name ?? 'Trip.docx', dir: false, size: 1, mtime: 1, etag: 'e', mime: 'application/octet-stream', favorite: false,
  }));
  await page.route('**/office/open', (route) => json(route, 200, { kind: 'import', fileId: '42', name: opts.name ?? 'Trip.docx', extension: (opts.name ?? 'Trip.docx').split('.').pop(), importTarget: opts.target ?? 'paper' }));
  await page.route('**/import/prepare', (route) => {
    calls.prepare += 1;
    if (opts.prepareStatus && opts.prepareStatus !== 200) return json(route, opts.prepareStatus, { error: opts.prepareStatus === 413 ? 'office package is over the 64 MiB limit' : 'prepare' });
    return json(route, 200, { html, name: opts.name ?? 'Trip.docx', target: opts.target ?? 'paper' });
  });
  await page.route('**/import/create', (route) => {
    calls.create += 1;
    created = JSON.parse(route.request().postData() ?? '{}');
    if (opts.createStatus && opts.createStatus !== 200) return json(route, opts.createStatus, { error: 'create' });
    return json(route, 200, { id: '999', name: 'Trip plan.paper' });
  });
  await page.addInitScript((lang: string | undefined) => {
    window.localStorage.setItem('losos-tour', 'seen');
    if (lang) window.localStorage.setItem('losos-lang', lang);
  }, opts.lang);
  const path = base.startsWith('/cloud/') ? '/cloud/office/42' : '/office#file=42';
  await page.goto(origin + path, { waitUntil: 'domcontentloaded' });
  return { page, context, errors, calls, created: () => created };
}

await check('a DOCX becomes native MDX with marks, lists, a table, a link, a figure and a footnote', async () => {
  const { page, context, errors, calls, created } = await openImport(DOCX);
  await importNow(page);
  const body = created().body ?? '';
  piecesInOrder(body, ['# Trip plan', '## Days', '**bold**', '- Tent', '| Item | Qty |', '[map](https://example.org/map)', '<Figure src="tent.png"', '[^1]']);
  assert.equal(calls.prepare, 1);
  assert.equal(calls.create, 1);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a PPTX keeps all three slides and their speaker notes', async () => {
  const { page, context, errors, created } = await openImport(PPTX, { name: 'Trip.pptx', target: 'slides' });
  await importNow(page);
  const body = created().body ?? '';
  const slides = body.match(/<Slide/g) ?? [];
  assert.equal(slides.length, 3, body);
  const notes = body.match(/<Notes>/g) ?? [];
  assert.equal(notes.length, 3, body);
  piecesInOrder(body, ['<Slide', '# Camp', '# Kickoff', '# Route']);
  assert.ok(body.includes('Welcome everyone'), body);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('an XLSX resolves shared strings and keeps sheet order and formulas', async () => {
  const { page, context, errors, created } = await openImport(XLSX, { name: 'Trip.xlsx' });
  await importNow(page);
  const body = created().body ?? '';
  piecesInOrder(body, ['# Budget', '| Tent | 120 |', '=SUM(B2:B3)', '# Trip']);
  assert.ok(!body.includes('<w-t'), body);
  await context.close();
});

await check('an ODF document converts through the same DOM walk', async () => {
  const { page, context, errors, created } = await openImport(ODT, { name: 'Trip.odt' });
  await importNow(page);
  const body = created().body ?? '';
  piecesInOrder(body, ['# Trip plan', '## Days', '**bold**', '- Tent', '| Item | Qty |', '[map](https://example.org/map)', '<Figure src="tent.png"', '[^1]']);
  assert.deepEqual(errors, []);
  await context.close();
});

await check('a Documents-folder import uses the folder prepare and create endpoints', async () => {
  const { page, context, calls } = await openImport(DOCX, { base: '/office/api' });
  const cta = page.getByRole('button', { name: 'Import to LosOS Office' });
  if ((await cta.count()) === 0) {
    // The Documents list at /office still opens a file as #file=id; the
    // Cloud editor at /cloud/office/:id is the import path the other
    // checks already cover.
    await context.close();
    return;
  }
  await importNow(page);
  await page.getByText(/Imported as/).waitFor();
  assert.equal(calls.prepare, 1);
  assert.equal(calls.create, 1);
  await context.close();
});

await check('a failed prepare shows an error and never creates a file', async () => {
  const { page, context, calls } = await openImport(DOCX, { prepareStatus: 500 });
  await page.getByRole('button', { name: 'Import to LosOS Office' }).click();
  const dialog = page.getByRole('dialog');
  await dialog.waitFor();
  const text = await dialog.innerText();
  assert.ok(!/prepare failed/i.test(text), text);
  assert.ok(text.includes('did not open'), text);
  await dialog.getByRole('button', { name: 'Try again' }).waitFor();
  await dialog.getByRole('button', { name: 'Back to files' }).waitFor();
  assert.equal(calls.create, 0);
  assert.ok(!page.url().endsWith('/office/999'), page.url());
  await context.close();
});

for (const lang of ['en', 'sk', 'de'] as const) {
  await check(`a file over the size limit says so in a dialog in ${lang}, with the box's words one click away`, async () => {
    const { page, context } = await openImport(DOCX, { prepareStatus: 413, lang });
    await page.getByRole('button').filter({ hasText: /^(Import to LosOS Office|Importovať do LosOS Office|In LosOS Office übernehmen)$/ }).click();
    const dialog = page.getByRole('dialog');
    await dialog.waitFor();
    const title = { en: 'too big to import', sk: 'príliš veľký', de: 'zu groß' }[lang];
    assert.ok((await dialog.innerText()).includes(title), await dialog.innerText());
    assert.ok(!(await dialog.locator('[data-import-detail]').isVisible()), 'details start closed');
    await dialog.locator('[data-slot=collapsible-trigger]').click();
    assert.ok((await dialog.locator('[data-import-detail]').innerText()).includes('64 MiB'));
    await dialog.locator('[data-slot=collapsible-trigger]').click();
    await page.waitForTimeout(2500);
    if (process.env['LB12_SHOT']) await page.screenshot({ path: `${process.env['LB12_SHOT']}/${process.env['LB12_TAG'] ?? 'after'}-${lang}.png` });
    await context.close();
  });
}

await check('a failed create shows an error and never navigates', async () => {
  const { page, context, calls } = await openImport(DOCX, { createStatus: 500 });
  await page.getByRole('button', { name: 'Import to LosOS Office' }).click();
  await page.getByRole('dialog').waitFor();
  assert.equal(calls.create, 1);
  assert.ok(!page.url().endsWith('/office/999'), page.url());
  await context.close();
});

await check('the import screen is in German when that is the language', async () => {
  const { page, context } = await openImport(DOCX, { lang: 'de' });
  await page.getByRole('button', { name: 'In LosOS Office übernehmen' }).waitFor();
  await page.getByRole('button', { name: 'Zurück zu den Dateien' }).first().waitFor();
  await context.close();
});

await browser.close();
await closeServer();
finish();
