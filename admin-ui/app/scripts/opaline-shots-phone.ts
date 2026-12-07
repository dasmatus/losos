// Phone-width before/after screenshots of the signed-in web shell on iOS
// (LOSOS_FORCE_PLATFORM=ios), same window size and state both times.
// Usage: bun scripts/opaline-shots-phone.ts <dist-before> <dist-after>
// Writes opaline-phone-before.png / opaline-phone-after.png to the current
// directory.
import { launch, serve, shellRoutes } from "../tests/harness.ts";

const [distBefore, distAfter] = Bun.argv.slice(2);
if (!distBefore || !distAfter) {
  throw new Error("usage: bun scripts/opaline-shots-phone.ts <dist-before> <dist-after>");
}

for (const { dist, out } of [
  { dist: distBefore, out: "before" },
  { dist: distAfter, out: "after" },
]) {
  const app = await serve({ dist });
  const browser = await launch();
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2 });
  await shellRoutes(page);
  await page.goto(`${app.origin}/?LOSOS_FORCE_PLATFORM=ios`, { waitUntil: "networkidle" });
  await page.waitForSelector('[data-testid="desktop"]');
  await page.waitForTimeout(3000);
  await page.screenshot({ path: `opaline-phone-${out}.png`, animations: "disabled" });
  console.log(`wrote opaline-phone-${out}.png from ${dist}`);
  await browser.close();
  await app.close();
}
