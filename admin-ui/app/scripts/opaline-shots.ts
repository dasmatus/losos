// Before/after screenshots of the Opaline web shell on an Apple platform
// (LOSOS_FORCE_PLATFORM=macos), same window size and state both times.
import { launch, serve } from "../tests/harness.ts";

const shots = [
  { dist: "/tmp/opencode/dist-before", out: "before" },
  { dist: "/tmp/opencode/dist-after", out: "after" },
];

for (const { dist, out } of shots) {
  const app = await serve({ dist });
  const browser = await launch();
  const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  await page.goto(`${app.origin}/?LOSOS_FORCE_PLATFORM=macos`, { waitUntil: "networkidle" });
  await page.waitForTimeout(2500); // fonts, first paint, service-worker skip
  const title = await page.title();
  const state = await page.evaluate(() => {
    const root = document.querySelector('[data-testid="desktop"]');
    const provider = !!document.querySelector("[data-liquid-glass-provider], [style*='--glass']");
    const html = document.querySelector("html");
    return {
      root: !!root,
      provider,
      glassVars: getComputedStyle(html!).getPropertyValue("--glass-highlight") || "(none)",
      bodyBg: getComputedStyle(document.body).background.slice(0, 120),
    };
  });
  await page.screenshot({ path: `/tmp/opencode/opaline-${out}.png`, fullPage: false });
  console.log(out, JSON.stringify({ title, ...state }));
  await browser.close();
  await app.close();
}
