// The office-paper pictures of files that are already in LosOS Cloud
// (nix/tests/office-paper.nix uploads them), opened from the files bar:
// numbered figures, and documents and templates in a template's look.
// nix/tests/office-paper-shots.ts drives them.

/** The uploaded files the pictures open. */
export enum Sample {
  Figures = "Figures.paper",
  Report = "Report.paper",
  Letterhead = "Letterhead.tmplt",
}

/** The editor's text. */
export function pm(p) {
  return p.locator("[data-testid=paper-editor] .ProseMirror");
}

/** Waits for the editor, live with the box and drawn. */
export async function waitPaper(p, name: string) {
  await p.locator("[data-paper-office]").waitFor();
  await p.getByRole("heading", { level: 1, name: name.replace(/\.[^.]+$/, "") }).waitFor();
  await p.locator('[data-testid=office-saved][data-connection="live"]').waitFor();
  await p.locator("[data-testid=paper-editor][data-ready]").waitFor();
  await p.locator("[data-testid=paper-toolbar] [data-action=strong]:not([disabled])").waitFor();
}

/** Opens a file from the files bar's list in whatever opens it. */
async function openFile(p, base: string, name: string) {
  await p.goto(`${base}/cloud/files`);
  const row = p.locator(`[data-entry="${name}"]`);
  await row.waitFor();
  const link = row.locator("a[href]").first();
  const href = (await link.count()) > 0 ? await link.getAttribute("href") : null;
  if (href !== null) await p.goto(new URL(href, `${base}/cloud/`).toString());
}

/** A Slovak document with numbered figures, references to them, a list of
 * tables and GitHub's Markdown: the captions carry their numbers. */
export async function figures(s, p, base: string) {
  await openFile(p, base, Sample.Figures);
  await waitPaper(p, Sample.Figures);
  await pm(p).locator("figure[data-label] .mdx-caption-label").first().waitFor();
  const labels = await pm(p).locator("figure[data-label] > :is(figcaption, .paper-figure-caption) > .mdx-caption-label").allTextContents();
  if (labels.join(" ") !== "Obr. 1: Tabuľka 1: Výpis 1:") throw new Error(`the captions read ${labels.join(" ")}`);
  await s.take(p, "figures", "numbered figures, a list of tables and references to them, in Slovak", { kind: "none" }, {
    caption: pm(p).locator("figure[data-label]").nth(1),
    ref: pm(p).locator(".mdx-ref").first(),
  });
  await pm(p).locator(".paper-lof-list").scrollIntoViewIfNeeded();
  await s.take(p, "figures-list", "task boxes, a link typed as an address and the list of tables", { kind: "none" }, {
    list: pm(p).locator(".mdx-lof"),
  });
}

/** A document in the STN 01 6910 look, its title page and its numbered
 * chapters, and a template's menu; after, a document made from it. */
export async function templates(s, p, base: string, old: boolean) {
  await openFile(p, base, Sample.Report);
  await pm(p).waitFor();
  if (!old) await pm(p).locator(".paper-title-block").first().waitFor();
  await p.waitForTimeout(1500);
  await s.take(p, "template", old ? "a document naming the STN 01 6910 template" : "a document in the STN 01 6910 look: its title page and the sheet's end", { kind: "none" }, {
    page: p.getByTestId("paper-page"),
  });
  await pm(p).getByText("The beds", { exact: true }).last().evaluate((el) => el.scrollIntoView({ block: "center" }));
  await p.waitForTimeout(500);
  await s.take(p, "template-chapters", old ? "its chapters" : "numbered chapters, the contents without the title page, and a footnote's short rule", { kind: "none" }, {
    page: p.getByTestId("paper-page"),
  });

  await p.goto(`${base}/cloud/files`);
  const row = p.locator(`[data-entry="${Sample.Letterhead}"]`);
  await row.waitFor();
  await row.click({ button: "right" });
  const menu = p.locator('[data-slot="context-menu"], [data-row-menu]').first();
  await menu.waitFor();
  const item = menu.getByRole("menuitem", { name: "New document from template" });
  await s.take(p, "template-menu", old ? "a right click on a template" : "a right click on a template: New document from template", { kind: old ? "none" : "click", target: "item" }, {
    open: menu.getByRole("menuitem", { name: "Open", exact: true }),
    ...(old ? {} : { item }),
  });
  if (old) {
    await p.keyboard.press("Escape");
    return;
  }
  await item.click();
  await p.waitForURL(/\/cloud\/office\/\d+$/);
  await waitPaper(p, "Letterhead.paperx");
  await pm(p).locator(".paper-title-block").first().waitFor();
  await p.waitForTimeout(1000);
  await s.take(p, "from-template", "a new packed document beside the template, in its look, its text ready to fill in", { kind: "none" }, {
    page: p.getByTestId("paper-page"),
  });
}
