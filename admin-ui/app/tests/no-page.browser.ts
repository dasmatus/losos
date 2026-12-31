/* A page whose code fails says why, in its own place, with the sidebar
 * still working (src/kept/no-page.tsx). */

import assert from "./assert.ts";
import { launch, runner, serve, SHELL_ME, shellRoutes } from "./harness.ts";

const { origin, close } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

await check("a page that fails while it is drawn says why", async () => {
  const page = await browser.newPage({ viewport: { width: 1180, height: 800 }, locale: "en-US", serviceWorkers: "block" });
  await page.addInitScript(() => ["losos-tour", "losos-tour:matus"].forEach((key) => localStorage.setItem(key, "seen")));
  await shellRoutes(page, SHELL_ME);
  await page.goto(`${origin}/`);
  await page.locator(".losos-shell").first().waitFor();
  // Every script fetched from now on fails as it runs.
  await page.route("**/assets/*.js", (route) => route.fulfill({ contentType: "text/javascript", body: 'throw new TypeError("a library broke");' }));
  await page.getByRole("link", { name: "Diagrams" }).first().click();
  const failed = page.getByTestId("no-page");
  await failed.waitFor();
  const words = await failed.innerText();
  assert.ok(words.includes("This page did not open") && words.includes("a library broke"), words);
  if (Bun.env.LOSOS_SHOTS) await page.screenshot({ path: `${Bun.env.LOSOS_SHOTS}/no-page.png` });
});

await browser.close();
await close();
finish();
