// Before/after screenshots of the signed-in web shell on an Apple platform
// (LOSOS_FORCE_PLATFORM=macos), same window size and state both times.
// Usage: bun scripts/opaline-shots.ts <dist-before> <dist-after>
// Writes opaline-before.png / opaline-after.png to the current directory.
import { launch, serve, shellRoutes } from "../tests/harness.ts";

const [distBefore, distAfter] = Bun.argv.slice(2);
if (!distBefore || !distAfter) {
  throw new Error("usage: bun scripts/opaline-shots.ts <dist-before> <dist-after>");
}

for (const { dist, out } of [
  { dist: distBefore, out: "before" },
  { dist: distAfter, out: "after" },
]) {
  const app = await serve({ dist });
  const browser = await launch();
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  // A signed-in shell: /api/me and /api/setup/claim answered, so the shot
  // shows the sidebar and page this PR changes, not the sign-in dialog.
  await shellRoutes(page);
  await page.goto(`${app.origin}/?LOSOS_FORCE_PLATFORM=macos`, { waitUntil: "networkidle" });
  await page.waitForSelector('[data-testid="desktop"]');
  await page.waitForTimeout(2500); // fonts, first paint, service-worker skip
  await page.screenshot({ path: `opaline-${out}.png`, animations: "disabled" });
  console.log(`wrote opaline-${out}.png from ${dist}`);
  await browser.close();
  await app.close();
}
