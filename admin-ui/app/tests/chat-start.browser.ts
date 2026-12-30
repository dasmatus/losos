/* LosOS Chat opens without a loading screen on a slow box: the conversation's
 * name stands there at once, the first questions go out together and once
 * each, and nothing spins. Every answer is a third of a second late, and
 * every frame is looked at (waiting-watch.ts). */

import type { Page } from "playwright";
import assert from "./assert.ts";
import { chatBox, Id } from "./chat-homeserver.ts";
import { launch, runner, serve } from "./harness.ts";
import { waitsSoFar, watchWaits } from "./waiting-watch.ts";

enum Late {
  Ms = 300,
}

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: "en-US" });
context.setDefaultTimeout(15_000);
await context.addInitScript(() => ["losos-tour", "losos-tour:matus"].forEach((key) => localStorage.setItem(key, "seen")));

const budget = `/chat/#/room/${encodeURIComponent(Id.Budget)}`;
const composer = (page: Page) => page.getByRole("textbox", { name: "Message Budget" });

interface Opened {
  page: Page;
  asked: string[];
  errors: string[];
}

async function open(path: string, late: (path: string) => Promise<unknown> = () => Bun.sleep(Late.Ms)): Promise<Opened> {
  const page = await context.newPage();
  const asked: string[] = [];
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(String(error)));
  await chatBox(page);
  await page.route(/\/(api|_matrix)\//, async (route) => {
    const { pathname, searchParams } = new URL(route.request().url());
    asked.push(pathname + (searchParams.has("since") ? " since" : ""));
    await late(pathname);
    await route.fallback();
  });
  await watchWaits(page);
  await page.goto(origin + path);
  return { page, asked, errors };
}

/** What was waited for, but for the moment before the first page is there. */
const waits = async (page: Page) => (await waitsSoFar(page)).filter(({ what }) => what !== "empty page");

await check("a first visit shows no spinner", async () => {
  const { page, errors } = await open(budget);
  await composer(page).waitFor();
  await page.waitForTimeout(Late.Ms * 3);
  assert.deepEqual(await waits(page), []);
  assert.deepEqual(errors, []);
  await page.close();
});

await check("a device that was here before asks its first questions once, before any answer", async () => {
  const { page, asked, errors } = await open(budget);
  await composer(page).waitFor();
  for (const one of ["account/whoami", "pushrules/", "filter/1", "/sync"]) {
    assert.equal(asked.filter((path) => path.startsWith("/_matrix/") && path.endsWith(one)).length, 1, `${one} in ${asked.join("\n")}`);
  }
  assert.equal(asked.includes("/api/chat/session"), false, "the device was signed in again");
  await page.waitForTimeout(Late.Ms * 3);
  assert.deepEqual(await waits(page), []);
  assert.deepEqual(errors, []);
  await page.close();
});

await check("the conversation's name is there while the box has yet to answer", async () => {
  const held = Promise.withResolvers<void>();
  const { page, errors } = await open(budget, (path) => (path.endsWith("/sync") ? held.promise : Promise.resolve()));
  const main = page.getByRole("main");
  await main.getByText("Budget", { exact: true }).waitFor();
  assert.equal(await composer(page).count(), 0);
  // Where it is in the chat's card: a banner may come in over the page.
  const at = () =>
    page.evaluate(() => {
      const card = document.querySelector("[data-chat-frame]")!;
      const words = document.createRange();
      words.selectNodeContents(document.evaluate(".//header//text()[.='Budget']", card).iterateNext()!);
      const [name, frame] = [words.getBoundingClientRect(), card.getBoundingClientRect()];
      return [Math.round(name.x - frame.x), Math.round(name.y - frame.y)];
    });
  const before = await at();
  held.resolve();
  await composer(page).waitFor();
  assert.deepEqual(await at(), before);
  assert.deepEqual(errors, []);
  await page.close();
});

await check("a device the homeserver no longer takes is signed in again", async () => {
  const page = await context.newPage();
  await chatBox(page);
  let anew = 0;
  await page.route("**/_matrix/client/v3/**", (route) =>
    route.request().headers()["authorization"] === "Bearer token"
      ? route.fulfill({ status: 401, contentType: "application/json", body: '{"errcode":"M_UNKNOWN_TOKEN","error":"gone"}' })
      : route.fallback(),
  );
  await page.route("**/api/chat/session", (route) => {
    anew += 1;
    return route.fulfill({ contentType: "application/json", body: JSON.stringify({ userId: Id.Me, accessToken: "newer", deviceId: "LAYOUT", homeserver: "/" }) });
  });
  await page.goto(origin + budget);
  await composer(page).waitFor();
  assert.equal(anew, 1);
  await page.close();
});

await check("a phone lists the conversations at once", async () => {
  const held = Promise.withResolvers<void>();
  const { page } = await open("/chat/", (path) => (path.endsWith("/sync") ? held.promise : Promise.resolve()));
  await page.setViewportSize({ width: 390, height: 844 });
  await page.getByRole("main").getByRole("button", { name: "Holiday" }).click();
  await page.getByRole("main").getByText("Holiday", { exact: true }).waitFor();
  held.resolve();
  await page.getByRole("textbox", { name: "Message Holiday" }).waitFor();
  assert.deepEqual(await waits(page), []);
  await page.close();
});

await browser.close();
close();
finish();
