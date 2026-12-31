import type { CSSProperties } from "react";

/* The CSS a writer may put on an element. The browser reads it (a CSSOM
 * write, which the page's policy allows) and only the properties below are
 * taken over. None of them lifts an element out of the text: no `position`,
 * no `transform`, no `z-index`. Nor may a value fetch anything. */

type Styles = Record<string, string>;

const allowed =
  /^(?:color|background-(?:color|image|position-[xy]|size|repeat|clip|origin)|opacity|(?:min-|max-)?(?:width|height)|aspect-ratio|box-sizing|display|vertical-align|float|clear|object-(?:fit|position)|overflow-[xy]|(?:margin|padding)-(?:top|right|bottom|left)|border-(?:top|right|bottom|left)-(?:color|style|width)|border-(?:top|bottom)-(?:left|right)-radius|border-(?:collapse|spacing)|box-shadow|font-(?:family|size|style|weight|stretch|variant-[a-z-]+)|line-height|letter-spacing|word-(?:spacing|break)|overflow-wrap|white-space(?:-collapse)?|direction|text-(?:align|indent|transform|overflow|shadow|wrap-mode|decoration-(?:line|style|color|thickness)|underline-offset)|list-style-(?:type|position)|flex-(?:direction|wrap|grow|shrink|basis)|order|(?:row|column)-gap|(?:align|justify)-(?:content|items|self)|grid-(?:template-(?:columns|rows|areas)|auto-(?:columns|rows|flow)|(?:row|column)-(?:start|end))|column-(?:count|width)|caption-side|table-layout)$/u;

const functions: ReadonlySet<string> = new Set([
  "calc", "clamp", "color", "color-mix", "conic-gradient", "fit-content", "hsl", "hsla", "hwb", "lab", "lch", "light-dark",
  "linear-gradient", "max", "min", "minmax", "oklab", "oklch", "radial-gradient", "repeat", "repeating-conic-gradient",
  "repeating-linear-gradient", "repeating-radial-gradient", "rgb", "rgba",
]);

function harmless(value: string): boolean {
  const names = value.matchAll(/([^\s(),/*+]*)\(/gu);
  return [...names].every(([, name = ""]) => name === "" || functions.has(name.toLowerCase()));
}

/** The declarations of `css` that may apply, as React takes them. */
export function safeCss(css: string): Styles {
  const read = document.createElement("span").style;
  read.cssText = css;
  const kept: Styles = {};
  for (const name of Array.from(read)) {
    const value = read.getPropertyValue(name);
    if (value === "" || !allowed.test(name) || !harmless(value)) continue;
    kept[name.replace(/-([a-z])/gu, (_, letter: string) => letter.toUpperCase())] = value;
  }
  return kept;
}

/** A length of the `width` and `height` attributes: pixels or a share. */
function length(value: string | null): string | null {
  const [, number, unit] = /^\s*(\d{1,5}(?:\.\d+)?)\s*(px|%)?\s*$/u.exec(value ?? "") ?? [];
  return number === undefined ? null : `${number}${unit ?? "px"}`;
}

function size(el: Element): Styles {
  const width = length(el.getAttribute("data-md-width"));
  const height = length(el.getAttribute("data-md-height"));
  // A picture narrower than it asks for, on a phone, keeps its shape.
  if (el.localName === "img" && width?.endsWith("px") && height?.endsWith("px")) {
    return { width, height: "auto", aspectRatio: `${Number.parseFloat(width)} / ${Number.parseFloat(height)}` };
  }
  return { ...(width !== null && { width }), ...(height !== null && { height }) };
}

function alignment(el: Element): Styles {
  const align = (el.getAttribute("data-md-align") ?? "").toLowerCase();
  if (el.localName === "img") {
    if (align === "left" || align === "right") return { float: align };
    if (align === "center" || align === "middle") return { verticalAlign: "middle" };
    return align === "top" || align === "bottom" ? { verticalAlign: align } : {};
  }
  if (el.localName === "table") return align === "center" ? { marginLeft: "auto", marginRight: "auto" } : {};
  return ["left", "center", "right", "justify"].includes(align) ? { textAlign: align } : {};
}

/** How the writer asked `el` to look, by HTML's older attributes and then
 *  by its `style`; undefined when they asked for nothing. */
export function styleOf(el: Element): CSSProperties | undefined {
  const named = [
    ["color", el.getAttribute("data-md-color")],
    ["background-color", el.getAttribute("data-md-bgcolor")],
    ["vertical-align", el.getAttribute("data-md-valign")],
  ].map(([name, value]) => (value == null || value.includes(";") ? "" : `${name}:${value}`));
  const style = { ...size(el), ...alignment(el), ...safeCss(named.join(";")), ...safeCss(el.getAttribute("data-md-style") ?? "") };
  return Object.keys(style).length === 0 ? undefined : style;
}
