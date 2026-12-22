/* Inviting from a room's settings in LosOS Chat: the picker opens over the
 * settings, and they are still there, as they were left, once somebody is
 * picked or the picker is closed. */

import type { Page } from "playwright";
import assert from "./assert.ts";
import { chatBox, Id } from "./chat-homeserver.ts";
import { launch, runner, serve } from "./harness.ts";

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: "en-US" });
await context.addInitScript(() => ["losos-tour", "losos-tour:matus"].forEach((key) => localStorage.setItem(key, "seen")));

const page: Page = await context.newPage();
await chatBox(page);
await page.route("**/api/ai", (route) => route.fulfill({ contentType: "application/json", body: JSON.stringify({ tag: true }) }));
await page.route("**/api/tag", (route) => route.fulfill({ contentType: "application/json", body: JSON.stringify({ assistants: [{ slug: "scribe", display: "Scribe", enabled: true }] }) }));
const invited: string[] = [];
await page.route("**/_matrix/client/v3/rooms/*/invite", async (route) => {
  invited.push((route.request().postDataJSON() as { user_id: string }).user_id);
  await route.fulfill({ contentType: "application/json", body: "{}" });
});
await page.goto(`${origin}/chat/#/room/${encodeURIComponent(Id.Budget)}`);

const settings = page.locator('dialog[open][aria-labelledby="chat-settings"]');
const picker = page.locator('dialog[open][aria-labelledby="chat-invite"]');
const jan = picker.getByRole("button", { name: /Jan/ });
const name = settings.getByRole("textbox", { name: "Name" });
await page.getByRole("button", { name: "Room settings" }).click({ timeout: 30_000 });

await check("Invite in a room's settings opens the picker over them", async () => {
  await name.fill("Budget 2027");
  await settings.getByRole("button", { name: "Invite" }).click();
  await jan.waitFor();
  await picker.getByRole("button", { name: /Scribe/ }).waitFor();
  // A dialog's close event is queued: give a stray one time to land.
  await page.waitForTimeout(300);
  assert.equal(await picker.count(), 1, "the picker closed by itself");
  assert.equal(await settings.count(), 1, "the settings closed");
});

await check("Escape closes the picker alone, and it opens again", async () => {
  await page.keyboard.press("Escape");
  await picker.waitFor({ state: "detached" });
  assert.equal(await settings.count(), 1, "the settings closed too");
  await settings.getByRole("button", { name: "Invite" }).click();
  await jan.waitFor();
});

await check("picking somebody invites them and comes back to the settings as they were", async () => {
  await jan.click();
  await picker.waitFor({ state: "detached" });
  assert.deepEqual(invited, ["@jan:mattbox.local"]);
  assert.equal(await name.inputValue(), "Budget 2027");
});

await check("Invite in the room's own header opens the picker alone", async () => {
  await page.keyboard.press("Escape");
  await settings.waitFor({ state: "detached" });
  await page.locator('button[aria-label="Invite"]').click();
  await jan.waitFor();
  assert.equal(await settings.count(), 0);
  await page.keyboard.press("Escape");
  await picker.waitFor({ state: "detached" });
});

await browser.close();
close();
finish();
