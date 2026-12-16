/* Setting a card's words as SVG text for the exported picture (export.ts):
 * the theme's colours resolved, Markdown blocks broken into lines that fit,
 * and the lines placed in a box. */

import { type Inline, plain } from "./inline";
import type { Block } from "./markdown";

/** The margin round the picture, and the size of a card's words. */
export enum Measure {
  Pad = 40,
  Base = 14,
}

export function esc(s: string): string {
  return s.replace(/[<>&"']/g, (c) => ({ "<": "&lt;", ">": "&gt;", "&": "&amp;", '"': "&quot;", "'": "&#39;" })[c]!);
}

/** Every var(--x) in a value, resolved against the page's theme. */
export function resolver(): (value: string) => string {
  const cs = getComputedStyle(document.documentElement);
  const cache = new Map<string, string>();
  const one = (name: string): string => {
    let v = cache.get(name);
    if (v === undefined) {
      v = cs.getPropertyValue(name).trim();
      cache.set(name, v);
    }
    return v;
  };
  const resolve = (value: string): string => {
    let out = value;
    for (let i = 0; i < 6 && out.includes("var("); i++) out = out.replace(/var\((--[\w-]+)\)/g, (_, n: string) => one(n) || "currentColor");
    return out;
  };
  return resolve;
}

export interface Line {
  text: string;
  size: number;
  bold: boolean;
  italic?: boolean;
  mono?: boolean;
  muted?: boolean;
  /** Indent in px. */
  indent: number;
  gap: number;
  rule?: boolean;
}

let measureCtx: CanvasRenderingContext2D | null = null;
export function measure(text: string, size: number, bold: boolean, mono: boolean, family: string): number {
  measureCtx ??= document.createElement("canvas").getContext("2d");
  if (!measureCtx) return text.length * size * 0.55;
  measureCtx.font = `${bold ? 600 : 400} ${size}px ${mono ? "ui-monospace, monospace" : family}`;
  return measureCtx.measureText(text).width;
}

/** Words broken into lines no wider than `width`. */
export function wrap(text: string, width: number, size: number, bold: boolean, mono: boolean, family: string): string[] {
  const out: string[] = [];
  for (const para of text.split("\n")) {
    const words = para.split(/(\s+)/);
    let line = "";
    for (const w of words) {
      const next = line + w;
      if (line && measure(next.trimEnd(), size, bold, mono, family) > width) {
        out.push(line.trimEnd());
        line = w.trimStart();
        // A word longer than the line is cut where it must be.
        while (measure(line, size, bold, mono, family) > width && line.length > 1) {
          let cut = line.length - 1;
          while (cut > 1 && measure(line.slice(0, cut), size, bold, mono, family) > width) cut--;
          out.push(line.slice(0, cut));
          line = line.slice(cut);
        }
      } else line = next;
    }
    out.push(line.trimEnd());
  }
  return out;
}

export function linesOf(blocks: Block[], width: number, family: string, depth = 0): Line[] {
  const out: Line[] = [];
  const push = (text: string, o: Partial<Line> & { size?: number }) => {
    const size = o.size ?? Measure.Base;
    const ind = (o.indent ?? 0) + depth * 14;
    const rows = wrap(text, Math.max(20, width - ind), size, !!o.bold, !!o.mono, family);
    rows.forEach((r, i) => out.push({ text: r, size, bold: !!o.bold, italic: o.italic, mono: o.mono, muted: o.muted, indent: ind, gap: i === 0 ? (o.gap ?? 6) : 0 }));
  };
  const allBold = (kids: Inline[]) => kids.length > 0 && kids.every((k) => k.k === "b");
  for (const b of blocks) {
    switch (b.k) {
      case "h":
        push(plain(b.kids), { size: [0, 24, 20, 17, 15, 14, 13][b.level]!, bold: true, gap: 8 });
        break;
      case "p":
        push(plain(b.kids), { bold: allBold(b.kids) });
        break;
      case "hr":
        out.push({ text: "", size: Measure.Base, bold: false, indent: 0, gap: 8, rule: true });
        break;
      case "code":
        push(b.text, { mono: true, size: 12.5 });
        break;
      case "quote": {
        if (b.title) push(plain(b.title), { bold: true, indent: 10 });
        for (const l of linesOf(b.blocks, width - 10, family, depth)) out.push({ ...l, indent: l.indent + 10, muted: true });
        break;
      }
      case "ul":
      case "ol":
        b.items.forEach((it, i) => {
          const mark = it.task !== null ? (it.task ? "☑ " : "☐ ") : b.k === "ol" ? `${b.start + i}. ` : "• ";
          push(mark + plain(it.kids), { indent: it.depth * 16, gap: i === 0 ? 6 : 2, muted: it.task === true });
        });
        break;
    }
  }
  return out;
}

/** Lines set in `box`: `middle` centres them both ways (a shape's words),
 *  `vmiddle` only up and down (a device's). */
export function textSvg(
  lines: Line[],
  box: { x: number; y: number; w: number; h: number },
  middle: boolean,
  align: string | undefined,
  ink: string,
  muted: string,
  vmiddle = middle,
): string {
  const height = lines.reduce((a, l, i) => a + (i === 0 ? 0 : l.gap) + l.size * 1.4, 0);
  let y = box.y + (vmiddle ? Math.max(0, (box.h - height) / 2) : 0);
  const anchor = middle || align === "center" ? "middle" : align === "right" ? "end" : "start";
  const out: string[] = [];
  lines.forEach((l, i) => {
    y += (i === 0 ? 0 : l.gap) + l.size * 1.4;
    if (l.rule) {
      out.push(`<line x1="${box.x}" x2="${box.x + box.w}" y1="${y - l.size * 0.6}" y2="${y - l.size * 0.6}" stroke="${muted}" stroke-width="1"/>`);
      return;
    }
    const x = anchor === "middle" ? box.x + box.w / 2 : anchor === "end" ? box.x + box.w : box.x + l.indent;
    out.push(
      `<text x="${x.toFixed(1)}" y="${(y - l.size * 0.35).toFixed(1)}" font-size="${l.size}"${l.bold ? ' font-weight="600"' : ""}${l.italic ? ' font-style="italic"' : ""}${l.mono ? ' font-family="ui-monospace, monospace"' : ""} fill="${l.muted ? muted : ink}" text-anchor="${anchor}">${esc(l.text)}</text>`,
    );
  });
  return out.join("");
}
