/* What is left of the message keys for a person to do is in the Message
 * keys dialog: the passkey they sign in with, from a click where the browser
 * wants one, or a new one for people who sign in without. The list of
 * conversations has no button of its own for it, and a message with no key
 * here leads to the dialog. */

import type { Page } from "playwright";
import assert from "./assert.ts";
import { chatBox, Id, sync } from "./chat-homeserver.ts";
import { launch, runner, serve } from "./harness.ts";
import { LoginPasskeys } from "./login-passkeys.ts";

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: "en-US" });
await context.addInitScript(() => ["losos-tour", "losos-tour:matus"].forEach((key) => localStorage.setItem(key, "seen")));

/** The Holiday room with one message no key here opens. */
function withLocked(): unknown {
  const all = structuredClone(sync);
  const holiday = all.rooms.join[Id.Holiday] as { timeline: { events: unknown[] } };
  const content = { algorithm: "m.megolm.v1.aes-sha2", ciphertext: "AwgAEnAC", session_id: "gone", sender_key: "k", device_id: "OLD" };
  holiday.timeline.events.push({ type: "m.room.encrypted", sender: Id.Eva, content, event_id: "$locked", origin_server_ts: Date.UTC(2026, 11, 1, 19) });
  return all;
}

/** Refuses the prompt chat opens by itself, as Safari does without a click.
 *  Playwright's own calls count as clicks, so the first prompt is that one. */
function refuseFirst(page: Page): Promise<unknown> {
  return page.addInitScript(() => {
    const real = navigator.credentials.get.bind(navigator.credentials);
    let asked = 0;
    navigator.credentials.get = (options) => (++asked > 1 ? real(options) : Promise.reject(new DOMException("no click", "NotAllowedError")));
  });
}

/** What a homeserver does with the keys chat sets up: account data and the
 *  key backup are kept, and account data comes back on the next sync. */
async function keepAccountData(page: Page): Promise<void> {
  const kept = new Map<string, string>();
  const fresh: { type: string; content: unknown }[] = [];
  let polls = 1;
  await page.route(/\/(account_data\/|room_keys\/version)/, (route) => {
    const path = new URL(route.request().url()).pathname;
    const sent = route.request().method() === "GET" ? null : route.request().postData();
    if (sent !== null) {
      const content = JSON.parse(sent) as Record<string, unknown>;
      const type = path.split("/account_data/")[1];
      if (type !== undefined) fresh.push({ type: decodeURIComponent(type), content });
      kept.set(path, JSON.stringify(type === undefined ? { ...content, version: "1", count: 0, etag: "0" } : content));
    }
    const body = kept.get(path);
    return route.fulfill(body === undefined ? { status: 404, json: { errcode: "M_NOT_FOUND" } } : { contentType: "application/json", body });
  });
  await page.route(/\/sync\?/, async (route) => {
    if (!route.request().url().includes("since=")) return route.fulfill({ json: withLocked() });
    for (let waited = 0; waited < 100 && fresh.length === 0; waited += 1) await Bun.sleep(100);
    polls += 1;
    await route.fulfill({ json: { next_batch: `s${polls}`, account_data: { events: fresh.splice(0) } } }).catch(() => undefined);
  });
}

/** Chat at `at` for a person whose sign-in has `login`'s passkeys, with
 *  what the box is given to keep put in `seals`. */
async function open(at: string, login: LoginPasskeys, seals: unknown[] = []): Promise<Page> {
  const page = await context.newPage();
  await refuseFirst(page);
  const cdp = await context.newCDPSession(page);
  await cdp.send("WebAuthn.enable");
  await cdp.send("WebAuthn.addVirtualAuthenticator", {
    options: { protocol: "ctap2", transport: "internal", hasResidentKey: true, hasUserVerification: true, isUserVerified: true, hasPrf: true, automaticPresenceSimulation: true },
  });
  await chatBox(page);
  await keepAccountData(page);
  await page.route("**/auth/api/**", (route) => {
    const request = route.request();
    const found = login.answer({ path: new URL(request.url()).pathname, method: request.method(), body: request.postDataJSON() });
    return found === null ? route.fallback() : route.fulfill(found);
  });
  await page.route("**/api/chat/keys", (route) => {
    if (route.request().method() === "PUT") seals.push(route.request().postDataJSON());
    return route.fulfill({ json: { seals: [] } });
  });
  await page.goto(`${at}/chat/`);
  await page.locator('[data-trust="new"]').waitFor({ timeout: 30_000 });
  return page;
}

const dialog = (page: Page) => page.getByRole("dialog", { name: "Message keys" });
const passkey = (page: Page) => dialog(page).getByRole("button", { name: "Use your passkey" });

// An IP address is no host for a passkey, so the browser refuses each prompt.
const signsIn = new LoginPasskeys();
signsIn.ids = ["AQIDBAUGBwgJCgsMDQ4PEA"];
const refused = await open(origin, signsIn);

await check("the list of conversations has no button about keys but Message keys", async () => {
  await refused.locator('[data-trust="new"]').click();
  await passkey(refused).waitFor();
  await refused.keyboard.press("Escape");
  await dialog(refused).waitFor({ state: "hidden" });
  const names = await refused.locator("[data-slot=sidebar] button").allInnerTexts();
  assert.deepEqual(names.filter((name) => /keys|unlock/i.test(name)).map((name) => name.trim()), ["Message keys"]);
});

await check("a message with no key here opens Message keys", async () => {
  await refused.locator("[data-slot=sidebar] [data-slot=sidebar-menu-sub-button]").filter({ hasText: "Holiday" }).click();
  await refused.getByText(/no key for this message/).waitFor();
  await refused.getByRole("log").getByRole("button", { name: "Message keys" }).click();
  await passkey(refused).waitFor();
});

await check("a refused passkey says so, can be tried again, and is the only way offered", async () => {
  await passkey(refused).click();
  await dialog(refused).getByText("The browser gave no passkey.", { exact: false }).waitFor();
  assert.ok(await passkey(refused).isEnabled(), "the passkey cannot be tried again");
  assert.equal(await dialog(refused).getByRole("textbox").count(), 0, "there is a key to type");
  assert.ok(!/recovery/i.test(await dialog(refused).innerText()), "a recovery key is still offered");
});

await check("a person with only a password adds a passkey to their sign-in, which opens chat too", async () => {
  const login = new LoginPasskeys();
  login.elevated = false;
  const seals: unknown[] = [];
  const page = await open(origin.replace("127.0.0.1", "localhost"), login, seals);
  await page.locator('[data-trust="new"]').click();
  await dialog(page).getByText("LosOS Login asks for it when you sign in", { exact: false }).waitFor();
  assert.equal(login.ids.length, 0, "a passkey was added without a click");
  await dialog(page).getByRole("button", { name: "Add a passkey" }).click();
  await page.locator('input[type="password"]').fill("correct horse");
  await page.keyboard.press("Enter");
  await dialog(page).waitFor({ state: "hidden", timeout: 15_000 });
  assert.equal(login.ids.length, 1, "LosOS Login did not get the passkey");
  assert.equal(seals.length, 1, "the box did not get one seal");
  assert.equal((seals[0] as { seal: { credentialId: string } }).seal.credentialId, login.ids[0]);
});

await browser.close();
close();
finish();
