/* Hard scrolling in a big sheet: in every frame the whole box is full of the
 * cells that belong there, and only the ones in view are in the document.
 *
 *   bun tests/sheets-scroll.browser.ts */

import type { Page } from "playwright";
import assert from "./assert.ts";
import { launch, runner } from "./harness.ts";
import { type Row, Service, sheetsPage } from "./sheets-service.ts";

const browser = await launch();
const { open, close } = await sheetsPage(browser);
const { check, finish } = runner();

const columns = Array.from({ length: 60 }, (_, place) => [`Col ${place}`, "text"] as [string, string]);
const rows: Row[] = Array.from({ length: 2000 }, (_, index) => ({
  _row: index + 1,
  cells: Object.fromEntries(columns.map((_column, place) => [`c${place}`, { raw: `r${index + 1}c${place}`, value: `r${index + 1}c${place}` }])),
}));

/** Looks at the box once per frame, just before it is painted, until told to
 *  stop. Answers what was wrong and how many frames were scrolled ones. */
const watch = (page: Page) =>
  page.evaluate(() => {
    const grid = document.querySelector<HTMLElement>('[data-testid="sheets-grid"]')!;
    const seen = { frames: 0, moved: 0, wrong: [] as string[], most: 0, stop: false };
    (window as unknown as { seen: typeof seen }).seen = seen;
    let last = "";
    const look = () => {
      const box = grid.getBoundingClientRect();
      const at = `${grid.scrollTop}:${grid.scrollLeft}`;
      seen.frames++;
      if (at !== last) seen.moved++;
      last = at;
      seen.most = Math.max(seen.most, grid.querySelectorAll("td").length);
      for (let across = 0; across < 6; across++) {
        for (let down = 0; down < 8; down++) {
          const x = 48 + 5 + ((grid.clientWidth - 60) * across) / 5;
          let y = 40 + 5 + ((grid.clientHeight - 60) * down) / 7;
          // Not on the line between two rows, where a pixel is rounded.
          const into = (grid.scrollTop + y - 40) % 36;
          y += into < 2 ? 2 : into > 34 ? -2 : 0;
          // Named columns are 176 px wide and rows 36 px high.
          const row = Math.floor((grid.scrollTop + y - 40) / 36) + 1;
          const column = Math.floor((grid.scrollLeft + x - 48) / 176);
          const want = `${row}:f${column}`;
          const cell = document.elementFromPoint(box.left + x, box.top + y)?.closest<HTMLElement>("[data-cell]");
          const shown = cell?.querySelector("input")?.value ?? cell?.textContent;
          if (column < 60 && row <= 2000 && (cell?.dataset["cell"] !== want || shown !== `r${row}c${column}`)) seen.wrong.push(`${at} wanted ${want}, found ${cell?.dataset["cell"]} "${shown}"`);
        }
      }
      if (!seen.stop) requestAnimationFrame(look);
    };
    requestAnimationFrame(look);
  });

const seen = (page: Page) =>
  page.evaluate(() => {
    const { seen } = window as unknown as { seen: { frames: number; moved: number; wrong: string[]; most: number; stop: boolean } };
    seen.stop = true;
    return { ...seen, wrong: seen.wrong.slice(0, 3) };
  });

const flings: [name: string, across: number, down: number][] = [
  ["down", 0, 2600],
  ["sideways", 1900, 0],
  ["both ways at once", 1300, 2100],
];
for (const [name, across, down] of flings) {
  await check(`a hard fling ${name} never shows a gap`, async () => {
    const { page, errors } = await open(new Service(columns, rows));
    await page.getByTestId("sheets-grid").hover();
    await watch(page);
    for (const way of [1, 1, 1, -1, 1, -1, -1, 1]) await page.mouse.wheel(way * across, way * down);
    await page.waitForTimeout(500);
    const { wrong, moved, most } = await seen(page);
    assert.deepEqual(wrong, []);
    assert.equal(moved >= 3, true, `only ${moved} frames moved`);
    assert.equal(most < 900, true, `${most} cells were drawn at once`);
    assert.deepEqual(errors, []);
    await page.close();
  });
}

await check("the scroll bar thrown from end to end never shows a gap", async () => {
  const { page, errors } = await open(new Service(columns, rows));
  await watch(page);
  await page.getByTestId("sheets-grid").evaluate(async (grid) => {
    for (let step = 0; step < 40; step++) {
      grid.scrollTo((step * 7919) % (grid.scrollWidth - grid.clientWidth), (step * 104_729) % 70_000);
      await new Promise(requestAnimationFrame);
    }
  });
  const { wrong, moved } = await seen(page);
  assert.deepEqual(wrong, []);
  assert.equal(moved >= 30, true, `only ${moved} frames moved`);
  assert.deepEqual(errors, []);
  await page.close();
});

await check("the cursor and what is typed outlive a scroll far away", async () => {
  const service = new Service(columns, structuredClone(rows));
  const { page, errors } = await open(service);
  await page.locator('[data-cell="3:f1"]').click();
  await page.keyboard.type("!");
  await page.getByTestId("sheets-grid").evaluate((grid) => grid.scrollTo(5000, 50_000));
  await page.locator('[data-cell^="1390:"]').first().waitFor();
  await page.keyboard.type("?");
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => document.querySelector<HTMLInputElement>('[data-testid="sheets-name-box"]')!.value === "B4");
  for (let tries = 0; service.sent.length === 0 && tries < 50; tries++) await Bun.sleep(30);
  assert.equal(service.value(3, 1), "r3c1!?");
  assert.equal(await page.locator('[data-cell="4:f1"]').isVisible(), true, "the grid did not go back to the cursor");
  assert.deepEqual(errors, []);
  await page.close();
});

await browser.close();
await close();
finish();
