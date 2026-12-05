/* The browser half of Office import. The backend sends one HTML document with
 * every relevant XML part as a custom-element tree; this walks that tree once
 * and writes native MDX. Structure comes from the elements DOMParser made,
 * and text goes through escapeText so it reads back the same. */

import { escapeText } from "@/mdx/escape";

export interface ConvertedOffice {
  body: string;
  media: Record<string, string>;
  problems: string[];
}

type Parts = Map<string, Document>;
type Rel = { id: string; target: string; type: string };
type Style = { weight: string; style: string };

interface InlineContext {
  rels: Map<string, Rel>;
  problems: string[];
  styles?: Map<string, Style>;
  footnote?: (id: string) => string;
}

interface Sheet {
  name: string;
  doc: Document;
}

const parser = new DOMParser();

function documentOf(xml: string): Document {
  return parser.parseFromString(xml, "text/html");
}

function all(root: ParentNode | null, name: string): Element[] {
  if (!root) return [];
  return Array.from(root.querySelectorAll(name));
}

function first(root: ParentNode | null, name: string): Element | null {
  return root?.querySelector(name) ?? null;
}

function kids(root: ParentNode | null, name: string): Element[] {
  if (!root) return [];
  return Array.from(root.children).filter((el) => el.localName.toLowerCase() === name.toLowerCase());
}

function attr(el: Element | null, name: string): string {
  if (!el) return "";
  // HTML lowercases attribute names; the prepared parts keep XML spellings.
  const variants = [name, name.replace(/:/g, "-"), name.replace(/-/g, ":")];
  for (const variant of variants) {
    const found = el.getAttribute(variant);
    if (found !== null) return found;
  }
  return "";
}

function trimmed(el: Element | null, name: string): string {
  return attr(el, name).trim();
}

function basename(path: string): string {
  const clean = path.replace(/\\/g, "/").split("/").filter((p) => p && p !== "." && p !== "..");
  return clean[clean.length - 1] ?? "";
}

function resolve(base: string, target: string): string {
  const parts = base.split("/").filter(Boolean);
  parts.pop();
  for (const part of target.replace(/\\/g, "/").split("/")) {
    if (!part || part === ".") continue;
    if (part === "..") parts.pop();
    else parts.push(part);
  }
  return parts.join("/");
}

function quote(text: string): string {
  return `"${text
    .replace(/\\/g, "\\\\")
    .replace(/"/g, '\\"')
    .replace(/{/g, "\\{")
    .replace(/}/g, "\\}")
    .replace(/\n/g, " ")}"`;
}

function hrefTarget(href: string): string {
  return href.replace(/ /g, "%20").replace(/\)/g, "%29");
}

function collectParts(section: Element): { parts: Parts; media: Record<string, string> } {
  const parts: Parts = new Map();
  const media: Record<string, string> = {};
  for (const node of Array.from(section.children)) {
    const part = attr(node, "data-losos-part");
    /* The backend puts the body in <main data-losos-part> and the rest in
     * <template>. PPTX/XLSX already walk <main> on their own; DOCX/ODF
     * only read this map, so both tags have to land here. */
    if (part && (node.localName === "template" || node.localName === "main")) {
      parts.set(part, documentOf((node as HTMLElement).innerHTML));
      continue;
    }
    if (node.localName !== "template") continue;
    const source = attr(node, "data-losos-media");
    if (source) {
      const name = attr(node, "data-losos-name") || basename(source);
      media[name] = ((node as HTMLTemplateElement).content.textContent ?? "").replace(/\s+/g, "");
    }
  }
  return { parts, media };
}

function partEnding(parts: Parts, suffix: string): Document | null {
  for (const [path, doc] of parts) if (path === suffix || path.endsWith(suffix)) return doc;
  return null;
}

function relationships(doc: Document | null): Map<string, Rel> {
  const out = new Map<string, Rel>();
  if (!doc) return out;
  for (const el of all(doc, "Relationship")) {
    const id = attr(el, "Id");
    if (!id) continue;
    out.set(id, { id, target: attr(el, "Target"), type: attr(el, "Type") });
  }
  return out;
}

function relTarget(rels: Map<string, Rel>, id: string): string {
  return rels.get(id)?.target ?? "";
}

function pushBlock(blocks: string[], block: string): void {
  if (block.trim() !== "") blocks.push(block.trimEnd());
}

function finish(blocks: string[], problems: string[], media: Record<string, string>): ConvertedOffice {
  return { body: blocks.join("\n\n").trimEnd() + "\n", media, problems };
}

function plainText(root: ParentNode): string {
  return (root.textContent ?? "").replace(/\s+/g, " ").trim();
}

function wrap(text: string, open: string, close: string): string {
  return text ? `${open}${text}${close}` : "";
}

/** Escape inline text and keep the marks a native document can render. */
function inline(root: ParentNode, ctx: InlineContext, lineStart = true): string {
  let out = "";

  const renderChildren = (el: ParentNode, start: boolean): string => {
    let text = "";
    let beginning = start;
    for (const child of Array.from(el.childNodes)) {
      const piece = renderNode(child, beginning);
      text += piece;
      if (piece) beginning = false;
    }
    return text;
  };

  function renderNode(node: Node, start: boolean): string {
    if (node.nodeType === Node.TEXT_NODE) return escapeText(node.textContent ?? "", start);
    if (node.nodeType !== Node.ELEMENT_NODE) return "";
    const el = node as Element;
    const name = el.localName.toLowerCase();

    if (name === "w-fldsimple" && /PAGE/i.test(attr(el, "w:instr"))) return "<PageNumber />";
    if (name === "w-instrtext" && /PAGE/i.test(el.textContent ?? "")) return "<PageNumber />";
    if (name === "w-t" || name === "a-t") return escapeText(el.textContent ?? "", start);
    if (name === "w-tab") return "\t";
    if (name === "w-br") return "<br />";
    if (name === "w-hyperlink") {
      const href = relTarget(ctx.rels, attr(el, "data-r-id")) || attr(el, "r-id");
      if (!href) {
        ctx.problems.push("a hyperlink had no relationship");
        return renderChildren(el, start);
      }
      const label = inline(el, ctx, false).trim() || escapeText(href, false);
      return `[${label}](${hrefTarget(href)})`;
    }
    if (name === "text-a") {
      const href = attr(el, "xlink:href") || attr(el, "xlink-href");
      const label = inline(el, ctx, false).trim() || escapeText(href, false);
      return href ? `[${label}](${hrefTarget(href)})` : label;
    }
    if (name === "w-footnotereference") {
      const id = attr(el, "w:id") || "1";
      return ctx.footnote ? ctx.footnote(id) : `[^${escapeText(id, false)}]`;
    }
    if (name === "text-note") {
      const id = attr(el, "data-losos-note-id") || "1";
      return `[^${escapeText(id, false)}]`;
    }
    if (name === "a-blip") {
      const target = relTarget(ctx.rels, attr(el, "data-r-embed")) || attr(el, "data-r-embed");
      return target ? `<Figure src=${quote(basename(target))} />` : "";
    }
    if (name === "w-ins" || name === "w-del") {
      const text = inline(el, ctx, false);
      return text
        ? `${wrap(text, "<small>", "</small>")}<Comment text=${quote(`data-losos-change=${name === "w-ins" ? "inserted" : "deleted"}`)} />`
        : "";
    }
    if (name === "w-r") {
      const pr = first(el, "w-rPr");
      let text = renderChildren(el, start);
      if (pr) {
        if (first(pr, "w-b")) text = wrap(text, "**", "**");
        if (first(pr, "w-i")) text = wrap(text, "*", "*");
        if (first(pr, "w-u")) text = wrap(text, "<u>", "</u>");
        if (first(pr, "w-strike")) text = wrap(text, "<s>", "</s>");
        if (first(pr, "w-highlight")) text = wrap(text, "<mark>", "</mark>");
        if (first(pr, "w-sub")) text = wrap(text, "<sub>", "</sub>");
        if (first(pr, "w-sup")) text = wrap(text, "<sup>", "</sup>");
      }
      return text;
    }
    if (name === "text-span") {
      const styleName = attr(el, "text:style-name") || attr(el, "text-style-name");
      const style = ctx.styles?.get(styleName);
      let text = renderChildren(el, start);
      if (/bold/i.test(style?.weight ?? "")) text = wrap(text, "**", "**");
      else if (/italic/i.test(style?.style ?? "")) text = wrap(text, "*", "*");
      return text;
    }
    if (name === "w-b") return wrap(inline(el, ctx, false), "**", "**");
    if (name === "w-i") return wrap(inline(el, ctx, false), "*", "*");
    if (name === "w-u") return wrap(inline(el, ctx, false), "<u>", "</u>");
    if (name === "w-strike") return wrap(inline(el, ctx, false), "<s>", "</s>");
    if (name === "w-highlight") return wrap(inline(el, ctx, false), "<mark>", "</mark>");
    if (name === "w-sub") return wrap(inline(el, ctx, false), "<sub>", "</sub>");
    if (name === "w-sup") return wrap(inline(el, ctx, false), "<sup>", "</sup>");

    // Properties carry no prose, and tables/drawings are emitted as blocks.
    if (
      name === "w-rpr" ||
      name === "w-ppr" ||
      name === "a-ppr" ||
      name === "w-numpr" ||
      name === "w-numfmt" ||
      name === "w-lvltext" ||
      name === "w-name" ||
      name === "p-nvsppr" ||
      name === "p-nvpr" ||
      name === "p-ph" ||
      name === "w-drawing" ||
      name === "p-pic" ||
      name === "w-tbl" ||
      name === "a-tbl"
    ) {
      return "";
    }
    return renderChildren(el, start);
  }

  out = renderChildren(root, lineStart);
  return out;
}

function cellValue(cell: Element, ctx: InlineContext): string {
  return inline(cell, ctx, false).replace(/\s+/g, " ").trim();
}

function gfmTable(rows: string[][]): string[] {
  if (rows.length === 0) return [];
  const width = Math.max(...rows.map((r) => r.length));
  const line = (cells: string[]) => {
    const padded = [...cells];
    while (padded.length < width) padded.push("");
    // A backslash must be doubled first: a lone one before the escaped
    // pipe would escape it again and break the table.
    return `| ${padded.map((c) => c.replace(/\\/g, "\\\\").replace(/\|/g, "\\|")).join(" | ")} |`;
  };
  return [
    line(rows[0] ?? []),
    `| ${Array(width).fill("---").join(" | ")} |`,
    ...rows.slice(1).map(line),
  ];
}

function sectionFrontMatter(size: string, orientation: string): string | null {
  if (!size && !orientation) return null;
  const lines = ["---", "page:"];
  if (size) lines.push(`  size: ${size}`);
  if (orientation) lines.push(`  orientation: ${orientation}`);
  lines.push("---");
  return lines.join("\n");
}

function pageSize(width: number, height: number): string {
  const short = Math.min(width, height);
  for (const [value, name] of [
    [11906, "A4"],
    [8344, "A5"],
    [14040, "Letter"],
    [20160, "Legal"],
  ] as [number, string][]) {
    if (Math.abs(short - value) < 200) return name;
  }
  return "";
}

function convertDocx(parts: Parts, media: Record<string, string>, problems: string[]): ConvertedOffice {
  const blocks: string[] = [];
  const doc = partEnding(parts, "word/document.xml");
  const ctx: InlineContext = {
    rels: relationships(partEnding(parts, "word/_rels/document.xml.rels")),
    problems,
  };

  const outlines = new Map<string, number>();
  for (const style of all(partEnding(parts, "word/styles.xml") ?? documentOf(""), "w-style")) {
    const id = attr(style, "w:styleId") || attr(style, "w:styleid");
    const level = trimmed(first(first(style, "w-pPr"), "w-outlineLvl"), "w:val");
    if (id && level !== "") outlines.set(id, Number(level));
  }

  const lists = new Map<string, Map<number, boolean>>();
  const numbering = partEnding(parts, "word/numbering.xml") ?? documentOf("");
  const abstracts = new Map<string, Map<number, boolean>>();
  for (const abstract of all(numbering, "w-abstractNum")) {
    const id = attr(abstract, "w:abstractNumId") || attr(abstract, "w:abstractnumid");
    const levels = new Map<number, boolean>();
    for (const level of kids(abstract, "w-lvl")) {
      const index = Number(trimmed(level, "w:ilvl"));
      const fmt = trimmed(first(level, "w-numFmt"), "w:val");
      levels.set(index, fmt !== "bullet" && fmt !== "none");
    }
    abstracts.set(id, levels);
  }
  for (const num of all(numbering, "w-num")) {
    const id = attr(num, "w:numId") || attr(num, "w:numid");
    const abstractId = trimmed(first(num, "w-abstractNumId"), "w:val");
    const levels = abstracts.get(abstractId);
    if (id && levels) lists.set(id, levels);
  }

  const footnotes = new Map<string, string>();
  for (const note of all(partEnding(parts, "word/footnotes.xml") ?? documentOf(""), "w-footnote")) {
    footnotes.set(attr(note, "w:id"), plainText(note));
  }
  for (const note of all(partEnding(parts, "word/endnotes.xml") ?? documentOf(""), "w-endnote")) {
    footnotes.set(`end:${attr(note, "w:id")}`, plainText(note));
  }
  ctx.footnote = (id) => {
    if (!footnotes.has(id)) footnotes.set(id, "");
    return `[^${escapeText(id, false)}]`;
  };

  if (!doc) {
    problems.push("word/document.xml is missing");
    return finish(blocks, problems, media);
  }
  const body = first(doc, "w-body") ?? doc;
  const size = first(first(body, "w-sectPr"), "w-pgSz");
  if (size) {
    const front = sectionFrontMatter(
      pageSize(Number(trimmed(size, "w:w")), Number(trimmed(size, "w:h"))),
      trimmed(size, "w:orient") === "landscape" ? "landscape" : "",
    );
    if (front) blocks.push(front);
  }

  const paragraph = (p: Element): void => {
    const blips = all(p, "a-blip");
    if (blips.length) {
      for (const blip of blips) {
        const target = relTarget(ctx.rels, attr(blip, "data-r-embed"));
        if (target) pushBlock(blocks, `<Figure src=${quote(basename(target))} />`);
      }
      return;
    }
    if (all(p, "w-br").some((br) => trimmed(br, "w:type") === "page")) {
      pushBlock(blocks, "<PageBreak />");
      return;
    }
    const text = inline(p, ctx).replace(/\s+/g, " ").trim();
    if (!text) return;
    const style = trimmed(first(first(p, "w-pPr"), "w-pStyle"), "w:val");
    const level = outlines.get(style);
    if (level !== undefined) {
      pushBlock(blocks, `${"#".repeat(Math.min(Math.max(level + 1, 1), 6))} ${text}`);
      return;
    }
    const numPr = first(first(p, "w-pPr"), "w-numPr");
    if (numPr) {
      const index = Number(trimmed(first(numPr, "w-ilvl"), "w:val"));
      const id = trimmed(first(numPr, "w-numId"), "w:val");
      const ordered = lists.get(id)?.get(index) ?? false;
      pushBlock(blocks, `${"  ".repeat(index)}${ordered ? "1." : "-"} ${text}`);
      return;
    }
    pushBlock(blocks, text);
  };

  const table = (tbl: Element): void => {
    const rows: string[][] = [];
    let spans = false;
    for (const tr of kids(tbl, "w-tr")) {
      const row: string[] = [];
      for (const tc of kids(tr, "w-tc")) {
        const grid = trimmed(first(tc, "w-tcPr"), "w:gridSpan");
        const merge = trimmed(first(tc, "w-tcPr"), "w:vMerge");
        if (grid || merge) spans = true;
        row.push(cellValue(tc, ctx));
      }
      rows.push(row);
    }
    if (spans) {
      pushBlock(blocks, nativeTable(rows));
    } else {
      pushBlock(blocks, gfmTable(rows).join("\n"));
    }
  };

  for (const child of Array.from(body.children)) {
    if (child.localName === "w-p") paragraph(child);
    else if (child.localName === "w-tbl") table(child);
  }

  for (const [id, text] of footnotes) {
    if (text) pushBlock(blocks, `[^${escapeText(id, false)}]: ${escapeText(text, false)}`);
  }
  for (const [path, part] of parts) {
    if (!/word\/(header|footer)\d*\.xml$/.test(path)) continue;
    const header = path.includes("/header");
    const text = inline(part, ctx).replace(/\s+/g, " ").trim();
    if (text) pushBlock(blocks, `<${header ? "Header" : "Footer"}>\n${text}\n</${header ? "Header" : "Footer"}>`);
  }
  return finish(blocks, problems, media);
}

function nativeTable(rows: string[][]): string {
  const out = ["<Table>"];
  for (const [index, row] of rows.entries()) {
    out.push(`<Row${index === 0 ? " header" : ""}>`);
    for (const cell of row) out.push(`<Cell>${cell || " "}</Cell>`);
    out.push("</Row>");
  }
  out.push("</Table>");
  return out.join("\n");
}

function slideLayout(parts: Parts, rels: Map<string, Rel>): string {
  const layout = Array.from(rels.values()).find((rel) => /\/slideLayout$/.test(rel.type));
  if (!layout) return "content";
  const doc = parts.get(resolve("ppt/slides", layout.target)) ?? partEnding(parts, basename(layout.target));
  const type = trimmed(first(doc ?? documentOf(""), "p-sldLayout"), "type");
  if (type === "title" || type === "titleOnly") return "title";
  if (type === "twoCol" || type === "twoObj" || type === "twoObjTxt") return "two-columns";
  if (type === "pic" || type === "picture") return "picture";
  return "content";
}

const SKIPPED_SLIDE_TYPES = new Set(["dt", "ftr", "sldNum", "hdr"]);
const SKIPPED_NOTES_TYPES = new Set(["sldImg", "sldNum", "hdr", "ftr", "dt"]);

function noteText(p: Element): string {
  const clone = p.cloneNode(true) as Element;
  // Field codes (e.g. the slide number) are not speaker-note text.
  for (const fld of Array.from(clone.querySelectorAll("a-fld"))) fld.remove();
  return inline(clone, { rels: new Map(), problems: [] }).replace(/\s+/g, " ").trim();
}

function notesFor(section: Element, parts: Parts, rels: Map<string, Rel>, slideNo: string): string {
  const docs: Document[] = [];
  for (const rel of rels.values()) {
    if (!/\/notesSlide$/.test(rel.type)) continue;
    const doc = parts.get(resolve("ppt/slides", rel.target)) ?? partEnding(parts, basename(rel.target));
    if (doc) docs.push(doc);
  }
  const numbered = `ppt/notesSlides/notesSlide${slideNo}.xml`;
  const direct = parts.get(numbered) ?? partEnding(parts, numbered);
  if (direct && !docs.includes(direct)) docs.push(direct);
  void section;
  for (const doc of docs) {
    const shapes = all(doc, "p-sp");
    const ignored = (shape: Element): boolean => SKIPPED_NOTES_TYPES.has(trimmed(first(shape, "p-ph"), "type"));
    const bodyShapes = shapes.filter((shape) => trimmed(first(shape, "p-ph"), "type") === "body");
    const paragraphs =
      bodyShapes.length > 0
        ? bodyShapes.flatMap((shape) => all(shape, "a-p"))
        : all(doc, "a-p").filter((p) => {
            const shape = p.closest("p-sp");
            return !shape || !ignored(shape);
          });
    const text = paragraphs
      .map((p) => noteText(p))
      .filter((line) => line !== "" && !/^\d+$/.test(line))
      .join("\n");
    if (text) return text;
  }
  return "";
}

function listLevel(pr: Element | null): number {
  const raw = trimmed(pr, "lvl");
  if (raw === "") return 0;
  const n = Number(raw);
  if (!Number.isFinite(n)) return 0;
  return Math.min(Math.max(Math.trunc(n), 0), 8);
}

function convertPptx(
  section: Element,
  parts: Parts,
  media: Record<string, string>,
  problems: string[],
): ConvertedOffice {
  const blocks: string[] = [];
  const slides = Array.from(section.children).filter(
    (el) => el.localName === "main" && attr(el, "data-losos-part").startsWith("ppt/slides/"),
  );
  if (slides.length === 0) problems.push("ppt/presentation.xml has no slides");

  for (const slidePart of slides) {
    const path = attr(slidePart, "data-losos-part");
    const doc = documentOf((slidePart as HTMLElement).innerHTML);
    const ctx: InlineContext = {
      rels: relationships(parts.get(resolve(path, `_rels/${basename(path)}.rels`)) ?? null),
      problems,
    };
    // Order inside a slide: title, body, tables, pictures, notes.
    const lines: string[] = [`<Slide layout="${slideLayout(parts, ctx.rels)}">`];
    let title = "";
    const bodyBlocks: string[] = [];
    let lastWasItem = false;
    const pushItem = (text: string, level: number): void => {
      const line = `${"  ".repeat(level)}- ${text}`;
      if (lastWasItem && bodyBlocks.length > 0) bodyBlocks[bodyBlocks.length - 1] += `\n${line}`;
      else bodyBlocks.push(line);
      lastWasItem = true;
    };
    const pushPara = (text: string): void => {
      pushBlock(bodyBlocks, text);
      lastWasItem = false;
    };
    for (const shape of all(doc, "p-sp")) {
      const ph = first(shape, "p-ph");
      const type = trimmed(ph, "type");
      if (type === "title" || type === "ctrTitle") {
        title = inline(shape, ctx).replace(/\s+/g, " ").trim();
        continue;
      }
      if (SKIPPED_SLIDE_TYPES.has(type)) continue;
      const plainShape = type === "subTitle";
      // Content placeholders inherit bullets from the master layout.
      const listShape =
        ph !== null && (type === "body" || type === "obj" || (type === "" && (ph.hasAttribute("idx") || attr(ph, "idx") !== "")));
      for (const p of all(shape, "a-p")) {
        const pr = first(p, "a-pPr");
        const text = inline(p, ctx).replace(/\s+/g, " ").trim();
        if (text === "") continue;
        const noBullet = first(pr, "a-buNone") !== null;
        const explicitBullet = first(pr, "a-buChar") !== null || first(pr, "a-buAutoNum") !== null;
        if (plainShape) pushPara(text);
        else if (listShape ? !noBullet : explicitBullet) pushItem(text, listLevel(pr));
        else pushPara(text);
      }
    }
    if (title) lines.push(`# ${title}`);
    lines.push(...bodyBlocks);
    for (const tbl of all(doc, "a-tbl")) {
      const rows: string[][] = [];
      for (const tr of kids(tbl, "a-tr")) rows.push(kids(tr, "a-tc").map((tc) => cellValue(tc, ctx)));
      const table = gfmTable(rows);
      if (table.length > 0) lines.push(table.join("\n"));
    }
    for (const blip of all(doc, "a-blip")) {
      const target = relTarget(ctx.rels, attr(blip, "data-r-embed"));
      if (target) lines.push(`<Figure src=${quote(basename(target))} />`);
    }
    // A Slide needs at least one block (ProseMirror block+); keep it non-empty.
    if (lines.length === 1) lines.push("&#160;");
    const notes = notesFor(section, parts, ctx.rels, attr(slidePart, "data-losos-slide"));
    if (notes) lines.push(`<Notes>\n${notes}\n</Notes>`);
    lines.push("</Slide>");
    pushBlock(blocks, lines.join("\n\n"));
  }
  return finish(blocks, problems, media);
}

function sharedStrings(doc: Document | null): string[] {
  if (!doc) return [];
  return all(doc, "si").map((si) =>
    all(si, "t")
      .map((t) => t.textContent ?? "")
      .join(""),
  );
}

function columnIndex(ref: string): number {
  const letters = ref.match(/^[A-Za-z]+/)?.[0] ?? "A";
  let n = 0;
  for (const ch of letters.toUpperCase()) n = n * 26 + ch.charCodeAt(0) - 64;
  return n - 1;
}

function rowIndex(ref: string): number {
  return Number(ref.match(/\d+/)?.[0] ?? "1") - 1;
}

function cellText(cell: Element, strings: string[]): string {
  const type = attr(cell, "t");
  const v = first(cell, "v")?.textContent?.trim() ?? "";
  if (type === "s") return strings[Number(v)] ?? "";
  if (type === "inlineStr")
    return all(first(cell, "is") ?? cell, "t")
      .map((t) => t.textContent ?? "")
      .join("");
  if (type === "b") return v === "1" ? "true" : "false";
  return v;
}

function boldStyles(doc: Document | null): Set<number> {
  const out = new Set<number>();
  if (!doc) return out;
  const fonts = all(doc, "font");
  all(doc, "xf").forEach((xf, index) => {
    const font = fonts[Number(attr(xf, "fontId"))];
    const b = first(font ?? documentOf(""), "b");
    if (b && attr(b, "val") !== "0" && attr(b, "val") !== "false") out.add(index);
  });
  return out;
}

function mergeSpans(sheet: Element): Map<string, [number, number]> {
  const spans = new Map<string, [number, number]>();
  for (const merge of all(sheet, "mergeCell")) {
    const ref = attr(merge, "ref").split(":");
    if (ref.length !== 2) continue;
    const from = ref[0] ?? "A1";
    const to = ref[1] ?? from;
    spans.set(`${rowIndex(from)}:${columnIndex(from)}`, [
      columnIndex(to) - columnIndex(from) + 1,
      rowIndex(to) - rowIndex(from) + 1,
    ]);
  }
  return spans;
}

function convertXlsx(
  sheets: Sheet[],
  parts: Parts,
  media: Record<string, string>,
  problems: string[],
): ConvertedOffice {
  const blocks: string[] = [];
  const strings = sharedStrings(partEnding(parts, "xl/sharedStrings.xml"));
  const bold = boldStyles(partEnding(parts, "xl/styles.xml"));
  if (sheets.length === 0) problems.push("no worksheets were selected");

  for (const { name, doc } of sheets) {
    pushBlock(blocks, `# ${escapeText(name || "Sheet", true)}`);
    const sheet = first(doc, "worksheet") ?? doc.documentElement;
    const cells = new Map<string, { text: string; bold: boolean }>();
    let maxRow = 0;
    let maxCol = 0;
    for (const cell of all(sheet, "c")) {
      const ref = attr(cell, "r");
      const row = rowIndex(ref);
      const col = columnIndex(ref);
      maxRow = Math.max(maxRow, row);
      maxCol = Math.max(maxCol, col);
      const s = attr(cell, "s");
      cells.set(`${row}:${col}`, {
        text: escapeText(cellText(cell, strings), false),
        bold: bold.has(s === "" ? 0 : Number(s)),
      });
    }
    const spans = mergeSpans(sheet);
    const covered = new Set<string>();
    for (const [key, span] of spans) {
      const [row = 0, col = 0] = key.split(":").map(Number);
      for (let r = row; r < row + span[1]; r++)
        for (let c = col; c < col + span[0]; c++) covered.add(`${r}:${c}`);
    }
    const grid: string[][] = [];
    for (let r = 0; r <= maxRow; r++) {
      const row: string[] = [];
      for (let c = 0; c <= maxCol; c++) {
        const cell = cells.get(`${r}:${c}`);
        let text = cell?.text ?? "";
        if (cell?.bold && text) text = `**${text}**`;
        row.push(text);
      }
      grid.push(row);
    }
    if (spans.size) {
      const out = ["<Table>"];
      for (const [r, row] of grid.entries()) {
        out.push(`<Row${r === 0 ? " header" : ""}>`);
        for (const [c, text] of row.entries()) {
          if (covered.has(`${r}:${c}`)) continue;
          const span = spans.get(`${r}:${c}`);
          const attrs = span ? ` colSpan="${span[0]}" rowSpan="${span[1]}"` : "";
          out.push(`<Cell${attrs}>${text || " "}</Cell>`);
        }
        out.push("</Row>");
      }
      out.push("</Table>");
      pushBlock(blocks, out.join("\n"));
    } else {
      pushBlock(blocks, gfmTable(grid).join("\n"));
    }
    const formulas: string[] = [];
    for (const cell of all(sheet, "c")) {
      const f = first(cell, "f")?.textContent?.trim();
      if (f) formulas.push(`> Formula: =${escapeText(f, false)}`);
    }
    if (formulas.length) pushBlock(blocks, formulas.join("\n"));
  }
  for (const image of Object.keys(media)) pushBlock(blocks, `<Figure src=${quote(basename(image))} />`);
  return finish(blocks, problems, media);
}

function odfStyles(doc: Document | null): Map<string, Style> {
  const out = new Map<string, Style>();
  if (!doc) return out;
  for (const style of all(doc, "style-style")) {
    const name = attr(style, "style:name") || attr(style, "style-name");
    const props = first(style, "style-text-properties");
    out.set(name, {
      weight: attr(props, "fo:font-weight") || attr(props, "fo-font-weight"),
      style: attr(props, "fo:font-style") || attr(props, "fo-font-style"),
    });
  }
  return out;
}

function odfInline(root: ParentNode, ctx: InlineContext): string {
  return inline(root, ctx).trim();
}

function odfList(el: Element, ctx: InlineContext, blocks: string[], depth: number): void {
  for (const item of kids(el, "text-list-item")) {
    for (const child of Array.from(item.children)) {
      if (child.localName === "text-p") {
        const text = odfInline(child, ctx);
        if (text) pushBlock(blocks, `${"  ".repeat(depth)}- ${text}`);
      } else if (child.localName === "text-list") {
        odfList(child, ctx, blocks, depth + 1);
      }
    }
  }
}

function repeated(value: string): number {
  const n = Number(value || "1");
  return Number.isFinite(n) && n > 0 && n < 10000 ? n : 1;
}

function odfTable(el: Element, ctx: InlineContext, blocks: string[]): void {
  const rows: string[][] = [];
  for (const row of kids(el, "table-table-row")) {
    const cells: string[] = [];
    const rowRepeat = repeated(attr(row, "table:number-rows-repeated"));
    for (const cell of kids(row, "table-table-cell")) {
      const text = odfInline(cell, ctx).replace(/\s+/g, " ").trim();
      const count = repeated(attr(cell, "table:number-columns-repeated"));
      for (let i = 0; i < count; i++) cells.push(text);
    }
    for (let i = 0; i < rowRepeat; i++) rows.push([...cells]);
  }
  pushBlock(blocks, gfmTable(rows).join("\n"));
}

function convertOdf(
  section: Element,
  parts: Parts,
  media: Record<string, string>,
  problems: string[],
): ConvertedOffice {
  const blocks: string[] = [];
  const content = partEnding(parts, "content.xml") ?? documentOf("");
  const ctx: InlineContext = {
    rels: new Map(),
    problems,
    styles: odfStyles(partEnding(parts, "styles.xml")),
  };
  const footnotes: string[] = [];
  for (const note of all(content, "text-note")) {
    footnotes.push(plainText(first(note, "text-note-body") ?? note));
    note.setAttribute("data-losos-note-id", String(footnotes.length));
  }
  const body = first(content, "office-body") ?? content.documentElement;
  const slides = ["odp", "odg"].includes(attr(section, "data-ext"));

  const withContent = (root: Element, layout: string, slide: boolean, title = ""): void => {
    const lines: string[] = slide ? [`<Slide layout="${layout}">`] : [];
    if (slide && title) lines.push(`# ${escapeText(title, true)}`);
    for (const child of Array.from(root.children)) {
      const name = child.localName;
      if (name === "text-h") {
        const level = Number(attr(child, "text:outline-level") || attr(child, "text-outline-level") || "1");
        const text = odfInline(child, ctx);
        if (text) lines.push(`${"#".repeat(Math.min(Math.max(level, 1), 6))} ${text}`);
      } else if (name === "text-p") {
        const text = odfInline(child, ctx);
        if (text) lines.push(text);
      } else if (name === "text-list") {
        const nested: string[] = [];
        odfList(child, ctx, nested, 0);
        lines.push(...nested);
      } else if (name === "table-table") {
        const nested: string[] = [];
        odfTable(child, ctx, nested);
        lines.push(...nested);
      } else if (name === "draw-frame" || name === "draw-image") {
        const image = first(child, "draw-image") ?? child;
        const href = attr(image, "xlink:href") || attr(image, "xlink-href");
        if (href) lines.push(`<Figure src=${quote(basename(href))} />`);
      } else if (name === "presentation-notes") {
        const notes = plainText(child);
        if (notes) lines.push(`<Notes>\n${escapeText(notes, true)}\n</Notes>`);
      } else if (name === "draw-custom-shape" || name === "draw-text-box") {
        const text = odfInline(child, ctx);
        if (text) lines.push(text);
      }
    }
    if (slide) lines.push("</Slide>");
    if (lines.length) pushBlock(blocks, lines.join("\n"));
  };

  if (slides) {
    for (const page of all(body, "draw-page")) {
      withContent(page, "content", true, attr(page, "draw:name") || attr(page, "draw-name"));
    }
  } else {
    const root = first(body, "office-text") ?? first(body, "office-spreadsheet") ?? body;
    for (const table of kids(root, "table-table")) {
      pushBlock(blocks, `# ${escapeText(attr(table, "table:name") || attr(table, "table-name"), true)}`);
      odfTable(table, ctx, blocks);
    }
    withContent(root, "content", false);
  }
  for (const [index, note] of footnotes.entries()) {
    pushBlock(blocks, `[^${index + 1}]: ${escapeText(note, false)}`);
  }
  if (!first(content, "office-body")) problems.push("content.xml has no office:body");
  return finish(blocks, problems, media);
}

/** Convert one prepared document into MDX. Every failure is a `problems`
 * entry; an empty body is the caller's sign not to create a file. */
export function htmlToMdx(html: string): ConvertedOffice {
  const doc = documentOf(html);
  const section = first(doc, "#office") ?? first(doc, "section");
  if (!section) return { body: "", media: {}, problems: ["the prepared document has no office section"] };
  const { parts, media } = collectParts(section);
  const problems: string[] = [];
  const ext = attr(section, "data-ext");
  if (["docx", "docm", "dotx"].includes(ext)) return convertDocx(parts, media, problems);
  if (["pptx", "pptm", "ppsx"].includes(ext)) return convertPptx(section, parts, media, problems);
  if (["xlsx", "xlsm", "xlsb"].includes(ext)) {
    const sheets = Array.from(section.children)
      .filter((el) => el.localName === "main" && attr(el, "data-losos-part").startsWith("xl/worksheets/"))
      .map((el) => ({ name: attr(el, "data-losos-sheet"), doc: documentOf((el as HTMLElement).innerHTML) }));
    return convertXlsx(sheets, parts, media, problems);
  }
  if (["odt", "ods", "odp", "odg"].includes(ext)) return convertOdf(section, parts, media, problems);
  problems.push(`unsupported import format .${ext}`);
  return { body: "", media, problems };
}
