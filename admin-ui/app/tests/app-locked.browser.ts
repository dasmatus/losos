/* The web UI in the LosOS app, which holds Object.prototype still on every
 * page (src-tauri/src/locked.js). Versions up to 0.9.1 froze it, and a
 * library that set a `constructor` or `toString` of its own while it loaded
 * then kept Chat from opening, so every script is loaded both ways. */

import { Glob } from "bun";
import type { Page } from "playwright";
import assert from "./assert.ts";
import { chatBox } from "./chat-homeserver.ts";
import { launch, runner, serve } from "./harness.ts";

const locked = await Bun.file(`${import.meta.dirname}/../src-tauri/src/locked.js`).text();
const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const scripts = (await Array.fromAsync(new Glob("*.js").scan({ cwd: `${import.meta.dirname}/../dist/assets` }))).filter((name) => !name.includes("worker"));

async function chat(lock: string): Promise<Page> {
  const context = await browser.newContext({ locale: "en-US", serviceWorkers: "block" });
  await context.addInitScript(() => ["losos-tour", "losos-tour:matus"].forEach((key) => localStorage.setItem(key, "seen")));
  await context.addInitScript(lock);
  const page = await context.newPage();
  await chatBox(page);
  await page.goto(`${origin}/chat/`);
  return page;
}

/** Why each script that does not load does not. A page's own script asks for
 *  that page's element first, which is not here. */
const refused = (page: Page) =>
  page.evaluate(async (names) => {
    const said: string[] = [];
    for (const name of names) {
      await import(`/assets/${name}`).catch((error: Error) => said.push(`${name}: ${error.message}`));
    }
    return said.filter((line) => !/#[\w-]+ is missing from /.test(line));
  }, scripts);

for (const [app, lock] of [["the app", locked], ["the app up to 0.9.1", "Object.freeze(Object.prototype)"]] as const) {
  const page = await chat(lock);
  await check(`${app} opens Chat`, async () => {
    await page.getByRole("button", { name: /^Budget/ }).first().waitFor({ timeout: 30_000 });
    assert.equal(await page.getByTestId("no-page").count(), 0);
  });
  await check(`every script of the web UI loads in ${app}`, async () => assert.deepEqual(await refused(page), []));
  await page.context().close();
}

await check("the app's lock holds, and an object may still have a name of its own", async () => {
  const page = await browser.newPage();
  await page.addInitScript(locked);
  await page.goto(`${origin}/`);
  const found = await page.evaluate(() => {
    const own: Record<string, unknown> = {};
    own.toString = () => "own";
    const refuses = (act: () => void) => {
      try {
        act();
        return false;
      } catch {
        return true;
      }
    };
    const shared = Object.prototype as unknown as Record<string, unknown>;
    return {
      own: String(own),
      keys: Object.keys(own),
      others: String({}),
      made: {}.constructor === Object,
      changed: refuses(() => (shared.toString = () => "taken")),
      added: Reflect.set(shared, "polluted", true),
      defined: refuses(() => Object.defineProperty(shared, "valueOf", { value: null })),
      frozen: Object.isFrozen(Object.prototype),
    };
  });
  assert.deepEqual(found, { own: "own", keys: ["toString"], others: "[object Object]", made: true, changed: true, added: false, defined: true, frozen: true });
});

await browser.close();
await close();
finish();
