/* Phone numbers in Contacts are written one way, however they were saved,
 * are found in any of the ways, and are saved back untouched. Without a
 * country code the name decides. The people and numbers are made up. */

import type { Page } from "playwright";
import assert from "./assert.ts";
import { launch, runner, serve, SHELL_ME, shellRoutes } from "./harness.ts";

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();
const context = await browser.newContext({ viewport: { width: 1280, height: 860 }, locale: "en-US", timezoneId: "Europe/Bratislava" });
await context.addInitScript(() => ["losos-tour", "losos-tour:matus"].forEach((key) => localStorage.setItem(key, "seen")));

const saved = ["+421905123456", "0905 123 457", "00421 905/123-458", "(090) 512-3459", "02/5555 0101", "112", "905-123-461", "09 05 12 34 62"];
const written = ["+421 905 123 456", "+421 905 123 457", "+421 905 123 458", "+421 905 123 459", "+421 2 5555 0101", "112", "+421 905 123 461", "09 05 12 34 62"];
const names = ["Zuzana Kováčová", "Braňo", "Marek Hruška", "Lucka", "Mestský úrad", "Hasiči", "Štefan Tkáč", "Olivier Lefebvre"];
const book = saved.map((value, index) => ({ id: `c${index}`, name: names[index], phones: [{ value, label: "" }] }));
const sent: { phones?: { value: string }[] }[] = [];

const page: Page = await context.newPage();
await shellRoutes(page, { ...SHELL_ME, shared: ["contacts"] });
await page.route("**/cloud/api/contacts", (route) => route.fulfill({ json: { contacts: book } }));
await page.route("**/cloud/api/contacts/*", (route) => {
  sent.push(route.request().postDataJSON() as { phones?: { value: string }[] });
  return route.fulfill({ json: { ...book[1], ...sent.at(-1) } });
});
await page.goto(`${origin}/contacts`);
const main = page.getByRole("main");

await check("the list writes every number the same way, a French person's as it was saved", async () => {
  await main.getByText("Zuzana Kováčová", { exact: true }).waitFor({ timeout: 30_000 });
  for (const number of written) assert.equal(await main.getByText(number, { exact: true }).count(), 1, number);
});

await check("a contact's number is written that way and dials without spaces", async () => {
  await main.getByText("Lucka", { exact: true }).first().click();
  const link = main.locator('a[href="tel:+421905123459"]').first();
  await link.waitFor();
  assert.ok((await main.innerText()).includes("+421 905 123 459"));
});

await check("a search finds a number however it is typed", async () => {
  const search = main.getByRole("searchbox");
  for (const words of ["0905123457", "+421 905 123 457", "905 123 457"]) {
    await search.fill(words);
    await main.getByText("Marek Hruška", { exact: true }).waitFor({ state: "detached" });
    assert.ok((await main.getByText("Braňo", { exact: true }).count()) > 0, words);
  }
  await search.fill("");
});

await check("the editor shows it the same way and saves an untouched one as it was", async () => {
  await main.getByText("Braňo", { exact: true }).first().click();
  await page.getByRole("button", { name: "Edit", exact: true }).first().click();
  const field = page.locator("input[type=tel]").first();
  assert.equal(await field.inputValue(), "+421 905 123 457");
  await page.getByRole("button", { name: "Save", exact: true }).click();
  await page.waitForFunction(() => document.querySelector("input[type=tel]") === null);
  assert.equal(sent.at(-1)?.phones?.[0]?.value, "0905 123 457");
});

await check("typing in the field is not rewritten under the person's fingers", async () => {
  await page.getByRole("button", { name: "Edit", exact: true }).first().click();
  const field = page.locator("input[type=tel]").first();
  await field.fill("");
  await field.pressSequentially("0911000111");
  assert.equal(await field.inputValue(), "0911000111");
  await field.blur();
  assert.equal(await field.inputValue(), "+421 911 000 111");
});

await browser.close();
close();
finish();
