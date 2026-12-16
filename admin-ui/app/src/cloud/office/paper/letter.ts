import * as React from "react";

/* Letter templates: where the blocks of a letter's first page sit, read
 * from the front matter's `letter:` key as the national standards give
 * them (DIN 5008 / DIN 676, ÖNORM A 1080, STN 01 6910, ČSN 01 6910):
 *
 *   letter:
 *     address: { top: 45mm, left: 20mm, width: 85mm, height: 45mm, zone: 17.7mm }
 *     info: { top: 50mm, left: 125mm, width: 75mm }
 *     reference: { tabs: [50mm, 90mm, 135mm] }   # from the left margin
 *     foldMarks: [105mm, 210mm]
 *     holeMark: 148.5mm
 *
 * Every other distance is from the sheet's edge. The blocks are <LetterPart>
 * elements in the text (losos-mdx); the page CSP refuses `style`
 * attributes, so their places go into one constructed style sheet
 * (letterSheet), which the editor adopts while the document is open. */

/** A distance in millimetres, from `45mm`, `4.5cm`, `1in`, `12pt` or a
 * bare number of millimetres; null for anything else. */
export function millimetres(value: unknown): number | null {
  if (typeof value === "number" && Number.isFinite(value)) return value;
  if (typeof value !== "string") return null;
  const m = /^\s*(\d+(?:[.,]\d+)?)\s*(mm|cm|in|pt)?\s*$/.exec(value);
  if (m === null) return null;
  const n = Number(m[1]!.replace(",", "."));
  switch (m[2]) {
    case "cm":
      return n * 10;
    case "in":
      return n * 25.4;
    case "pt":
      return (n * 25.4) / 72;
    default:
      return n;
  }
}

export interface Box {
  top: number;
  left: number;
  width: number;
  height: number | null;
  /** DIN 676's notation zone at the field's top, above the address. */
  zone: number;
}

export interface Letter {
  /** The page's margins, which the print counts from. */
  margin: { top: number; right: number; bottom: number; left: number };
  /** Whether the print numbers the pages (`page.numbers` not `none`). */
  numbers: boolean;
  address: Box | null;
  info: Box | null;
  tabs: number[];
  foldMarks: number[];
  holeMark: number | null;
}

function record(v: unknown): Record<string, unknown> {
  return v !== null && typeof v === "object" && !Array.isArray(v) ? (v as Record<string, unknown>) : {};
}

function boxOf(v: unknown): Box | null {
  const b = record(v);
  const top = millimetres(b["top"]);
  const left = millimetres(b["left"]);
  const width = millimetres(b["width"]);
  if (top === null || left === null || width === null) return null;
  return { top, left, width, height: millimetres(b["height"]), zone: millimetres(b["zone"]) ?? 0 };
}

function lengths(v: unknown): number[] {
  return Array.isArray(v) ? v.map(millimetres).filter((n): n is number => n !== null) : [];
}

/** The letter layout a document's properties ask for, or null when they
 * name none. */
export function letterOf(props: Record<string, unknown>): Letter | null {
  if (!("letter" in props)) return null;
  const l = record(props["letter"]);
  const page = record(props["page"]);
  const margins = record(page["margins"]);
  const side = (k: string) => millimetres(margins[k]) ?? 25.4;
  return {
    margin: { top: side("top"), right: side("right"), bottom: side("bottom"), left: side("left") },
    numbers: page["numbers"] !== "none",
    address: boxOf(l["address"]),
    info: boxOf(l["info"]),
    tabs: lengths(record(l["reference"])["tabs"]),
    foldMarks: lengths(l["foldMarks"]),
    holeMark: millimetres(l["holeMark"]),
  };
}

function mm(n: number): string {
  return `${Math.round(n * 100) / 100}mm`;
}

/** One positioned block, on the screen (from the sheet's edge) and in
 * the print (from the printed area's corner, inside the page margins). */
function place(part: string, box: Box, margin: Letter["margin"]): string {
  const height = box.height === null ? "" : `height: ${mm(box.height)}; overflow: hidden;`;
  const zone = box.zone > 0 ? `padding-top: ${mm(box.zone)};` : "";
  const size = `position: absolute; margin: 0; width: ${mm(box.width)}; ${height} ${zone}`;
  return (
    `.paper-page.paper-letter .letter-${part} { ${size} top: ${mm(box.top)}; left: ${mm(box.left)}; }\n` +
    `.paper-print-letter .letter-${part} { ${size} top: ${mm(box.top - margin.top)}; left: ${mm(box.left - margin.left)}; }\n`
  );
}

/** The marks at the left edge where the sheet is folded and punched. */
function marks(letter: Letter): string {
  const at = [...letter.foldMarks.map((y) => [y, 5] as const), ...(letter.holeMark === null ? [] : [[letter.holeMark, 8] as const])];
  return at
    .map(([y, w], i) => {
      const line = `content: ""; position: absolute; height: 0; border-top: 0.25pt solid currentColor; width: ${mm(w)};`;
      return (
        `.paper-page.paper-letter .paper-letter-mark-${i} { ${line} top: ${mm(y)}; left: 3mm; }\n` +
        `.paper-print-letter .paper-letter-mark-${i} { ${line} top: ${mm(y - letter.margin.top)}; left: ${mm(3 - letter.margin.left)}; }\n`
      );
    })
    .join("");
}

/** How many fold and hole marks the page draws. */
export function markCount(letter: Letter): number {
  return letter.foldMarks.length + (letter.holeMark === null ? 0 : 1);
}

/** The style sheet's text for `letter`: the blocks in their places, the
 * reference line's columns at its tab stops, the marks, and the text
 * starting below the address field. */
export function letterCss(letter: Letter): string {
  // The sheet, not ProseMirror's own positioned root, places the blocks,
  // and its top and left padding are the letter's margins.
  let css = ":is(.paper-page.paper-letter, .paper-print-letter) { position: relative; }\n";
  // Over the template look's fixed margins (template.css).
  css += `.paper-page.paper-letter { padding-top: ${mm(letter.margin.top)} !important; padding-left: ${mm(letter.margin.left)} !important; }\n`;
  css += ":is(.paper-page.paper-letter, .paper-print-letter) .paper-text { position: static; }\n";
  if (letter.address !== null) css += place("address", letter.address, letter.margin);
  if (letter.address !== null && letter.address.zone > 0) {
    // The return line sits at the foot of the notation zone, above the
    // first line of the address.
    const a = letter.address;
    css += place("return", { ...a, top: a.top + a.zone - 4, height: null, zone: 0 }, letter.margin);
  }
  if (letter.info !== null) css += place("info", letter.info, letter.margin);
  if (letter.address !== null) {
    const below = Math.max(letter.address.top + (letter.address.height ?? 40), letter.info?.top ?? 0) + 8.46 - letter.margin.top;
    css += `:is(.paper-page.paper-letter, .paper-print-letter) .paper-text { padding-top: ${mm(below)}; }\n`;
    css += `:is(.paper-page.paper-letter, .paper-print-letter) .letter-head { position: absolute; top: ${mm(letter.margin.top)}; left: ${mm(letter.margin.left)}; right: 0; }\n`;
    css += `.paper-print-letter .letter-head { top: 0; left: 0; }\n`;
  }
  letter.tabs.forEach((x, i) => {
    const prev = i === 0 ? 0 : letter.tabs[i - 1]!;
    css += `:is(.paper-page.paper-letter, .paper-print-letter) .letter-reference :is(td, th):nth-child(${i + 1}) { width: ${mm(x - prev)}; }\n`;
  });
  return css + marks(letter);
}

/** The print's page rule for `letter`: its own margins, so the blocks,
 * placed from the printed area's corner, land where the standard puts
 * them on the sheet; page numbers, when kept, from the second page. */
export function letterPrintRule(letter: Letter): string {
  const { top, right, bottom, left } = letter.margin;
  const numbers = letter.numbers ? "@bottom-center { content: counter(page); } " : "";
  return `@page { size: 210mm 297mm; margin: ${mm(top)} ${mm(right)} ${mm(bottom)} ${mm(left)}; ${numbers}} @page :first { @bottom-center { content: none; } }`;
}

/** Adopts the sheet for `letter` while it is set; the CSP allows a
 * constructed sheet where it refuses a `<style>` element. */
export function useLetterSheet(letter: Letter | null): void {
  const css = letter === null ? "" : letterCss(letter);
  React.useEffect(() => {
    if (css === "") return;
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(css);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    return () => {
      document.adoptedStyleSheets = document.adoptedStyleSheets.filter((s) => s !== sheet);
    };
  }, [css]);
}

/** Puts the fold and hole marks into `page` (the page on the screen, or
 * the print's copy), replacing any it had. */
export function drawMarks(page: HTMLElement, letter: Letter | null): void {
  page.querySelectorAll(":scope > .paper-letter-mark").forEach((m) => m.remove());
  const count = letter === null ? 0 : markCount(letter);
  for (let i = 0; i < count; i++) {
    const mark = document.createElement("span");
    mark.className = `paper-letter-mark paper-letter-mark-${i}`;
    mark.setAttribute("aria-hidden", "true");
    page.prepend(mark);
  }
}
