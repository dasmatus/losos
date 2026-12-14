/* Browser checks: chat composer Markdown input and rendered messages. */

import type { Page } from "playwright";
import tailwind from "bun-plugin-tailwind";
import { losos } from "../bundler";
import assert from "./assert.ts";
import { box, CHAT_CSP, launch, runner } from "./harness.ts";

declare global {
  interface Window {
    __sent: string[];
    __x?: number;
    __violations?: string[];
  }
}

const here = import.meta.dir;
const appRoot = `${here}/..`;
const harnessHtml = `${here}/fixtures/chat-composer/index.html`;
const shots = Bun.env.CHAT_SHOTS;
const MESSAGE = "Message";

const TYPES: Record<string, string> = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json",
  ".svg": "image/svg+xml",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".ico": "image/x-icon",
  ".wasm": "application/wasm",
  ".woff": "font/woff",
  ".woff2": "font/woff2",
};

const J_MESSAGES = [
  "**b** *i* ~~s~~ ==m== `c`",
  "- one\n- two",
  "- [x] done\n- [ ] todo",
  "| a | b |\n| - | - |\n| 1 | 2 |",
  "```ts\nconst x = 1;\n```",
  "$x^2$",
  "$$\nx^2\n$$",
  "> q",
  "> [!tip] Title\n> text",
  "https://example.org",
  "# H",
  "[@plan.canvas](/cloud/files?fileid=7)",
];

const PICTURES = { blur: "everyone", trusted: [], nudityCheck: false, detailsCheck: true, age: null, child: false, mayShowAll: false };

// Bun.build makes the folder; Playwright makes the screenshots' one.
const outdir = `${Bun.env.TMPDIR ?? "/tmp"}/chat-composer-${crypto.randomUUID()}`;
const built = await Bun.build({
  entrypoints: [harnessHtml],
  outdir,
  root: appRoot,
  target: "browser",
  plugins: [tailwind, losos({ publicPath: "/", workers: new Map() })],
  define: { "process.env.NODE_ENV": '"development"' },
});
if (!built.success) {
  for (const log of built.logs) console.error(log);
  throw new Error("bundling chat composer harness failed");
}

function csp(body: BodyInit | null, status = 200, contentType = "text/plain; charset=utf-8"): Response {
  return new Response(body, { status, headers: { "Content-Security-Policy": CHAT_CSP, "Content-Type": contentType } });
}
const json = (status: number, body: unknown): Response => csp(JSON.stringify(body), status, "application/json");

function inside(root: string, rel: string): string | null {
  let decoded: string;
  try {
    decoded = decodeURIComponent(rel);
  } catch {
    return null;
  }
  const path = `${root}/${decoded.replace(/^\/+/, "")}`;
  return decoded.split("/").includes("..") ? null : path;
}

/** The file name's extension with its dot, or "" when it has none. */
function extension(path: string): string {
  const name = path.slice(path.lastIndexOf("/") + 1);
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(dot) : "";
}

const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(req) {
    const pathname = new URL(req.url).pathname;
    if (pathname === "/api/profiles") return json(200, { people: [] });
    if (pathname.startsWith("/api/")) return json(404, { error: "not found" });
    if (pathname === "/favicon.ico") return csp(null, 204);
    const rel = pathname === "/" ? "tests/fixtures/chat-composer/index.html" : pathname;
    const path = inside(outdir, rel);
    if (path === null) return csp("not found", 404);
    const file = Bun.file(path);
    if (!(await file.exists())) return csp("not found", 404);
    return csp(file, 200, TYPES[extension(path)] ?? "application/octet-stream");
  },
});
const origin = `http://127.0.0.1:${server.port}`;

const { check, finish } = runner();
const browser = await launch();

const field = (page: Page) => page.getByRole("textbox", { name: MESSAGE, exact: true });
const editor = (page: Page) => page.locator('[data-testid="composer"] .cm-editor');
const scroller = (page: Page) => page.locator('[data-testid="composer"] .cm-scroller');
const composer = (page: Page) => page.locator('[data-testid="composer"]');
const sent = (page: Page) => page.locator('[data-testid="sent"]');

async function dataValue(page: Page): Promise<string> {
  return (await field(page).getAttribute("data-value")) ?? "";
}
async function rawSent(page: Page): Promise<string[]> {
  return page.evaluate(() => window.__sent ?? []);
}
async function settle(page: Page, problems: string[]): Promise<void> {
  await page.waitForTimeout(50);
  const violations = await page.evaluate(() => window.__violations ?? []);
  assert.deepEqual(violations, [], `CSP violations: ${violations.join(", ")}`);
  assert.deepEqual(problems, [], `page errors:\n${problems.join("\n")}`);
}

async function open(options: { colorScheme?: "light" | "dark"; viewport?: { width: number; height: number } } = {}) {
  const context = await browser.newContext({
    viewport: options.viewport ?? { width: 1280, height: 900 },
    colorScheme: options.colorScheme ?? "light",
    locale: "en-US",
  });
  const problems: string[] = [];
  const page = await context.newPage();
  page.on("pageerror", (error) => problems.push(`page error: ${error.message}`));
  page.on("console", (msg) => {
    if (msg.type() === "error") problems.push(`console error: ${msg.text()}`);
  });
  await page.addInitScript(() => {
    window.__violations = [];
    document.addEventListener("securitypolicyviolation", (event) => {
      window.__violations?.push(`${event.violatedDirective} ${event.blockedURI}`);
    });
  });
  await page.route("**/api/pictures", (route) => route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(PICTURES) }));
  await page.goto(origin);
  await field(page).waitFor();
  return { page, problems, settle: () => settle(page, problems), close: () => context.close() };
}

async function sendMessage(page: Page, raw: string): Promise<void> {
  await field(page).click();
  await page.keyboard.insertText(raw);
  await page.keyboard.press("Enter");
}
async function sendJMessages(page: Page): Promise<void> {
  for (const message of J_MESSAGES) await sendMessage(page, message);
  await page.waitForFunction((count) => (window.__sent?.length ?? 0) >= count, J_MESSAGES.length);
}

async function caretAfterChip(page: Page): Promise<void> {
  await field(page).evaluate((el) => {
    const root = el.getRootNode();
    if (!(root instanceof ShadowRoot)) throw new Error("editor is not in a shadow root");
    const chip = root.querySelector(".cm-md-mention");
    if (chip === null) throw new Error("no mention chip");
    const range = document.createRange();
    range.setStartAfter(chip);
    range.collapse(true);
    document.getSelection()?.removeAllRanges();
    document.getSelection()?.addRange(range);
  });
  await page.waitForTimeout(50);
}

async function shoot(page: Page, name: string): Promise<void> {
  if (shots === undefined || shots === "") return;
  await page.screenshot({ path: `${shots}/${name}` });
}

try {
  await check("the chat input has no toolbar or editor buttons", async () => {
    const { page, settle, close } = await open();
    assert.equal(await page.getByTestId("rich-composer-toolbar").count(), 0);
    const noShadowButtons = await field(page).evaluate((el) => {
      const root = el.getRootNode();
      return root instanceof ShadowRoot && root.querySelectorAll("button").length === 0;
    });
    assert.ok(noShadowButtons, "no buttons inside the editor shadow root");
    await field(page).waitFor();
    await settle();
    await close();
  });

  await check("typing Markdown formats live and keeps the markers while the caret is inside", async () => {
    const { page, settle, close } = await open();
    const typed = "**bold** and *it* and ~~gone~~ and `code` and ==mark==";
    await field(page).click();
    await page.keyboard.type(typed);
    assert.equal(await dataValue(page), typed);
    for (const cls of ["cm-md-strong", "cm-md-em", "cm-md-strike", "cm-md-code", "cm-md-mark"]) {
      assert.ok((await composer(page).locator(`.${cls}`).count()) > 0, cls);
    }
    await page.keyboard.press("Home");
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("ArrowRight");
    await page.waitForTimeout(100);
    assert.ok((await composer(page).locator(".cm-md-marker").count()) > 0, "markers inside a construct");
    await page.keyboard.press("End");
    await page.keyboard.press("Shift+Enter");
    assert.equal(await dataValue(page), typed + "\n");
    const first = composer(page).locator(".cm-line").first();
    let firstLine = "";
    const deadline = Date.now() + 2000;
    for (;;) {
      firstLine = await first.innerText();
      const markerCount = await first.locator(".cm-md-marker").count();
      const leftover = ["**", "~~", "=="].some((marker) => firstLine.includes(marker));
      if (markerCount === 0 && !leftover) break;
      if (Date.now() >= deadline) break;
      await page.waitForTimeout(50);
    }
    assert.equal(await first.locator(".cm-md-marker").count(), 0);
    for (const marker of ["**", "~~", "=="]) assert.ok(!firstLine.includes(marker), `${marker} in ${firstLine}`);
    await settle();
    await close();
  });

  await check("Enter sends the raw Markdown and clears and refocuses the input", async () => {
    const { page, settle, close } = await open();
    await field(page).click();
    await page.keyboard.type("Hello **world**");
    await page.keyboard.press("Enter");
    await sent(page).locator("strong", { hasText: "world" }).waitFor();
    assert.deepEqual(await rawSent(page), ["Hello **world**"]);
    assert.equal(await dataValue(page), "");
    const focused = await field(page).evaluate((el) => {
      const root = el.getRootNode();
      return root instanceof ShadowRoot ? root.activeElement === el : document.activeElement === el;
    });
    assert.ok(focused, "input is the active element");
    await settle();
    await close();
  });

  await check("Shift+Enter makes a newline and does not send; lists continue", async () => {
    const { page, settle, close } = await open();
    await field(page).click();
    await page.keyboard.type("- one");
    await page.keyboard.press("Shift+Enter");
    await page.keyboard.type("two");
    assert.equal(await dataValue(page), "- one\n- two");
    assert.deepEqual(await rawSent(page), []);
    await settle();
    await close();
  });

  await check("IME composition: Enter while composing does not send", async () => {
    const { page, settle, close } = await open();
    await field(page).click();
    await page.keyboard.type("hello");
    await field(page).evaluate((el) => {
      el.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", isComposing: true, bubbles: true, cancelable: true }));
    });
    assert.deepEqual(await rawSent(page), []);
    await settle();
    await close();
  });

  await check("the input starts one line high, grows with text and stops at a third of the window", async () => {
    const { page, settle, close } = await open({ viewport: { width: 1280, height: 900 } });
    const initial = (await box(editor(page))).height;
    assert.ok(initial < 60, `initial height ${initial}`);
    await field(page).click();
    for (let i = 0; i < 15; i += 1) await page.keyboard.press("Shift+Enter");
    const grown = (await box(editor(page))).height;
    const viewportHeight = await page.evaluate(() => window.innerHeight);
    assert.ok(grown > initial, `${grown} > ${initial}`);
    assert.ok(grown <= viewportHeight / 3 + 2, `${grown} <= ${viewportHeight / 3 + 2}`);
    const scrolls = await scroller(page).evaluate((el) => el.scrollHeight > el.clientHeight);
    assert.ok(scrolls, "scroller scrolls");
    await settle();
    await close();
  });

  await check("the placeholder shows when empty", async () => {
    const { page, settle, close } = await open();
    const placeholder = composer(page).locator(".cm-placeholder");
    await placeholder.waitFor();
    assert.equal(await placeholder.innerText(), MESSAGE);
    await field(page).waitFor();
    assert.equal(await field(page).getAttribute("aria-label"), MESSAGE);
    await settle();
    await close();
  });

  await check("a file mention is one atomic chip", async () => {
    const { page, settle, close } = await open();
    await field(page).click();
    await page.keyboard.insertText("see [@plan.canvas](/cloud/files?fileid=7) ok");
    const chip = composer(page).locator(".cm-md-mention");
    await chip.waitFor();
    assert.ok((await chip.innerText()).includes("plan.canvas"));
    assert.equal(await dataValue(page), "see [@plan.canvas](/cloud/files?fileid=7) ok");
    await caretAfterChip(page);
    await page.keyboard.press("Backspace");
    assert.equal(await dataValue(page), "see  ok");
    await settle();
    await close();
  });

  await check("a pasted text goes in as plain text", async () => {
    const { page, settle, close } = await open();
    await field(page).click();
    await field(page).evaluate((el) => {
      const data = new DataTransfer();
      data.setData("text/plain", "a *b*");
      el.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true }));
    });
    await page.waitForTimeout(50);
    assert.equal(await dataValue(page), "a *b*");
    await settle();
    await close();
  });

  await check("sent messages show the Notes extras", async () => {
    const { page, settle, close } = await open();
    await sendJMessages(page);
    const list = sent(page);
    for (const tag of ["strong", "em", "del", "mark", "code", "ul", "table", "blockquote", "h1"]) {
      assert.ok((await list.locator(tag).count()) > 0, tag);
    }
    const tasks = list.locator('input[type="checkbox"][disabled]');
    assert.equal(await tasks.count(), 2);
    const checked = await tasks.evaluateAll((els) => els.filter((el) => (el as HTMLInputElement).checked).length);
    assert.equal(checked, 1);
    const table = list.locator("table").first();
    assert.equal(await table.locator("tr").first().locator("th,td").count(), 2);
    const hljs = await list.locator("pre code").evaluateAll((els) =>
      els.some((el) => [...el.querySelectorAll("span")].some((span) => [...span.classList].some((c) => c.startsWith("hljs-")))),
    );
    assert.ok(hljs, "hljs-* spans in fenced ts");
    assert.ok((await list.locator("pre > code").count()) > 0, "fenced code");
    assert.ok((await list.locator("math").count()) > 0, "maths");
    assert.ok((await list.locator('math[display="block"], .math-block').count()) > 0, "display block");
    assert.ok((await list.locator(".callout").count()) > 0, "callout");
    const external = list.locator('a[href="https://example.org"][target="_blank"]');
    assert.ok((await external.count()) > 0, "autolink");
    assert.ok(((await external.first().getAttribute("rel")) ?? "").split(/\s+/).includes("noopener"), "rel noopener");
    const mention = list.locator("a[data-mention]", { hasText: "plan.canvas" });
    assert.ok((await mention.count()) > 0, "file mention chip");
    assert.equal(await mention.first().getAttribute("href"), "/cloud/files?fileid=7");
    assert.ok(!(await list.innerText()).includes("[@plan.canvas]("), "no plain link with brackets");
    await shoot(page, "messages.png");
    await settle();
    await close();
  });

  await check("what Notes does but chat must not stays inert", async () => {
    const { page, settle, close } = await open();
    const kMessages = [
      "[[Some note]]",
      "%%not hidden%%",
      "---\na: b\n---",
      "<script>window.__x=1</script>",
      '<img src=x onerror="window.__x=1">',
      "[click](javascript:window.__x=1)",
      "![alt](https://example.org/a.png)",
    ];
    for (const message of kMessages) await sendMessage(page, message);
    await page.waitForFunction((count) => (window.__sent?.length ?? 0) >= count, kMessages.length);
    const children = sent(page).locator(":scope > *");
    const msg = (i: number) => children.nth(i);
    const plain = (await msg(0).innerText()).replace(/\u200B/g, "");
    assert.ok(plain.includes("[[Some note]]"), plain);
    assert.equal(await msg(0).locator("a").count(), 0);
    const comments = (await msg(1).innerText()).replace(/\u200B/g, "");
    assert.ok(comments.includes("%%not hidden%%"), comments);
    const props = await msg(2).innerText();
    assert.ok(props.includes("a: b"), props);
    assert.equal(await msg(2).locator("table, [data-properties], .properties").count(), 0);
    assert.equal(await msg(3).locator("script, img").count(), 0);
    assert.equal(await msg(4).locator("script, img").count(), 0);
    assert.equal(await msg(5).locator("a").count(), 0);
    assert.equal(await sent(page).locator("a[href^='javascript:'], a[href*='javascript:']").count(), 0);
    assert.equal(await msg(6).locator("img").count(), 0);
    assert.equal(await page.evaluate(() => window.__x), undefined);
    await settle();
    await close();
  });

  await check("plain messages look as before", async () => {
    const { page, settle, close } = await open();
    await sendMessage(page, "hello there");
    const msg = sent(page).locator(":scope > *").first();
    assert.equal(await msg.innerText(), "hello there");
    assert.equal(await msg.locator("ul, table, strong").count(), 0);
    const tags = await msg.evaluate((el) => [...el.querySelectorAll("*")].map((node) => node.localName));
    assert.ok(tags.every((tag) => tag === "p" || tag === "div"), tags.join(", "));
    await settle();
    await close();
  });

  await check("private details stay masked", async () => {
    const { page, settle, close } = await open();
    await sendMessage(page, "my IBAN SK3112000000198742637541");
    await sent(page).locator("[data-detail]").waitFor();
    await settle();
    await close();
  });

  async function takeScreenshots(colorScheme: "light" | "dark", suffix: string): Promise<void> {
    {
      const { page, settle, close } = await open({ colorScheme, viewport: { width: 420, height: 600 } });
      await shoot(page, `composer-empty${suffix}.png`);
      await field(page).click();
      await page.keyboard.type("**bold** and *it* and ~~gone~~ and `code` and ==mark==");
      await page.keyboard.press("Home");
      await page.keyboard.press("ArrowRight");
      await page.keyboard.press("ArrowRight");
      await shoot(page, `composer-typing${suffix}.png`);
      await page.keyboard.press("End");
      await page.keyboard.press("Shift+Enter");
      await shoot(page, `composer-formatted${suffix}.png`);
      await settle();
      await close();
    }
    {
      const { page, settle, close } = await open({ colorScheme });
      await sendJMessages(page);
      await sent(page).locator("strong").waitFor();
      await shoot(page, `messages${suffix}.png`);
      await settle();
      await close();
    }
  }

  if (shots !== undefined && shots !== "") {
    await takeScreenshots("light", "");
    await takeScreenshots("dark", "-dark");
  }
} finally {
  await browser.close();
  server.stop(true);
}

finish();
