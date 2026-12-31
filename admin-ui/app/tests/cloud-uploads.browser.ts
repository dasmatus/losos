/* The upload notice of LosOS Cloud when a file of that name is already
 * there: it says a file needs an answer until it has one, and its three
 * answers stand on one line. */

import assert from './assert.ts';
import { answerCloud } from './cloud-box.ts';
import { launch, runner, serve, stash } from './harness.ts';
import { answerWalk } from './walk-box.ts';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

for (const [locale, words, finished] of [
  ['en-US', ['1 file needs an answer', 'Replace', 'Keep both', 'Skip'], 'Uploads finished'],
  ['de-DE', ['1 Datei braucht eine Antwort', 'Ersetzen', 'Beide behalten', 'Überspringen'], 'Uploads abgeschlossen'],
] as const) {
  await check(`a file already there asks before the uploads are finished (${locale})`, async () => {
    const page = await browser.newPage({ viewport: { width: 1280, height: 900 }, locale });
    await answerWalk(page, 0);
    await answerCloud(page, 0);
    await page.route('**/cloud/api/files/content?**', (route) =>
      route.fulfill({ status: 412, contentType: 'application/json', body: JSON.stringify({ code: 'exists', error: 'exists' }) }),
    );
    await page.goto(`${origin}/cloud/files`);
    await page.locator('[data-entry="Plans.md"]').waitFor();
    await page.locator('input[type=file]').first().setInputFiles(await stash('Plans.md', '# Plans'));
    const notice = page.locator('[data-uploads]');
    const [title, ...answers] = words;
    await notice.getByText(title).waitFor();
    assert.strictEqual(await notice.getByText(finished).count(), 0);
    const boxes = await Promise.all(answers.map((name) => notice.getByRole('button', { name, exact: true }).boundingBox()));
    assert.strictEqual(new Set(boxes.map((b) => Math.round(b!.y))).size, 1, 'the answers share a line');
    await page.close();
  });
}

await browser.close();
closeServer();
finish();
