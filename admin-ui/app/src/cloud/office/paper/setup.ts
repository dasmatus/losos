/* A document's look, read from its front matter over its template's:
 *
 *   template: stn-01-6910     # a built-in look, or a .tmplt in LosOS Cloud
 *   standard: STN 01 6910     # a label, shown in Page setup
 *   page:
 *     margins: { top: 25mm, right: 15mm, bottom: 25mm, left: 25mm }
 *     font: Times New Roman
 *     fontSize: 12pt
 *     lineSpacing: 1.5
 *     align: justify
 *     paragraph: { indent: 12.5mm, spacing: 6pt }
 *     numbers: bottom-center
 *     titlePage: true
 *   headings: { numbered: true, sizes: [16pt, 14pt, 12pt], center: 1, bold: true, pageBreakBefore: 1 }
 *
 * The document's own keys win over the template's. Only these keys are
 * read: a template is data, never a stylesheet. */

import { pageOf, type PageSetup } from "./page";

export type Numbers = "none" | "bottom-center" | "bottom-center-dashed" | "bottom-right" | "top-center" | "top-right";

/** CSS lengths, each side. */
export interface Margins {
  top: string;
  right: string;
  bottom: string;
  left: string;
}

export interface Headings {
  numbered: boolean;
  /** Sizes of levels 1, 2, 3 and on; a missing level keeps its own. */
  sizes: string[];
  /** Levels up to this one are centred; 0 for none. */
  center: number;
  bold: boolean | null;
  /** Levels up to this one start a new page; 0 for none. */
  pageBreakBefore: number;
}

export interface Setup {
  page: PageSetup;
  margins: Margins | null;
  font: string | null;
  fontSize: string | null;
  lineSpacing: number | null;
  align: "left" | "justify" | null;
  indent: string | null;
  spacing: string | null;
  numbers: Numbers | null;
  titlePage: boolean;
  firstPageNumber: boolean;
  headings: Headings;
  standard: string | null;
  /** Whether anything beyond size, orientation and margin is set. */
  styled: boolean;
}

type Props = Record<string, unknown>;

function isProps(v: unknown): v is Props {
  return v !== null && typeof v === "object" && !Array.isArray(v);
}

/** `own` over `base`, objects merged key by key. */
export function merged(base: Props, own: Props): Props {
  const out: Props = { ...base };
  for (const [k, v] of Object.entries(own)) {
    const b = out[k];
    out[k] = isProps(b) && isProps(v) ? merged(b, v) : v;
  }
  return out;
}

/** A length as CSS: a bare number in `unit`, or a number with a unit
 * CSS knows. Anything else is left out. */
export function lengthOf(value: unknown, unit: "mm" | "pt"): string | null {
  if (typeof value === "number" && Number.isFinite(value) && value >= 0) return `${value}${unit}`;
  if (typeof value !== "string") return null;
  const s = value.trim();
  if (/^\d+(\.\d+)?$/.test(s)) return `${s}${unit}`;
  return /^\d+(\.\d+)?(mm|cm|in|pt|pc|px|em|rem)$/.test(s) ? s : null;
}

function marginsOf(value: unknown): Margins | null {
  if (!isProps(value)) return null;
  const side = (k: string) => lengthOf(value[k], "mm");
  const [top, right, bottom, left] = [side("top"), side("right"), side("bottom"), side("left")];
  if (top === null && right === null && bottom === null && left === null) return null;
  const fill = top ?? bottom ?? left ?? right ?? "25.4mm";
  return { top: top ?? fill, right: right ?? left ?? fill, bottom: bottom ?? top ?? fill, left: left ?? right ?? fill };
}

// A font name goes into a CSS string; quotes and backslashes cannot.
function fontOf(value: unknown): string | null {
  if (typeof value !== "string") return null;
  const s = value.trim();
  return s !== "" && s.length <= 80 && /^[\p{L}\p{N} ._-]+$/u.test(s) ? s : null;
}

function oneOf<T extends string>(value: unknown, list: readonly T[]): T | null {
  return typeof value === "string" ? (list.find((v) => v === value.trim().toLowerCase()) ?? null) : null;
}

function levelOf(value: unknown): number {
  if (value === true) return 1;
  return typeof value === "number" && Number.isInteger(value) && value >= 0 && value <= 6 ? value : 0;
}

function headingsOf(value: unknown): Headings {
  const h = isProps(value) ? value : {};
  const sizes = Array.isArray(h["sizes"]) ? h["sizes"].slice(0, 6).map((s) => lengthOf(s, "pt") ?? "") : [];
  return {
    numbered: h["numbered"] === true,
    sizes,
    center: levelOf(h["center"]),
    bold: typeof h["bold"] === "boolean" ? h["bold"] : h["style"] === "bold" ? true : h["style"] === "normal" ? false : null,
    pageBreakBefore: levelOf(h["pageBreakBefore"]),
  };
}

function spacingOf(value: unknown): number | null {
  const n = typeof value === "string" ? Number(value) : value;
  return typeof n === "number" && Number.isFinite(n) && n >= 0.8 && n <= 3 ? n : null;
}

/** The look of `props`, the document's front matter already merged over
 * its template's. */
export function setupOf(props: Props): Setup {
  const page = isProps(props["page"]) ? props["page"] : {};
  const paragraph = isProps(page["paragraph"]) ? page["paragraph"] : {};
  const headings = headingsOf(props["headings"]);
  const setup: Setup = {
    page: pageOf(props),
    margins: marginsOf(page["margins"]),
    font: fontOf(page["font"]),
    fontSize: lengthOf(page["fontSize"], "pt"),
    lineSpacing: spacingOf(page["lineSpacing"]),
    align: oneOf(page["align"], ["left", "justify"] as const),
    indent: lengthOf(paragraph["indent"], "mm"),
    spacing: lengthOf(paragraph["spacing"], "pt"),
    numbers: oneOf(page["numbers"], ["none", "bottom-center", "bottom-center-dashed", "bottom-right", "top-center", "top-right"] as const),
    titlePage: page["titlePage"] === true,
    firstPageNumber: page["firstPageNumber"] !== false,
    headings,
    standard: typeof props["standard"] === "string" ? props["standard"] : null,
    styled: false,
  };
  setup.styled =
    setup.font !== null ||
    setup.fontSize !== null ||
    setup.lineSpacing !== null ||
    setup.align !== null ||
    setup.indent !== null ||
    setup.spacing !== null ||
    setup.titlePage ||
    headings.numbered ||
    headings.sizes.length > 0 ||
    headings.center > 0 ||
    headings.bold !== null ||
    headings.pageBreakBefore > 0;
  return setup;
}

/** The template a document names, or null: a built-in id or a path. */
export function templateOf(props: Props): string | null {
  const t = props["template"];
  return typeof t === "string" && t.trim() !== "" ? t.trim() : null;
}

/** Whether the front matter sets any of the look's keys itself. */
export function setsLook(props: Props): boolean {
  return templateOf(props) !== null || isProps(props["headings"]) || (isProps(props["page"]) && Object.keys(props["page"]).some((k) => !["size", "orientation", "margin"].includes(k)));
}
