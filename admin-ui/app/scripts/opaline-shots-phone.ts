import { launch, serve } from "/tmp/opencode/opaline-webui/admin-ui/app/tests/harness.ts";
for (const { dist, out } of [
  { dist: "/tmp/opencode/dist-before", out: "before" },
  { dist: "/tmp/opencode/dist-after", out: "after" },
]) {
  const app = await serve({ dist });
  const browser = await launch();
  const page = await browser.newPage({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2 });
  await page.goto(`${app.origin}/?LOSOS_FORCE_PLATFORM=ios`, { waitUntil: "networkidle" });
  await page.waitForTimeout(3000);
  const bar = await page.evaluate(() => {
    const bar = document.querySelector('[data-slot="bottom-nav"]');
    return bar ? { present: true, glass: !!bar.querySelector('[data-slot="liquid-glass"]') } : { present: false };
  });
  await page.screenshot({ path: `/tmp/opencode/opaline-phone-${out}.png` });
  console.log(out, JSON.stringify(bar));
  await browser.close(); await app.close();
}
