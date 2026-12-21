/* A look from setup.ts put on the page: custom properties and data
 * attributes on the page (and on the print's copy), read by setup.css,
 * and the print's @page rule. Both go through the CSSOM, which the admin
 * page's CSP allows; nothing here writes a style attribute or a <style>. */

import { MARGIN_MM, SIZE_MM } from "./page";
import type { Numbers, Setup } from "./setup";

/** The custom properties setup.css reads, null for "the default". */
function vars(setup: Setup): [string, string | null][] {
  const m = setup.margins;
  const sizes = setup.headings.sizes;
  return [
    ["--paper-mt", m?.top ?? null],
    ["--paper-mr", m?.right ?? null],
    ["--paper-mb", m?.bottom ?? null],
    ["--paper-ml", m?.left ?? null],
    ["--paper-font", setup.font === null ? null : `"${setup.font}"`],
    ["--paper-size", setup.fontSize],
    ["--paper-leading", setup.lineSpacing === null ? null : String(setup.lineSpacing)],
    ["--paper-indent", setup.indent],
    ["--paper-spacing", setup.spacing],
    ...[1, 2, 3, 4, 5, 6].map((l): [string, string | null] => [`--paper-h${l}`, sizes[l - 1] || null]),
  ];
}

/** Puts `setup` on `el`; with null, takes it off again. */
export function applySetup(el: HTMLElement, setup: Setup | null): void {
  for (const [name, value] of setup === null ? vars(blank()) : vars(setup)) {
    if (value === null) el.style.removeProperty(name);
    else el.style.setProperty(name, value);
  }
  const data = el.dataset;
  const set = (key: string, on: boolean, value = "true") => {
    if (on) data[key] = value;
    else delete data[key];
  };
  set("paperLook", setup?.styled === true);
  set("paperMargins", setup?.margins != null);
  set("paperAlign", setup?.align != null, setup?.align ?? "");
  set("paperBold", setup?.headings.bold != null, String(setup?.headings.bold));
}

function blank(): Setup {
  return {
    page: { size: "A4", orientation: "portrait", margin: "normal" },
    margins: null,
    font: null,
    fontSize: null,
    lineSpacing: null,
    align: null,
    indent: null,
    spacing: null,
    numbers: null,
    titlePage: false,
    firstPageNumber: true,
    headings: { numbered: false, sizes: [], center: 0, bold: null, pageBreakBefore: 0 },
    standard: null,
    styled: false,
  };
}

function quote(s: string): string {
  return `"${s.replace(/[\\"]/g, "\\$&").replace(/\n/g, " ")}"`;
}

/** The margin box a page number goes in, and what it says. */
function numberBox(numbers: Numbers): [string, string] | null {
  switch (numbers) {
    case "none":
      return null;
    case "bottom-center":
      return ["bottom-center", "counter(page)"];
    case "bottom-center-dashed":
      return ["bottom-center", '"- " counter(page) " -"'];
    case "bottom-right":
      return ["bottom-right", "counter(page)"];
    case "top-center":
      return ["top-center", "counter(page)"];
    case "top-right":
      return ["top-right", "counter(page)"];
  }
}

/** The print's page rule: size, margins, the document's header and
 * footer, and the page number where the look puts one. The document's
 * own footer wins over `numbers`. */
export function setupPrintRule(setup: Setup, header: string | null, footer: (string | null)[] | null): string {
  const [w, h] = SIZE_MM[setup.page.size];
  const [pw, ph] = setup.page.orientation === "portrait" ? [w, h] : [h, w];
  const m = setup.margins;
  const margin = m === null ? `${MARGIN_MM[setup.page.margin]}mm` : `${m.top} ${m.right} ${m.bottom} ${m.left}`;
  const font = setup.font === null ? "" : ` font-family: ${quote(setup.font)};`;
  const boxes: string[] = [];
  if (header !== null && header !== "") boxes.push(`@top-center { content: ${quote(header)}; }`);
  let numbered: string | null = null;
  if (footer !== null) {
    const content = footer.map((p) => (p === null ? "counter(page)" : quote(p))).join(" ") || '""';
    boxes.push(`@bottom-center { content: ${content};${font} }`);
    numbered = "bottom-center";
  } else if (setup.numbers !== null) {
    const box = numberBox(setup.numbers);
    if (box !== null && !(box[0] === "top-center" && header)) {
      boxes.push(`@${box[0]} { content: ${box[1]};${font} font-size: 10pt; }`);
      numbered = box[0];
    }
  }
  const first = numbered !== null && (setup.titlePage || !setup.firstPageNumber) ? ` @page :first { @${numbered} { content: none; } }` : "";
  return `@page { size: ${pw}mm ${ph}mm; margin: ${margin}; ${boxes.join(" ")} }${first}`;
}
