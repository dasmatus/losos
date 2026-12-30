// Pictures of where one writes in the issues of LosOS Repos, on a real box:
// the comment box, a description being changed and a new issue. On pages with
// the input bar of LosOS Chat it also comments with a picture. The same
// steps run on older pages, for the "before" pictures of a pull request.
//
//   bun shots.ts BASE NAME PASSWORD OUT PHASE
//
// nix/tests/repos-issues.nix runs it after issue-shots.ts, with its arguments.

const { chromium } = await import(Bun.env.PLAYWRIGHT_CORE ?? "playwright-core");
const [base, name, password, out] = Bun.argv.slice(2);

const browser = await chromium.launch();
const context = await browser.newContext({
  viewport: { width: 1280, height: 900 },
  deviceScaleFactor: 2,
  colorScheme: "dark",
  locale: "en-US",
  timezoneId: "Europe/Bratislava",
  reducedMotion: "reduce",
  ignoreHTTPSErrors: true,
});
const page = await context.newPage();
page.setDefaultTimeout(180_000);

const take = async (slug: string): Promise<void> => {
  await page.waitForLoadState("networkidle");
  await page.evaluate(() => document.fonts.ready);
  await page.waitForTimeout(500);
  await page.screenshot({ path: `${out}/bar-${slug}.png` });
  console.log(`bar-${slug}.png`);
};

const open = async (key: string): Promise<void> => {
  await page.goto(`${base}/repos/issues/p/SL?open=${key}`);
  await page.locator("[data-composer]").waitFor();
};

const signIn = async (): Promise<void> => {
  await page.goto(`${base}/auth/`);
  const status = await page.evaluate(
    async ([username, word, targetURL]: string[]) => {
      const answer = await fetch("/auth/api/firstfactor", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ username, password: word, keepMeLoggedIn: false, targetURL }),
      });
      return answer.status;
    },
    [name, password, `${base}/repos/`],
  );
  if (status !== 200) throw new Error(`sign-in refused: ${status}`);
};

/** A comment with a picture in it, sent with Enter and shown by the box. */
const commentWithPicture = async (): Promise<void> => {
  const bar = page.locator("[data-composer]");
  const picture = "/tmp/build-log.png";
  await page.screenshot({ path: picture, clip: { x: 0, y: 0, width: 640, height: 300 } });
  await bar.locator("input[type=file]").first().setInputFiles(picture);
  await bar.locator('[data-value*="build-log.png"]').waitFor();
  await take("comment-file");
  await page.keyboard.press("Enter");
  const shown = page.locator('[data-comment] img[alt="build-log.png"]');
  await shown.waitFor();
  await shown.scrollIntoViewIfNeeded();
  const width = await shown.evaluate(async (image: HTMLImageElement) => {
    await image.decode();
    return image.naturalWidth;
  });
  if (width !== 1280) throw new Error(`the picture came back ${width} pixels wide`);
  await take("comment-sent");
};

const steps = async (): Promise<void> => {
  await open("SL-9");
  await take("comment");
  await page.locator("[data-composer]").getByRole("textbox", { name: "Comment" }).click();
  await page.keyboard.type("The build stops at **linking**, see the log.");
  await take("comment-typed");
  if ((await page.locator("[data-composer] input[type=file]").count()) > 0) await commentWithPicture();

  await open("SL-1");
  const text = page.locator("[data-description]");
  await text.hover();
  await text.getByRole("button").last().click();
  await page.getByRole("textbox", { name: "Description" }).click();
  await page.getByRole("button", { name: "Save", exact: true }).scrollIntoViewIfNeeded();
  await take("description");

  await page.goto(`${base}/repos/issues?new=1&into=sl&title=Write%20the%20release%20notes`);
  const dialog = page.locator("[data-create-issue]");
  await dialog.getByRole("textbox", { name: "Description" }).click();
  await page.keyboard.type("One page, in **English** and Slovak.");
  await take("new-issue");
};

try {
  await signIn();
  await steps();
} catch (error) {
  await page.screenshot({ path: `${out}/failed-bar.png` }).catch(() => {});
  throw error;
}
await browser.close();
