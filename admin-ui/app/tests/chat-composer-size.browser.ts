/* Browser checks: the chat composer shrinks back to one line once its
 * message is sent, and its drawn cursor shows on the dark theme. */

import type { Page } from "playwright";
import assert from "./assert.ts";
import { launch, runner } from "./harness.ts";
import { origin, server } from "./chat-composer-server.ts";

const { check, finish } = runner();
const browser = await launch();

/** The composer's height in pixels, read from its editor. */
async function height(page: Page): Promise<number> {
  return page.locator('[data-testid="composer"] .cm-editor').evaluate((el) => Math.round(el.getBoundingClientRect().height));
}

try {
  const context = await browser.newContext({ viewport: { width: 900, height: 700 }, colorScheme: "dark", locale: "en-US" });
  const page = await context.newPage();
  await page.goto(origin);
  const field = page.getByRole("textbox", { name: "Message", exact: true });
  await field.waitFor();

  await check("the composer grows with what is typed and shrinks back after sending", async () => {
    const empty = await height(page);
    await field.click();
    for (let line = 1; line <= 5; line += 1) {
      await page.keyboard.insertText(`line ${line}`);
      if (line < 5) await page.keyboard.press("Shift+Enter");
    }
    const tall = await height(page);
    assert.ok(tall > empty * 2, `five lines should be taller than one (${tall} vs ${empty})`);
    await page.keyboard.press("Enter");
    await page.waitForFunction(() => (window as unknown as { __sent: string[] }).__sent.length === 1);
    await page.waitForTimeout(100);
    assert.equal(await height(page), empty, "the composer is one line again after sending");
  });

  await check("the cursor is drawn in the accent, not black", async () => {
    await field.click();
    const colours = await field.evaluate((el) => {
      const root = el.getRootNode() as ShadowRoot;
      const cursor = root.querySelector(".cm-cursor");
      const probe = document.createElement("span");
      probe.style.color = "var(--accent)";
      el.append(probe);
      const accent = getComputedStyle(probe).color;
      probe.remove();
      return { cursor: cursor === null ? null : getComputedStyle(cursor).borderLeftColor, accent };
    });
    assert.ok(colours.cursor !== null, "the editor draws a cursor");
    assert.notEqual(colours.cursor, "rgb(0, 0, 0)", "the cursor is not black");
    assert.equal(colours.cursor, colours.accent, "the cursor has the accent colour");
  });
  await context.close();
} finally {
  await browser.close();
  server.stop(true);
}

finish();
