/* The emoji picker LosOS Chat and LosOS Office share (src/emoji/), on a
 * harness page under the admin CSP: it opens over the Markdown field,
 * search finds an emoji by its English, Slovak or German words and puts
 * it in at the caret, the keyboard walks the grid, the skin tone and the
 * recent picks are remembered, a category tab scrolls to its group, a
 * reaction-style trigger hands the pick over, and none of it logs a page
 * error or a policy violation. */

import type { Page } from "playwright";
import tailwind from "bun-plugin-tailwind";
import { losos } from "../bundler";
import assert from "./assert.ts";
import { ADMIN_CSP, launch, runner } from "./harness.ts";

declare global {
  interface Window {
    __reactions: string[];
    __violations?: string[];
  }
}

const outdir = `${Bun.env.TMPDIR ?? "/tmp"}/emoji-picker-${crypto.randomUUID()}`;
const built = await Bun.build({
  entrypoints: [`${import.meta.dir}/fixtures/emoji-picker/index.html`],
  outdir,
  root: `${import.meta.dir}/..`,
  target: "browser",
  splitting: true,
  plugins: [tailwind, losos({ publicPath: "/", workers: new Map() })],
  define: { "process.env.NODE_ENV": '"development"' },
});
if (!built.success) throw new Error(`bundling the emoji picker harness failed:\n${built.logs.join("\n")}`);

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(req) {
    const path = new URL(req.url).pathname;
    const file = Bun.file(`${outdir}/${path === "/" ? "tests/fixtures/emoji-picker/index.html" : path.replace(/^\/+/, "")}`);
    if (path.includes("..") || !(await file.exists())) return new Response("not found", { status: 404 });
    return new Response(file, { headers: { "Content-Security-Policy": ADMIN_CSP } });
  },
});

const { check, finish } = runner();
const browser = await launch();

async function open(locale = "en-US"): Promise<{ page: Page; done: () => Promise<void> }> {
  const context = await browser.newContext({ viewport: { width: 900, height: 800 }, locale });
  const page = await context.newPage();
  const problems: string[] = [];
  page.on("pageerror", (error) => problems.push(error.message));
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener("securitypolicyviolation", (e) => window.__violations?.push(`${e.violatedDirective} ${e.blockedURI}`));
  });
  await page.goto(`http://127.0.0.1:${server.port}/`);
  const done = async (): Promise<void> => {
    assert.deepEqual(await page.evaluate(() => window.__violations ?? []), [], "CSP violations");
    assert.deepEqual(problems, [], "page errors");
    await context.close();
  };
  return { page, done };
}

const field = (page: Page) => page.getByRole("textbox", { name: "Message", exact: true });
const picker = (page: Page) => page.locator("[data-slot=emoji-picker]");
const search = (page: Page) => picker(page).getByRole("searchbox");
const cells = (page: Page) => picker(page).locator("[data-slot=emoji-grid] button");

async function openPicker(page: Page, name = "Emoji"): Promise<void> {
  await page.getByRole("button", { name, exact: true }).click();
  await cells(page).first().waitFor();
}

try {
  await check("search puts the first hit in at the caret and gives focus back", async () => {
    const { page, done } = await open();
    await field(page).click();
    await page.keyboard.insertText("ab");
    await page.keyboard.press("ArrowLeft");
    await openPicker(page);
    assert.equal(await search(page).evaluate((el) => el === document.activeElement), true, "the search field takes focus");
    if (Bun.env.EMOJI_SHOTS) await page.screenshot({ path: `${Bun.env.EMOJI_SHOTS}/open.png` });
    await search(page).fill("thumbs up");
    assert.equal(await cells(page).first().textContent(), "👍");
    if (Bun.env.EMOJI_SHOTS) await page.screenshot({ path: `${Bun.env.EMOJI_SHOTS}/search.png` });
    await search(page).press("Enter");
    await picker(page).waitFor({ state: "detached" });
    assert.equal(await field(page).getAttribute("data-value"), "a👍b");
    await page.keyboard.insertText("c");
    assert.equal(await field(page).getAttribute("data-value"), "a👍cb", "the caret lands after the emoji");
    await done();
  });

  await check("Enter pressed before the list has loaded puts the first hit in once it has", async () => {
    const { page, done } = await open();
    const list = Promise.withResolvers<void>();
    await page.route("**/*", async (route) => {
      await list.promise;
      await route.continue();
    });
    await page.getByRole("button", { name: "Emoji", exact: true }).click();
    await search(page).fill("fish");
    await search(page).press("Enter");
    assert.equal(await cells(page).count(), 0, "the list is still on its way");
    list.resolve();
    await picker(page).waitFor({ state: "detached", timeout: 5000 });
    assert.equal(await field(page).getAttribute("data-value"), "🐟");
    await done();
  });

  await check("the arrow keys walk the grid and Enter picks", async () => {
    const { page, done } = await open();
    await openPicker(page);
    await search(page).press("ArrowDown");
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("ArrowDown");
    const chosen = await page.evaluate(() => document.activeElement?.textContent ?? "");
    assert.equal(await cells(page).nth(9).textContent(), chosen, "Down keeps the column");
    await page.keyboard.press("ArrowUp");
    await page.keyboard.press("ArrowUp");
    assert.equal(await search(page).evaluate((el) => el === document.activeElement), true, "Up from the first row goes back to search");
    await search(page).press("ArrowDown");
    await page.keyboard.press("Enter");
    assert.equal(await field(page).getAttribute("data-value"), "😀");
    await done();
  });

  await check("the skin tone and recent picks are remembered", async () => {
    const { page, done } = await open();
    await openPicker(page);
    await picker(page).getByRole("radio", { name: "Medium", exact: true }).click();
    await search(page).fill("thumbs up");
    assert.equal(await cells(page).first().textContent(), "👍🏽");
    await cells(page).first().click();
    await openPicker(page);
    assert.equal(await picker(page).getByRole("radio", { name: "Medium", exact: true }).getAttribute("aria-checked"), "true");
    assert.equal(await picker(page).locator("[data-section=recent] h3").textContent(), "Recently used");
    assert.equal(await picker(page).locator("[data-section=recent] button").first().textContent(), "👍🏽");
    await done();
  });

  await check("a category tab ends a search and scrolls to its group", async () => {
    const { page, done } = await open();
    await openPicker(page);
    await search(page).fill("flag");
    const flags = picker(page).getByRole("button", { name: "Flags", exact: true });
    await flags.click();
    assert.equal(await search(page).inputValue(), "", "a tab ends the search");
    assert.equal(await flags.getAttribute("aria-pressed"), "true");
    assert.ok((await picker(page).locator("[data-slot=emoji-grid]").evaluate((el) => el.scrollTop)) > 1000, "scrolled down to the flags");
    await done();
  });

  await check("Slovak and German words find emoji, English too", async () => {
    for (const [locale, word, label] of [["sk-SK", "usmev", "Smajlíky a emócie"], ["de-DE", "Daumen", "Smileys und Emotionen"]] as const) {
      const { page, done } = await open(locale);
      await openPicker(page);
      assert.equal(await picker(page).locator("[data-section='0'] h3").textContent(), label);
      await search(page).fill(word);
      assert.ok((await cells(page).count()) > 0, `${locale} finds ${word}`);
      await search(page).fill("thumbs up");
      assert.equal(await cells(page).first().textContent(), "👍", `${locale} still finds English words`);
      await search(page).fill("zzzqqq");
      await picker(page).locator("p").waitFor();
      await done();
    }
  });

  await check("a reaction trigger hands the pick over", async () => {
    const { page, done } = await open();
    await openPicker(page, "More reactions");
    await search(page).fill("party popper");
    await cells(page).first().click();
    assert.deepEqual(await page.evaluate(() => window.__reactions), ["🎉"]);
    await done();
  });
} finally {
  await browser.close();
  await server.stop(true);
}
finish();
