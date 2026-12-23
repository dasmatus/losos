// Pictures of Notes and a knowledge base on a real box, from a real browser.
//
// Chromium (Playwright) signs in through LosOS Login as the owner, opens the
// kitchen garden vault in LosOS Cloud's Notes, reads, maps and graphs it,
// types into a note, publishes the folder as a knowledge base and reads that
// site signed out. One full-window PNG per state, with a manifest that says
// where each picture was taken and where the things on it are, as
// nix/tests/cloud-shots.ts does. nix/tests/notes.nix runs it in its laptop
// VM against the box's own nginx; the same pictures serve the pull request
// and the launch film.
//
//   bun notes-shots.ts BASE NAME PASSWORD OUT [--before] [--commit SHA]
//                        [--test NAME] [--ca FILE]
//
// --before takes the same places on the box with knowledge bases off: a
// note as the editor showed it before Notes, the folder's menu and the
// site's address.

const join = (...parts: string[]): string => parts.join("/");

const VIEW = { width: 1280, height: 900 };
const VAULT = "Kitchen garden";

const { chromium } = await import(Bun.env.PLAYWRIGHT_CORE ?? "playwright-core");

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

class Shots {
  constructor(base: string, out: string, meta: { commit: string; test: string }) {
    this.host = new URL(base).hostname;
    this.out = out;
    this.meta = meta;
    this.steps = [];
    Bun.spawnSync(["mkdir", "-p", out]);
  }

  async settle(p) {
    await p.waitForLoadState("networkidle");
    await p.evaluate(() => document.fonts.ready.then(() => true));
    await p.waitForFunction(
      () => {
        const seen = (el) => {
          const r = el.getBoundingClientRect();
          return r.bottom > 0 && r.top < innerHeight && r.width > 0;
        };
        const imgs = [...document.images].filter(seen);
        if (imgs.some((i) => !i.complete || i.naturalWidth === 0)) return false;
        if ([...document.querySelectorAll("[data-slot=spinner], [role=status] [data-slot=spinner]")].some(seen)) return false;
        if (document.querySelector("[data-sonner-toast]")) return false;
        // An embed still loading says so in its own words.
        if ([...document.querySelectorAll(".note-embed")].some((e) => !e.hasAttribute("data-embed-of") && !e.classList.contains("embed-missing"))) return false;
        return true;
      },
      undefined,
      { timeout: 120_000 },
    );
    await p.evaluate(() => {
      document.documentElement.style.caretColor = "transparent";
    });
    await p.waitForTimeout(400);
  }

  async take(p, slug: string, title: string, action = { kind: "none" }, targets = {}) {
    await this.settle(p);
    const file = `${String(this.steps.length + 1).padStart(2, "0")}-${slug}.png`;
    // A frame at 2x on an emulated machine can take minutes, a dialog above
    // the page most of all.
    await p.screenshot({ path: join(this.out, file), timeout: 300_000 });
    const found = {};
    for (const [key, loc] of Object.entries(targets)) {
      const b = await loc.boundingBox().catch(() => null);
      if (b) found[key] = { x: Math.round(b.x), y: Math.round(b.y), w: Math.round(b.width), h: Math.round(b.height) };
    }
    const url = new URL(p.url());
    this.steps.push({ file, url: `${this.host}${decodeURI(url.pathname)}${url.search}`, title, action, targets: found });
    console.log(file, title);
  }

  async save() {
    const manifest = { feature: "notes", viewport: VIEW, dpr: 2, ...this.meta, steps: this.steps };
    await Bun.write(join(this.out, "manifest.json"), JSON.stringify(manifest, null, 2) + "\n");
  }
}

async function signIn(page, base: string, name: string, password: string) {
  await page.goto(`${base}/auth/`);
  const status = await page.evaluate(
    async ([username, password, targetURL]) => {
      const r = await fetch("/auth/api/firstfactor", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ username, password, keepMeLoggedIn: false, targetURL }),
      });
      return r.status;
    },
    [name, password, `${base}/cloud/`],
  );
  if (status !== 200) throw new Error(`sign-in refused: ${status}`);
}

const vaultUrl = (base: string, note: string, extra = "") =>
  `${base}/cloud/notes?${new URLSearchParams({ vault: VAULT, ...(note ? { note } : {}) }).toString()}${extra}`;

async function waitNote(p, path: string) {
  await p.waitForSelector(`[data-note="${path}"] .note-body h1`);
}

async function after(s, page, anon, base: string) {
  const p = page;
  // On a box with no notes yet, the page makes the Notes folder.
  await p.goto(`${base}/cloud/notes`);
  await p.waitForSelector("[data-notes-empty]", { timeout: 120_000 });
  await s.take(p, "first-note", "Notes on a box with no notes yet", { kind: "none" }, {
    empty: p.locator("[data-notes-empty]"),
  });

  await p.goto(`${base}/cloud/files`);
  const folder = p.locator(`[data-entry="${VAULT}"]`);
  await folder.waitFor();
  await s.take(p, "files", "the owner's files, with a folder of notes", { kind: "click", target: "notes" }, {
    folder,
    notes: p.getByRole("link", { name: "Notes", exact: true }),
  });

  await folder.click({ button: "right" });
  await p.waitForSelector('[data-slot="context-menu"]');
  const open = p.locator('[data-slot="context-menu"] [data-item="folder-notes-open"]');
  await s.take(p, "folder-menu", "a right click on the folder", { kind: "click", target: "open" }, {
    open,
    publish: p.locator('[data-slot="context-menu"] [data-item="folder-kb-publish"]'),
  });
  await open.click();
  const home = p.locator('[data-note-row="Home.md"] a');
  await home.waitFor();
  await p.waitForSelector('[data-vault-tree] [data-tree-note="Home.md"]');
  await s.take(p, "list", "the vault's notes, on the page and under Cloud in the sidebar", { kind: "click", target: "home" }, { home, tree: p.locator("[data-vault-tree]") });
  await home.click();
  await waitNote(p, "Home.md");
  const tomatoes = p.locator('.note-body a.wikilink[data-note-path="Tomatoes.md"]').first();
  await s.take(p, "home", "a note, rendered", { kind: "click", target: "tomatoes" }, {
    tomatoes,
    tree: p.locator("[data-vault-tree]"),
    side: p.locator("[data-note-side]"),
    callout: p.locator(".callout").first(),
  });

  await tomatoes.click();
  await waitNote(p, "Tomatoes.md");
  const map = p.locator('[data-view="map"]');
  await s.take(p, "note", "a note with an embedded section, a folded callout and its backlinks", { kind: "click", target: "map" }, {
    map,
    embed: p.locator(".note-embed").first(),
    backlinks: p.locator('[data-side="backlinks"]'),
    graph: p.locator('[data-side="graph"]'),
  });

  await map.click();
  await p.waitForSelector("[data-mindmap] svg");
  const graphButton = p.locator("[data-graph-button]");
  await s.take(p, "mind-map", "the note as a mind map", { kind: "click", target: "graph" }, {
    mindmap: p.locator("[data-mindmap]"),
    graph: graphButton,
  });

  await graphButton.click();
  await p.waitForSelector("[data-vault-graph] [data-graph] canvas");
  const tags = p.locator('[data-graph-option="tags"]');
  await s.take(p, "graph", "every note and link in the vault", { kind: "click", target: "tags" }, {
    graph: p.locator("[data-vault-graph] [data-graph]"),
    tags,
  });
  await tags.click();
  await s.take(p, "graph-tags", "the graph with tags", { kind: "none" }, { graph: p.locator("[data-vault-graph] [data-graph]") });

  // Typing into a note: a link, completed from the vault's names.
  await p.goto(vaultUrl(base, "Planting calendar.md", "&view=edit"));
  await p.waitForSelector("[data-note-editor] [data-testid=collab-editor][data-ready]");
  await p.waitForSelector('[data-note-editor] [data-connection="live"]');
  await p.waitForSelector("[data-note-preview] .note-body h1");
  const editor = p.locator("[data-testid=collab-editor] .cm-content");
  await s.take(p, "edit", "the note's text beside the note", { kind: "click", target: "editor" }, {
    editor: p.locator("[data-testid=collab-editor]"),
    preview: p.locator("[data-note-preview]"),
  });
  await editor.click();
  await p.keyboard.press("Control+End");
  await p.keyboard.press("Enter");
  await p.keyboard.press("Enter");
  let typed = "";
  for (const ch of "Feed with [[Comp") {
    typed += ch;
    await p.keyboard.type(ch);
    await s.take(p, `type-${typed.length}`, `typing “${typed}”`, { kind: "type", target: "editor" }, {
      editor: p.locator("[data-testid=collab-editor]"),
    });
  }
  await p.waitForSelector(".cm-tooltip-autocomplete");
  await p.keyboard.press("Enter");
  await p.waitForFunction(() =>
    [...document.querySelectorAll("[data-note-preview] a.wikilink")].some((a) => a.getAttribute("data-note-path") === "Compost.md" && a.closest("p")?.textContent?.startsWith("Feed with")),
  );
  await s.take(p, "linked", "the link written, and drawn beside it", { kind: "click", target: "read" }, {
    read: p.locator('[data-view="read"]'),
    preview: p.locator("[data-note-preview]"),
  });

  // The box's search finds text inside the notes.
  await p.goto(vaultUrl(base, "Home.md"));
  await waitNote(p, "Home.md");
  await p.keyboard.press("Control+Shift+P");
  const field = p.getByRole("combobox", { name: /^Search pages/ });
  await field.fill("ladybirds");
  const hit = p.locator('[role="option"][data-group="notes"]', { hasText: "Aphids" }).first();
  await hit.waitFor();
  await s.take(p, "search-ladybirds", "searching for “ladybirds”", { kind: "click", target: "hit" }, { search: field, hit });
  await hit.click();
  await waitNote(p, "Pests/Aphids.md");
  await s.take(p, "found", "the note the search found", { kind: "none" });

  // A .note: MDX components beside Obsidian's syntax.
  await p.goto(vaultUrl(base, "Harvest.note"));
  await waitNote(p, "Harvest.note");
  await s.take(p, "note-mdx", "a .note, its callout, tabs and details drawn by losos-mdx", { kind: "none" }, {
    callout: p.locator("aside.callout").first(),
    tabs: p.locator(".mdx-tabs"),
    details: p.locator("details.mdx-details"),
  });

  // A .md note turned into a .note.
  await p.goto(vaultUrl(base, "Compost.md"));
  await waitNote(p, "Compost.md");
  const convert = p.locator("[data-convert-note]");
  await s.take(p, "convert", "a .md note, with Convert to .note", { kind: "click", target: "convert" }, { convert });
  await convert.click();
  await p.waitForFunction(() => new URLSearchParams(location.search).get("note") === "Compost.note");
  await waitNote(p, "Compost.note");
  await s.take(p, "converted", "the same note as a .note", { kind: "none" });

  // Publish the folder.
  await p.goto(`${base}/cloud/files`);
  await folder.waitFor();
  await folder.click({ button: "right" });
  const publish = p.locator('[data-slot="context-menu"] [data-item="folder-kb-publish"]');
  await publish.waitFor();
  await s.take(p, "publish-menu", "publishing the folder", { kind: "click", target: "publish" }, { publish });
  await publish.click();
  const dialog = p.locator("[data-publish-dialog]");
  await dialog.locator("[data-publish]").waitFor();
  await s.take(p, "publish-dialog", "who may read it", { kind: "click", target: "submit" }, {
    submit: dialog.locator("[data-publish]"),
    who: dialog.locator('[data-audience="anyone"]'),
  });
  await dialog.locator("[data-publish]").click();
  await dialog.locator("[data-site-url]").waitFor();
  await p.waitForFunction(() => !document.querySelector("[data-sonner-toast]"), undefined, { timeout: 30_000 }).catch(() => {});
  await s.take(p, "published", "the site's address", { kind: "none" }, { url: dialog.locator("[data-site-url]") });
  const address = (await dialog.locator("[data-site-url] a").textContent())?.trim() ?? "";
  if (!address.endsWith("/kb/kitchen-garden/")) throw new Error(`unexpected site address ${address}`);

  // The site, signed out.
  await anon.goto(address);
  await waitNote(anon, "Home.md");
  const kbTomatoes = anon.locator('.note-body a.wikilink[data-note-path="Tomatoes.md"]').first();
  await s.take(anon, "kb-home", "the knowledge base, read without signing in", { kind: "click", target: "tomatoes" }, {
    tomatoes: kbTomatoes,
    contents: anon.locator("[data-kb-contents]"),
  });
  if ((await anon.textContent("[data-vault-tree]"))?.includes("Private diary")) throw new Error("a private note is on the site");
  await kbTomatoes.click();
  await waitNote(anon, "Tomatoes.md");
  await s.take(anon, "kb-note", "a page of the knowledge base", { kind: "click", target: "graph" }, {
    graph: anon.locator('[data-view="graph"]'),
  });
  await anon.locator('[data-view="graph"]').click();
  await anon.waitForSelector("[data-vault-graph] [data-graph] canvas");
  await s.take(anon, "kb-graph", "the knowledge base's graph", { kind: "none" });
}

async function before(s, page, anon, base: string) {
  const p = page;
  // A note as it opened before Notes: its text in the editor.
  const ids = await p.evaluate(async (vault) => {
    const r = await fetch(`/cloud/api/files?path=${encodeURIComponent(vault)}`);
    const j = await r.json();
    return Object.fromEntries(j.entries.map((e) => [e.name, e.id]));
  }, VAULT);
  for (const [name, slug, title] of [
    ["Home.md", "home", "a note as plain text in the editor"],
    ["Tomatoes.md", "note", "a longer note as plain text"],
  ]) {
    await p.goto(`${base}/cloud/edit/${ids[name]}`);
    await p.waitForSelector("[data-testid=collab-editor][data-ready]");
    await p.waitForSelector('[data-connection="live"]');
    await s.take(p, slug, title);
  }
  await p.goto(`${base}/cloud/files/${encodeURIComponent(VAULT)}`);
  await p.waitForSelector('[data-entry="Home.md"]');
  await s.take(p, "folder", "the folder as a list of files");
  await p.goto(`${base}/cloud/files`);
  const folder = p.locator(`[data-entry="${VAULT}"]`);
  await folder.waitFor();
  await folder.click({ button: "right" });
  await p.waitForSelector('[data-slot="context-menu"]');
  await s.take(p, "folder-menu", "the folder's menu with knowledge bases off");
  await anon.goto(`${base}/kb/kitchen-garden/`);
  await anon.waitForSelector("[data-kb-missing]");
  await s.take(anon, "kb", "the site's address with knowledge bases off");
}

function parse(argv: string[]) {
  const pos: string[] = [];
  const opts: Record<string, string | boolean> = {};
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--before") opts.before = true;
    else if (["--commit", "--test", "--ca"].includes(a)) opts[a.slice(2)] = argv[++i];
    else pos.push(a);
  }
  if (pos.length < 4) {
    // Thrown: an uncaught error is what makes Bun exit non-zero.
    throw new Error("usage: notes-shots.ts BASE NAME PASSWORD OUT [--before] [--commit SHA] [--test NAME] [--ca FILE]");
  }
  return { base: pos[0], name: pos[1], password: pos[2], out: pos[3], opts };
}

const { base, name, password, out, opts } = parse(Bun.argv.slice(2));
const browser = await chromium.launch({
  args: [`--ignore-certificate-errors-spki-list=${await spkiPin(opts.ca ?? "/etc/losos-box.pem")}`],
});
const look = {
  viewport: VIEW,
  deviceScaleFactor: 2,
  colorScheme: "dark",
  locale: "en-US",
  timezoneId: "Europe/Bratislava",
  reducedMotion: "reduce",
};
const page = await (await browser.newContext(look)).newPage();
// A reader of the published site: another browser, never signed in.
const anon = await (await browser.newContext(look)).newPage();
// Every wait has room for an emulated machine.
page.setDefaultTimeout(120_000);
anon.setDefaultTimeout(120_000);
await signIn(page, base, name, password);

// What the admin page logs on a plain load (Sonner's refused stylesheet):
// Notes and the site may log nothing beyond it.
const baseline = new Set();
const problems: string[] = [];
let collecting = false;
for (const p of [page, anon]) {
  p.on("console", (m) => {
    if (m.type() !== "error") return;
    // What a site's page asks to learn that it is missing (404), and that
    // its reader is not signed in (401).
    if (/status of 40[14]/.test(m.text()) && /(\/kb\/api\/[^/]+\/site|\/api\/me)$/.test(m.location().url)) return;
    if (collecting) {
      if (!baseline.has(m.text())) problems.push(m.text());
    } else baseline.add(m.text());
  });
  p.on("pageerror", (e) => problems.push(String(e)));
}
await page.goto(`${base}/cloud/files`);
await page.waitForLoadState("networkidle");
collecting = true;

const s = new Shots(base, out, { commit: opts.commit ?? "", test: opts.test ?? "" });
try {
  if (opts.before) await before(s, page, anon, base);
  else await after(s, page, anon, base);
} catch (err) {
  await page.screenshot({ path: join(out, "failed-owner.png") }).catch(() => {});
  await anon.screenshot({ path: join(out, "failed-reader.png") }).catch(() => {});
  throw err;
} finally {
  await s.save();
}
await browser.close();
if (problems.length > 0) {
  // Thrown: an uncaught error is what makes Bun exit non-zero.
  throw new Error(`the pages reported errors:\n${problems.join("\n")}`);
}
