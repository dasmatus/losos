// Two people on two boxes edit one diagram: Juraj on teambox shares a
// .canvas file with Eva on labbox, she opens it from Shared with you,
// and each sees the other's cards, pointer and selection as they happen.
//
// nix/tests/diagrams-together.nix runs it in its laptop VM:
//
//   bun diagrams-together.ts CONFIG OUT
//
// CONFIG is a JSON file:
//
//   { "path": "Diagrams/launch.canvas", "fileId": 3,
//     "owner": { "base": "https://teambox.local", "name": "juraj", "password": "…" },
//     "guest": { "base": "https://labbox.local", "name": "eva", "password": "…" },
//     "certs": ["/etc/losos-teambox.pem", "/etc/losos-labbox.pem"] }
//
// The browser trusts each box's certificate by its public key, WebSockets
// included; Node's own requests trust NODE_EXTRA_CA_CERTS.
//
// OUT collects one PNG per window, 1440 x 900, light, en-US, as the other
// Diagrams pictures are. A page error or a refusal by the page's security
// policy fails the run.

const join = (...parts: string[]): string => parts.join("/");

const VIEW = { width: 1440, height: 900 };
const WAIT = 180_000;

const { chromium } = await import(Bun.env.PLAYWRIGHT_CORE ?? "playwright-core");
const [cfgFile, out] = (Bun.argv.slice(2) as [string, string]);
type Person = { base: string; name: string; password: string };
type Config = { path: string; fileId: number; owner: Person; guest: Person; certs: string[] };
const cfg = (await Bun.file(cfgFile).json()) as Config;
Bun.spawnSync(["mkdir", "-p", out]);

const problems: string[] = [];

async function spkiPin(pemFile: string): Promise<string> {
  const pem = await Bun.file(pemFile).text();
  const der = Uint8Array.fromBase64(/-----BEGIN CERTIFICATE-----([^-]+)-----END CERTIFICATE-----/.exec(pem)[1].replace(/\s/g, ""));
  // One DER element at `at`: where its contents start and where it ends.
  const element = (at: number): { start: number; end: number } => {
    let len = der[at + 1];
    let start = at + 2;
    if (len & 0x80) {
      const n = len & 0x7f;
      len = 0;
      for (let i = 0; i < n; i++) len = len * 256 + der[start + i];
      start += n;
    }
    return { start, end: start + len };
  };
  // Certificate > tbsCertificate > [0] version, serial, signature, issuer,
  // validity, subject, then the subjectPublicKeyInfo Chromium hashes.
  let at = element(element(0).start).start;
  if (der[at] === 0xa0) at = element(at).end;
  for (let i = 0; i < 5; i++) at = element(at).end;
  const spki = der.subarray(at, element(at).end);
  return new Uint8Array(await crypto.subtle.digest("SHA-256", spki)).toBase64();
}

async function window(browser, who: Person, box: string) {
  const context = await browser.newContext({
    viewport: VIEW,
    colorScheme: "light",
    locale: "en-US",
    timezoneId: "Europe/Bratislava",
    reducedMotion: "reduce",
  });
  context.setDefaultNavigationTimeout(WAIT);
  context.setDefaultTimeout(WAIT);
  // The first-run tour stays shut.
  await context.addInitScript((key) => localStorage.setItem(key, "seen"), `losos-tour:${who.name}`);
  await context.addInitScript(() => {
    document.addEventListener("securitypolicyviolation", (e) => {
      console.error(`policy refused ${e.violatedDirective}: ${e.blockedURI || "inline"}`);
    });
  });
  const page = await context.newPage();
  page.on("pageerror", (e) => problems.push(`${box}: ${e}`));
  page.on("console", (m) => {
    // The toast stylesheet every admin and Cloud page tries to add at load,
    // which style-src 'self' refuses and the bundle carries anyway, is the
    // baseline the browser tests allow too; anything else fails the run.
    if (m.type() === "error" && m.text().startsWith("policy refused") && m.text() !== "policy refused style-src-elem: inline")
      problems.push(`${box}: ${m.text()}`);
  });
  const r = await page.request.post(`${who.base}/auth/api/firstfactor`, {
    data: { username: who.name, password: who.password, keepMeLoggedIn: false, targetURL: `${who.base}/diagrams/` },
  });
  if (!r.ok()) throw new Error(`${box}: sign-in refused: ${r.status()} ${await r.text()}`);
  return { page, box, base: who.base, who };
}

const card = (p, label) => p.locator(`[data-testid=diagram] [data-node][aria-label="${label}"]`);
const faces = (p) => p.locator("[data-testid=live-people] [data-face]");

async function ready(p) {
  await p.locator("[data-testid=lab-splash]").waitFor({ state: "detached" });
  await card(p, "Install on lab-03").waitFor();
}

/** A point on the canvas, from its top-left corner. */
async function at(p, x: number, y: number): Promise<{ x: number; y: number }> {
  const box = (await p.getByTestId("diagram-wrap").boundingBox())!;
  return { x: box.x + x, y: box.y + y };
}

async function shot(w, name: string) {
  await w.page.waitForLoadState("networkidle").catch(() => {});
  await w.page.evaluate(() => document.fonts.ready.then(() => true));
  // No toast over the picture.
  await w.page.waitForFunction(() => !document.querySelector("[data-sonner-toast]"), undefined, { timeout: WAIT });
  // A click low on the page scrolled it; the picture starts at the top.
  await w.page.evaluate(() => window.scrollTo(0, 0));
  await w.page.waitForTimeout(400);
  await w.page.screenshot({ path: join(out, `${name}.png`), timeout: WAIT });
  console.log(`captured ${name}.png`);
}

const browser = await chromium.launch({
  args: ["--disable-gpu", `--ignore-certificate-errors-spki-list=${(await Promise.all(cfg.certs.map(spkiPin))).join(",")}`],
});
try {
  const m = await window(browser, cfg.owner, "teambox");
  const e = await window(browser, cfg.guest, "labbox");
  const guest = `${cfg.guest.name}@${new URL(cfg.guest.base).hostname}`;

  // Juraj shares the diagram with Eva, who can edit it.
  const shared = await m.page.request.post(`${m.base}/cloud/api/graphql`, {
    data: {
      query: "mutation($input: ShareCreateInput!) { shareCreate(input: $input) { id } }",
      variables: { input: { fileId: cfg.fileId, to: guest, perm: "edit" } },
    },
  });
  const answer = await shared.text();
  if (!shared.ok() || JSON.parse(answer).errors) throw new Error(`sharing: ${shared.status()} ${answer}`);

  // Eva takes it from Shared with you; a diagram opens in Diagrams.
  await e.page.goto(`${e.base}/cloud/shared`);
  const name = cfg.path.slice(cfg.path.lastIndexOf("/") + 1);
  const offer = e.page.locator("[data-incoming-share]").filter({ hasText: name });
  await offer.locator("[data-accept]").click();
  await offer.locator("[data-open]").click();
  await e.page.waitForURL(/\/diagrams\/?\?share=/);
  await ready(e.page);

  await m.page.goto(`${m.base}/diagrams?file=${encodeURIComponent(cfg.path)}`);
  await ready(m.page);
  for (const w of [m, e]) await faces(w.page).nth(1).waitFor();

  // Eva writes a card; Juraj sees it come.
  await e.page.getByTestId("tool-text").click();
  let p = await at(e.page, 420, 440);
  await e.page.mouse.click(p.x, p.y);
  await e.page.getByRole("textbox", { name: "Card text, in Markdown" }).fill("Marek brings a second USB stick");
  await e.page.keyboard.press("Escape");
  await card(m.page, "Marek brings a second USB stick").waitFor();

  // Juraj picks the decision; Eva points at the database.
  await card(m.page, "Disk unlocked?").click();
  p = await at(m.page, 300, 380);
  await m.page.mouse.move(p.x, p.y);
  await card(e.page, "Mesh storage").click();
  p = await at(e.page, 420, 360); // inside the canvas, between the side panes
  await e.page.mouse.move(p.x, p.y, { steps: 4 });
  await m.page.locator(`[data-peer="${guest}"]`).getByText("Eva").waitFor();
  await m.page.locator(`[data-peer="${guest}"] .dg-peer-sel`).waitFor();
  await e.page.locator('[data-peer^="juraj@"] .dg-peer-sel').waitFor();

  await shot(m, "together-juraj");
  await shot(e, "together-eva");

  if (problems.length > 0) throw new Error(problems.join("\n"));
} finally {
  await browser.close();
}
