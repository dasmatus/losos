/* The conversations in the sidebar look like its other entries, the same on
 * the chat page and on every other, and a room switched to SDSMM has no
 * message box. The homeserver is chat-homeserver.ts. */

import type { Locator, Page } from "playwright";
import assert from "./assert.ts";
import { chatBox, Id } from "./chat-homeserver.ts";
import { launch, runner, serve } from "./harness.ts";

enum Status {
  Path = "**/api/chat/super-duper-secure",
}

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: "en-US" });
await context.addInitScript(() => ["losos-tour", "losos-tour:matus"].forEach((key) => localStorage.setItem(key, "seen")));

async function open(path: string, suggestions = false): Promise<Page> {
  const page = await context.newPage();
  await chatBox(page);
  await page.route(Status.Path, (route) => route.fulfill({ json: { on: true, suggestions } }));
  await page.goto(origin + path);
  return page;
}

/** What a person sees of a row: its size, its place, its letters, its icon. */
function looks(row: Locator): Promise<object> {
  return row.evaluate((element) => {
    const { font, color, borderRadius } = getComputedStyle(element);
    const { x, width, height } = element.getBoundingClientRect();
    const icons = element.querySelectorAll("svg, img").length;
    return { font, color, borderRadius, x, width, height, icons };
  });
}

const rows = (page: Page, name: string) => page.locator("[data-slot=sidebar] [data-slot=sidebar-menu-sub-button]").filter({ hasText: name });
const headings = (page: Page) => page.locator("[data-slot=sidebar] [data-slot=sidebar-menu-item] h2").allInnerTexts();
const composer = (page: Page) => page.getByRole("textbox", { name: "Message Budget" });

const chat = await open("/chat/");
await rows(chat, "Holiday").waitFor({ timeout: 30_000 });
const other = await open("/wikis");
await other.getByRole("heading", { name: "Wiki", level: 1 }).click();
await other.locator("[data-slot=sidebar-menu-item]", { has: other.getByRole("link", { name: "Chat", exact: true }) }).locator("[data-slot=sidebar-menu-action]").click();
await rows(other, "Holiday").waitFor();

await check("a conversation is the same row on the chat page and on another page", async () => {
  for (const name of ["Eva", "Holiday"]) {
    const [here, there] = [await looks(rows(chat, name)), await looks(rows(other, name))];
    assert.deepEqual(here, there, `${name}: ${JSON.stringify(here)} is not ${JSON.stringify(there)}`);
  }
});

await check("both lists have the same parts under the same names", async () => {
  const there = await headings(other);
  assert.deepEqual(there, ["People", "Rooms"]);
  const here = await headings(chat);
  assert.deepEqual(here.filter((title) => there.includes(title)), there, `the chat page has ${here.join(", ")}`);
});

await check("rows of one level are equally high and none is cut at the side", async () => {
  const boxes = await chat.locator("[data-slot=sidebar] section [data-slot=sidebar-menu-sub-button]").evaluateAll((all) => {
    const edge = document.querySelector("[data-slot=sidebar]")?.getBoundingClientRect().right ?? 0;
    // A thread, one level further in, has no tile around its icon.
    return all.map((row) => ({ height: row.getBoundingClientRect().height, inside: row.getBoundingClientRect().right <= edge, thread: row.closest("section ul ul") !== null }));
  });
  const heights = (threads: boolean): number => new Set(boxes.filter(({ thread }) => thread === threads).map(({ height }) => height)).size;
  assert.ok(boxes.length >= 3, `${boxes.length} rows`);
  assert.equal(heights(false), 1, JSON.stringify(boxes));
  assert.equal(heights(true), 1, JSON.stringify(boxes));
  assert.ok(boxes.every(({ inside }) => inside), "a row sticks out of the sidebar");
});

await check("the last message in a row's tooltip keeps inside it, a long link too", async () => {
  await rows(chat, "Holiday").hover();
  const tip = chat.locator("[data-slot=hint-popup]");
  await tip.waitFor();
  const size = await tip.evaluate((box) => ({ drawn: box.clientWidth, text: box.scrollWidth, height: box.clientHeight }));
  assert.ok(size.text <= size.drawn, `the text is ${size.text} wide, the tooltip ${size.drawn}`);
  assert.ok(size.height < 100, `the tooltip is ${size.height} high`);
  await chat.mouse.move(900, 400);
});

await check("a room switched to SDSMM has no message box, reply or edit; its threads neither", async () => {
  await other.close();
  const page = await open("/chat/", true);
  await rows(page, "Budget").click();
  await composer(page).waitFor({ timeout: 30_000 });
  const reply = page.getByRole("button", { name: "Reply", exact: true });
  await page.getByText("Rent", { exact: true }).last().hover();
  await reply.first().waitFor();
  await page.evaluate(([key, value]) => {
    localStorage.setItem(key ?? "", value ?? "");
    window.dispatchEvent(new Event("losos-sdsmm-room"));
  }, [`losos.sdsmm.switched.${Id.Me}|${Id.Budget}`, JSON.stringify({ kind: "contact", id: 4 })]);
  await composer(page).waitFor({ state: "detached" });
  const [notice, room] = await page.evaluate(() =>
    ["[data-super-duper-secure-suggestion]", "[data-chat-frame]"].map((which) => document.querySelector(which)?.getBoundingClientRect().right ?? 0));
  assert.ok((notice ?? 0) > 0 && (notice ?? 0) < (room ?? 0), `the notice ends at ${notice}, the room at ${room}`);
  await page.getByText("Rent", { exact: true }).last().hover();
  assert.equal(await reply.count(), 0, "a message can still be answered");
  assert.equal(await page.getByRole("main").getByRole("textbox").count(), 0, "a message box is left");
  await rows(page, "Rent").click();
  const thread = page.getByRole("region", { name: "Thread", exact: true });
  await thread.getByText("Rent: paid").waitFor();
  assert.equal(await thread.getByRole("textbox").count(), 0, "the thread still takes messages");
  // Another room is not affected.
  await rows(page, "Holiday").click();
  await page.getByRole("textbox", { name: "Message Holiday" }).waitFor();
});

await check("a direct chat switched to SDSMM has none either, whether or not the other side has joined", async () => {
  for (const place of [{ kind: "contact", id: 4 }, { kind: "invitation", link: "simplex:/invitation" }]) {
    const page = await open("/chat/", true);
    await page.evaluate(([key, value]) => localStorage.setItem(key ?? "", value ?? ""), [`losos.sdsmm.switched.${Id.Me}|${Id.Direct}`, JSON.stringify(place)]);
    await rows(page, "Eva").click();
    await page.locator("[data-super-duper-secure-suggestion]").waitFor({ timeout: 30_000 });
    assert.equal(await page.getByRole("main").getByRole("textbox").count(), 0, `a message box is left (${place.kind})`);
    await page.close();
  }
});

await browser.close();
close();
finish();
