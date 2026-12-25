// Pictures of LosOS Repos's issues in LosOS Office on a real box, from a
// real browser. Chromium signs in through LosOS Login as the owner, opens a
// document holding two issues and a board, changes an issue in LosOS Repos
// and sees the page follow, adds an issue and a board from the Insert
// menu's picker, and plays a presentation with them. One PNG per state.
// nix/tests/office-embeds.nix runs it in its laptop VM.
//
//   bun office-embeds-shots.ts BASE NAME PASSWORD OUT [--before]
//
// --before opens the same files with the admin UI as it was before.

/** The two files the box holds. */
enum File {
  Doc = "Garden.paper",
  Deck = "Status.slides",
}

const { chromium } = await import(Bun.env.PLAYWRIGHT_CORE ?? "playwright-core");

class Shots {
  #n = 0;
  readonly #out: string;
  get out() { return this.#out; }
  constructor(out: string) {
    this.#out = out;
    Bun.spawnSync(["mkdir", "-p", out]);
  }

  async take(p, slug: string) {
    await p.waitForLoadState("networkidle").catch(() => {});
    await p.evaluate(() => document.fonts.ready.then(() => true));
    await p.evaluate(() => {
      document.documentElement.style.caretColor = "transparent";
    });
    await p.waitForTimeout(600);
    this.#n += 1;
    const file = `${this.#out}/${String(this.#n).padStart(2, "0")}-${slug}.png`;
    await p.screenshot({ path: file, timeout: 300_000 });
    console.log(file);
  }
}

async function signIn(p, base: string, name: string, password: string) {
  await p.goto(`${base}/auth/`);
  const status = await p.evaluate(
    async ([username, password, targetURL]) =>
      (
        await fetch("/auth/api/firstfactor", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ username, password, keepMeLoggedIn: false, targetURL }),
        })
      ).status,
    [name, password, `${base}/cloud/`],
  );
  if (status !== 200) throw new Error(`sign-in refused: ${status}`);
}

/** Opens a file from the files list in whatever opens it. */
async function openFile(p, base: string, name: string) {
  await p.goto(`${base}/cloud/files`);
  const row = p.locator(`[data-entry="${name}"]`);
  await row.waitFor();
  const link = row.locator("a[href]").first();
  const href = (await link.count()) > 0 ? await link.getAttribute("href") : null;
  if (href !== null) await p.goto(new URL(href, `${base}/cloud/`).toString());
}

async function waitPaper(p) {
  await p.locator("[data-paper-office]").waitFor();
  await p.locator('[data-testid=office-saved][data-connection="live"]').waitFor();
  await p.locator("[data-testid=paper-editor][data-ready]").waitFor();
}

const chip = (p, key: string) => p.locator(`[data-testid=paper-editor] [data-issue-chip][data-issue="${key}"]`);

async function insert(p, id: string) {
  await p.getByTestId("paper-insert").click();
  await p.locator(`[data-insert="${id}"]`).click();
  await p.getByTestId("tracker-picker").waitFor();
}

async function caretAfter(p, words: string) {
  await p.evaluate((w) => {
    const root = document.querySelector("[data-testid=paper-editor] .ProseMirror");
    const walk = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
    for (let n = walk.nextNode(); n !== null; n = walk.nextNode()) {
      const at = n.data.indexOf(w);
      if (at < 0) continue;
      root.focus();
      const r = document.createRange();
      r.setStart(n, at + w.length);
      r.collapse(true);
      getSelection().removeAllRanges();
      getSelection().addRange(r);
      return;
    }
    throw new Error(`no "${w}" on the page`);
  }, words);
  await p.waitForTimeout(500);
}

async function after(s: Shots, p, base: string) {
  await openFile(p, base, File.Doc);
  await waitPaper(p);
  await chip(p, "LOS-1").locator("text=Fix the rain barrel tap").waitFor();
  await p.locator('[data-issue-chip=hidden][data-issue="SEC-1"]').waitFor();
  if ((await chip(p, "SEC-1").textContent()).includes("Surprise")) throw new Error("a hidden issue's title is on the page");
  await p.locator("[data-testid=paper-editor] [data-board-embed=shown]").waitFor();
  await s.take(p, "document");

  // LosOS Repos moves an issue on; the page follows when it is back in front.
  const moved = await p.evaluate(async () => {
    const r = await fetch("/repos/api/graphql", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        query: `mutation($input: IssueInput!) { issueEdit(key: "LOS-2", input: $input) { key } }`,
        variables: { input: { category: "started", title: "Plant the tomatoes by the wall" } },
      }),
    });
    window.dispatchEvent(new Event("focus"));
    return (await r.json()).data?.issueEdit?.key;
  });
  if (moved !== "LOS-2") throw new Error("LOS-2 did not change");
  await p.locator("[data-testid=paper-editor] [data-column=started] [data-issue-key=LOS-2]").waitFor();
  await s.take(p, "live");

  await caretAfter(p, "is not ours.");
  await insert(p, "issue");
  const picker = p.getByTestId("tracker-picker");
  await picker.getByTestId("tracker-picker-search").fill("seeds");
  await picker.locator("[data-issue-key=LOS-1]").waitFor({ state: "detached" });
  await picker.locator("[data-issue-key=LOS-3]").waitFor();
  await s.take(p, "pick-issue");
  await picker.locator("[role=option]").first().click();
  await chip(p, "LOS-3").locator("text=Buy seeds").waitFor();

  await caretAfter(p, "is not ours.");
  await insert(p, "board");
  for (const [name, value] of [["project", "LOS"], ["label", "bug"], ["layout", "board"]]) {
    await picker.locator(`select[data-filter=${name}], [data-filter=${name}] select`).selectOption(value);
  }
  await picker.locator("[data-issue-key=LOS-2]").waitFor({ state: "detached" });
  await s.take(p, "pick-board");
  await picker.getByTestId("tracker-picker-add").click();
  await p.locator("[data-testid=paper-editor] [data-board-embed=shown][data-count='2']").waitFor();
  await p.locator("[data-testid=paper-editor] [data-board-embed][data-count='2']").scrollIntoViewIfNeeded();
  await s.take(p, "added");

  await openFile(p, base, File.Deck);
  await waitPaper(p);
  await p.getByTestId("paper-filmstrip").focus();
  await p.keyboard.press("f");
  const shown = p.getByTestId("paper-presenter");
  await shown.locator('[data-issue-chip=shown][data-issue="LOS-1"]').waitFor();
  await shown.locator("[data-board-embed=shown]").waitFor();
  await s.take(p, "present");
  await p.keyboard.press("Escape");
}

async function before(s: Shots, p, base: string) {
  for (const [name, slug] of [[File.Doc, "document"], [File.Deck, "present"]]) {
    await openFile(p, base, name);
    await p.locator('[data-testid=office-saved][data-connection="live"]').waitFor();
    await p.waitForTimeout(4000);
    await s.take(p, slug);
  }
}

const args = Bun.argv.slice(2);
const [base, name, password, out] = args.filter((a) => !a.startsWith("--"));
if (out === undefined) throw new Error("usage: office-embeds-shots.ts BASE NAME PASSWORD OUT [--before]");
const browser = await chromium.launch({ args: ["--ignore-certificate-errors"] });
const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 2, colorScheme: "light", locale: "en-US", reducedMotion: "reduce" });
const page = await context.newPage();
page.setDefaultTimeout(120_000);
const problems: string[] = [];
page.on("pageerror", (e) => problems.push(String(e)));
await signIn(page, base, name, password);
const s = new Shots(out);
try {
  if (args.includes("--before")) await before(s, page, base);
  else await after(s, page, base);
} catch (err) {
  await page.screenshot({ path: `${out}/failed.png` }).catch(() => {});
  const shown = await page.evaluate(() => document.querySelector("[data-testid=paper-presenter]")?.outerHTML.slice(0, 6000) ?? "no presenter").catch(() => "");
  console.error(`the page when it failed:\n${shown}\nits errors:\n${problems.join("\n")}`);
  throw err;
}
await browser.close();
if (problems.length > 0) throw new Error(`the page reported errors:\n${problems.join("\n")}`);
