/* LosOS Chat's layout: the page takes the window as a LosOS Office document
 * does, its conversations and their threads are under Chat in the sidebar,
 * nothing is offered twice, and the sidebar and its search have them by name
 * on every page until sign-out. The homeserver is chat-homeserver.ts. */

import type { Page } from "playwright";
import assert from "./assert.ts";
import { chatBox, Id } from "./chat-homeserver.ts";
import { launch, runner, serve } from "./harness.ts";

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: "en-US" });
await context.addInitScript(() => ["losos-tour", "losos-tour:matus"].forEach((key) => localStorage.setItem(key, "seen")));

async function open(path: string): Promise<Page> {
  const page = await context.newPage();
  await chatBox(page);
  await page.goto(origin + path);
  return page;
}

const list = (page: Page) => page.getByRole("region", { name: "Conversations" });
const button = (page: Page, name: string | RegExp) => page.getByRole("button", { name, exact: typeof name === "string" });

async function find(page: Page, words: string) {
  await page.keyboard.press("Control+Shift+P");
  const box = page.getByRole("combobox", { name: /^Search pages/ });
  await box.fill(words);
  return page.getByRole("group", { name: "Conversations in LosOS Chat" }).getByRole("option");
}

const chat = await open("/chat/");
await list(chat).getByRole("button", { name: /^Budget/ }).waitFor({ timeout: 30_000 });

await check("the page fills the window beside the sidebar and does not scroll", async () => {
  const [frame, main, scrolls] = await chat.evaluate(() => {
    const rect = (selector: string) => document.querySelector(selector)?.getBoundingClientRect().toJSON() as DOMRect;
    return [rect("[data-chat-frame]"), rect("main"), document.documentElement.scrollHeight > window.innerHeight] as const;
  });
  assert.equal(scrolls, false, "the page scrolls");
  assert.ok(main.width - frame.width <= 34 && main.right - frame.right <= 17, `the frame is ${frame.width} wide in ${main.width}`);
  assert.ok(860 - frame.bottom <= 17, `the frame ends at ${frame.bottom} of 860`);
});

await check("the conversations are under Chat in the sidebar, and the page has no list of its own", async () => {
  assert.equal(await chat.locator("[data-slot=sidebar]").getByRole("region", { name: "Conversations" }).count(), 1);
  assert.equal(await chat.getByRole("main").getByRole("button", { name: /^Budget/ }).count(), 0);
  const [list, side] = await chat.evaluate(() => ["region", "sidebar"].map((which) => {
    const host = document.querySelector("[data-slot=sidebar]") as HTMLElement;
    return (which === "sidebar" ? host : (host.querySelector("section") as HTMLElement)).getBoundingClientRect().right;
  }));
  assert.ok((list ?? 0) <= (side ?? 0), "the list sticks out of the sidebar");
});

await check("folding the sidebar away or shut keeps the list, and the rail opens it", async () => {
  await chat.locator("[data-slot=sidebar-menu-item]", { hasText: "Budget" }).locator("[data-slot=sidebar-menu-action]").click();
  await list(chat).waitFor({ state: "detached" });
  await chat.keyboard.press("Control+b");
  await chat.getByTestId("sidebar-flyout-chat").hover();
  const menu = chat.getByTestId("sidebar-flyout-chat-menu");
  await menu.getByRole("button", { name: /^Budget/ }).waitFor();
  const box = await menu.boundingBox();
  assert.ok(box !== null && box.y + box.height <= 860, "the rail's list runs off the window");
  await chat.mouse.move(box.x + 2, box.y + 2);
  await menu.getByRole("button", { name: /^Budget/ }).hover();
  await chat.waitForTimeout(400);
  assert.equal(await menu.isVisible(), true, "the rail's list closed under the pointer");
  await menu.getByRole("button", { name: /^Holiday/ }).click();
  await chat.getByRole("textbox", { name: "Message Holiday" }).waitFor();
  await chat.mouse.move(900, 200);
  await menu.waitFor({ state: "detached" });
  await chat.keyboard.press("Control+b");
  await chat.goto(`${origin}/chat/`);
  await list(chat).getByRole("button", { name: /^Budget/ }).waitFor({ timeout: 30_000 });
});

await check("nothing is offered twice, and spaces and the chat's own search are gone", async () => {
  for (const name of ["Message someone", "New room"]) assert.equal(await button(chat, name).count(), 1, name);
  for (const name of ["New space", "All conversations", "Threads"]) assert.equal(await button(chat, name).count(), 0, name);
  assert.equal(await chat.getByRole("main").getByRole("searchbox").count(), 0, "chat still has a search of its own");
  // A room somebody put in a space is listed like any other; the space is not.
  await list(chat).getByRole("button", { name: /^Holiday/ }).waitFor();
  assert.equal(await list(chat).getByRole("button", { name: /^Home/ }).count(), 0, "the space is listed");
});

await check("threads are rows under their room, open in its place and survive a reload", async () => {
  const threads = list(chat).getByRole("list", { name: "Threads in this room" });
  await threads.getByRole("button", { name: /^Rent/ }).waitFor();
  assert.equal(await threads.count(), 1, "a room without threads has a list of them");
  assert.equal(await threads.getByRole("button", { name: /^Insurance/ }).count(), 0, "more than three show at first");
  await threads.getByRole("button", { name: "Show all 5" }).click();
  await threads.getByRole("button", { name: /^Insurance/ }).click();
  const thread = chat.getByRole("region", { name: "Thread", exact: true });
  await thread.getByText("Insurance: paid").waitFor();
  await chat.reload();
  await thread.getByText("Insurance: paid").waitFor({ timeout: 30_000 });
  const marked = await list(chat).locator('[aria-current="page"]').allInnerTexts();
  assert.equal(marked.length, 1, `marked: ${marked.join(", ")}`);
  assert.ok(marked[0]?.startsWith("Insurance"), `marked: ${marked[0]}`);
  await button(chat, "Back to the conversation").click();
  await chat.getByRole("textbox", { name: "Message Budget" }).waitFor();
});

await check("the sidebar's search opens a conversation, and offers a person once", async () => {
  const found = await find(chat, "holi");
  await found.filter({ hasText: "Holiday" }).click();
  await chat.getByRole("textbox", { name: "Message Holiday" }).waitFor();
  const eva = await find(chat, "eva");
  await eva.first().waitFor();
  assert.equal(await chat.getByRole("option", { name: /^Eva/ }).count(), 1, "Eva is offered twice");
  await chat.keyboard.press("Escape");
});

await check("a file shared from LosOS Cloud asks which conversation gets it", async () => {
  await chat.goto(`${origin}/chat/?share=Plan.md`);
  const dialog = chat.getByRole("dialog", { name: "Send 1 file" });
  await dialog.getByRole("textbox", { name: "Find a conversation" }).fill("budg");
  await dialog.getByRole("button", { name: /Budget/ }).waitFor();
  assert.equal(await dialog.getByRole("listitem").count(), 1);
});

await check("a chat or a room is started from the search, here and from another page", async () => {
  const start = async (page: Page, name: string): Promise<void> => {
    await find(page, name);
    await page.getByRole("option", { name: new RegExp(`^${name}`) }).click();
  };
  await chat.goto(`${origin}/chat/`);
  await list(chat).getByRole("button", { name: /^Budget/ }).waitFor({ timeout: 30_000 });
  await start(chat, "Message someone");
  await chat.locator("dialog[open]").getByRole("heading", { name: "Message someone" }).waitFor();
  await chat.keyboard.press("Escape");
  // Folded away in the sidebar, the list's own buttons are not on the page.
  await chat.keyboard.press("Control+b");
  await list(chat).waitFor({ state: "detached" });
  await start(chat, "New room");
  await chat.locator("dialog[open]").getByRole("heading", { name: "New room" }).waitFor();
  await chat.keyboard.press("Escape");
  await chat.keyboard.press("Control+b");
  const other = await open("/wikis");
  await other.getByRole("heading", { name: "Wiki", level: 1 }).click();
  await start(other, "New room");
  await other.waitForURL(`${origin}/chat/`);
  await other.locator("dialog[open]").getByRole("heading", { name: "New room" }).waitFor({ timeout: 30_000 });
  await other.close();
});

await check("a phone shows the list first, with both ways to start a conversation", async () => {
  await chat.setViewportSize({ width: 390, height: 844 });
  await chat.goto(`${origin}/chat/`);
  await chat.reload();
  await button(chat, "Message someone").waitFor({ timeout: 30_000 });
  assert.equal(await button(chat, "New room").isVisible(), true);
  await chat.getByRole("main").getByRole("button", { name: /^Budget/ }).click();
  await chat.getByRole("textbox", { name: "Message Budget" }).waitFor();
  assert.equal(await button(chat, "Message someone").count(), 0, "the list is still on screen beside the conversation");
  await chat.getByRole("button", { name: "Back", exact: false }).first().click();
  await button(chat, "Message someone").waitFor();
  const wide = await chat.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  assert.ok(wide <= 0, `scrolls sideways by ${wide}`);
});

await check("other pages find conversations too, and sign-out forgets the names", async () => {
  // Chat's own tab would write the names down again.
  await chat.close();
  const page = await open("/wikis");
  await page.getByRole("heading", { name: "Wiki", level: 1 }).click();
  const names = page.locator("[data-chat-names]");
  assert.equal(await names.isVisible(), false, "the names show before Chat is unfolded");
  await page.locator("[data-slot=sidebar-menu-item]", { has: page.getByRole("link", { name: "Chat", exact: true }) }).locator("[data-slot=sidebar-menu-action]").click();
  await names.getByRole("link", { name: "Holiday" }).waitFor();
  const found = await find(page, "budget");
  await found.first().click();
  await page.waitForURL((url) => url.pathname === "/chat/" && url.hash === `#/room/${encodeURIComponent(Id.Budget)}`);
  await page.goto(`${origin}/wikis`);
  await page.getByRole("heading", { name: "Wiki", level: 1 }).click();
  const kept = (): Promise<number> => page.evaluate(() => Object.keys(localStorage).filter((key) => key.startsWith("losos-chat-conversations:")).length);
  assert.equal(await kept(), 1);
  // A page of this origin, so what is left in its storage can be read.
  await page.route("**/auth/**", (route) => route.fulfill({ contentType: "text/html", body: "<title>Signed out</title>" }));
  await find(page, "sign out");
  await page.getByRole("option", { name: /^Sign out/ }).click();
  await page.waitForURL("**/auth/**");
  await page.waitForFunction(() => !Object.keys(localStorage).some((key) => key.startsWith("losos-chat-conversations:")));
});

await browser.close();
close();
finish();
