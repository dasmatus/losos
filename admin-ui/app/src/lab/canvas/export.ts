/* The diagram as a picture: an SVG file that stands on its own (colours
 * resolved from the theme, words set as SVG text, no foreignObject, so any
 * viewer and any vector editor draws it), and a PNG drawn from that SVG at
 * twice its size. What is on the page and what is in the file come from the
 * same core snapshot and the same shapes (shapes.ts). */

import type { ArrowEdge, CardNode } from "../core";
import type { DiagramStore } from "../store";
import { t } from "@/lib/i18n";
import { deviceOf } from "../devices";
import { arrowBox } from "./arrow-box";
import { colorValue } from "./colors";
import { machineOf } from "./machines";
import { esc, type Line, linesOf, Measure, resolver, textSvg, wrap } from "./export-text";
import { parse } from "./markdown";
import { centred, dash, head, outline, textBox } from "./shapes";

/** The diagram, as an SVG document. Measured and drawn in the system's face:
 *  a picture cannot load the web UI's own font. */
export function exportSvg(s: DiagramStore): string {
  const { nodes, edges } = s.snap;
  const r = resolver();
  const family = getComputedStyle(document.body).fontFamily.replace(/^"?Slop Sans"?,\s*/, "") || "system-ui, sans-serif";
  const ink = r("var(--ink)");
  const muted = r("var(--muted)");
  const surface = r("var(--surface)");
  const ground = r("var(--ground)");
  const line = r("var(--line)");
  const accent = r("var(--accent)");
  const drawn = [...nodes.map((n) => (n.type === "group" && n.label ? { ...n, y: n.y - 30, height: n.height + 30 } : n)), ...edges.map(arrowBox)];
  const minX = Math.floor(Math.min(...drawn.map((d) => d.x))) - Measure.Pad;
  const minY = Math.floor(Math.min(...drawn.map((d) => d.y))) - Measure.Pad;
  const maxX = Math.max(...drawn.map((d) => d.x + d.width)) + Measure.Pad;
  const maxY = Math.max(...drawn.map((d) => d.y + d.height)) + Measure.Pad;
  const W = Math.ceil(maxX - minX);
  const H = Math.ceil(maxY - minY);
  const colorOf = (c: string | undefined) => {
    const v = colorValue(c);
    return v ? r(v) : undefined;
  };
  const parts: string[] = [];
  parts.push(
    `<svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="${minX} ${minY} ${W} ${H}" font-family="${esc(family)}">`,
    `<title>${esc(s.core.export().name)}</title>`,
    `<rect x="${minX}" y="${minY}" width="${W}" height="${H}" fill="${ground}"/>`,
  );
  for (const n of nodes.filter((x) => x.type === "group")) {
    const c = colorOf(n.color) ?? line;
    parts.push(
      `<rect x="${n.x}" y="${n.y}" width="${n.width}" height="${n.height}" rx="12" fill="${c}" fill-opacity="0.07" stroke="${c}" stroke-width="2"/>`,
    );
    if (n.label) parts.push(`<text x="${n.x + 4}" y="${n.y - 10}" font-size="16" font-weight="600" fill="${ink}">${esc(n.label)}</text>`);
  }
  for (const e of edges) parts.push(edgeSvg(e, colorOf, { ink, muted, ground, line }));
  nodes
    .filter((x) => x.type !== "group")
    .forEach((n, i) => parts.push(cardSvg(n, i, s, colorOf, family, { ink, muted, surface, line, accent })));
  parts.push("</svg>");
  return parts.join("\n");
}

function edgeSvg(
  e: ArrowEdge,
  colorOf: (c: string | undefined) => string | undefined,
  p: { ink: string; muted: string; ground: string; line: string },
): string {
  const c = colorOf(e.color) ?? p.muted;
  const d = dash(e.styleAttributes?.["path"]);
  const out = [`<path d="${e.path}" fill="none" stroke="${c}" stroke-width="2.5" stroke-linecap="round"${d ? ` stroke-dasharray="${d}"` : ""}/>`];
  for (const h of e.heads) {
    const hd = head(e.styleAttributes?.["arrow"]);
    out.push(
      `<path d="${hd.d}" transform="translate(${h.x} ${h.y}) rotate(${h.angle})" fill="${hd.fill ? c : p.ground}" stroke="${c}" stroke-width="2" stroke-linejoin="round"/>`,
    );
  }
  const words = e.label;
  if (words) {
    out.push(
      `<text x="${e.labelAt[0]}" y="${e.labelAt[1]}" font-size="13" fill="${p.ink}" text-anchor="middle" dominant-baseline="middle" stroke="${p.ground}" stroke-width="5" paint-order="stroke" stroke-linejoin="round">${esc(words)}</text>`,
    );
  }
  return out.join("");
}

function cardSvg(
  n: CardNode,
  i: number,
  s: DiagramStore,
  colorOf: (c: string | undefined) => string | undefined,
  family: string,
  p: { ink: string; muted: string; surface: string; line: string; accent: string },
): string {
  const shape = n.type === "text" ? n.styleAttributes?.["shape"] : undefined;
  const o = outline(shape, n.width, n.height);
  const c = colorOf(n.color);
  const border = n.styleAttributes?.["border"];
  const stroke = border === "invisible" ? "none" : (c ?? p.line);
  const dashAttr = border === "dashed" ? ' stroke-dasharray="8 6"' : border === "dotted" ? ' stroke-dasharray="1.5 5" stroke-linecap="round"' : "";
  const out = [`<g transform="translate(${n.x} ${n.y})">`];
  out.push(`<path d="${o.d}" fill="${p.surface}" stroke="${stroke}" stroke-width="2"${dashAttr}/>`);
  if (c) out.push(`<path d="${o.d}" fill="${c}" fill-opacity="0.1"/>`);
  if (o.inner) out.push(`<path d="${o.inner}" fill="none" stroke="${stroke}" stroke-width="2"/>`);
  const tb = textBox(shape, n.width, n.height);
  const inner = { x: tb.x + (shape ? 0 : 14), y: tb.y + (shape ? 0 : 10), w: tb.w - (shape ? 0 : 28), h: tb.h - (shape ? 0 : 20) };
  const clip = `dg-clip-${i}`;
  out.push(`<clipPath id="${clip}"><rect x="${tb.x}" y="${tb.y}" width="${tb.w}" height="${tb.h}"/></clipPath><g clip-path="url(#${clip})">`);
  const line = (text: string, o2: Partial<Line> = {}): Line => ({ text, size: Measure.Base, bold: false, indent: 0, gap: 4, ...o2 });
  const machine = machineOf(n.losos);
  const device = deviceOf(n.losos);
  if (device) {
    const icon = document.querySelector(`[data-node="${CSS.escape(n.id)}"] .dg-device-icon svg`);
    const size = 22;
    if (icon) out.push(`<svg x="14" y="${(n.height - size) / 2}" width="${size}" height="${size}" viewBox="${icon.getAttribute("viewBox") ?? "0 0 24 24"}" fill="none" stroke="${p.ink}">${icon.innerHTML}</svg>`);
    const name = (n.text ?? "").replace(/[*_#`]/g, "").split("\n")[0] ?? "";
    const box = { x: 26 + size, y: 0, w: n.width - 38 - size, h: n.height };
    out.push(textSvg([line(name, { bold: true }), line(t(device.name), { muted: true, size: 12 })].filter((l) => l.text), box, false, undefined, p.ink, p.muted, true));
  } else if (machine) {
    const info = s.machines.state === "ready" && machine.order ? s.machines.machines.find((m) => m.order === machine.order) : undefined;
    const ls = [line(info?.name ?? machine.name ?? "", { bold: true }), line(info?.imageName ?? machine.image ?? "", { muted: true, size: 12 })];
    if (info) ls.push(line(info.replicas.map((x) => `${x.name}: ${x.status}`).join(", "), { size: 12 }));
    out.push(textSvg(ls.filter((l) => l.text), inner, false, undefined, p.ink, p.muted));
  } else if (n.type === "link") {
    out.push(textSvg([line(hostOf(n.url ?? ""), { bold: true }), ...wrap(n.url ?? "", inner.w, 12, false, false, family).map((t) => line(t, { size: 12, muted: true, gap: 0 }))], inner, false, undefined, p.ink, p.muted));
  } else if (n.type === "file") {
    const f = n.file ?? "";
    out.push(textSvg([line(f.slice(f.lastIndexOf("/") + 1), { bold: true }), line(f, { size: 12, muted: true })], inner, false, undefined, p.ink, p.muted));
  } else {
    const align = n.styleAttributes?.["textAlign"];
    out.push(textSvg(linesOf(parse(n.text ?? ""), inner.w, family), inner, centred(shape), align, p.ink, p.muted));
  }
  out.push("</g></g>");
  return out.join("");
}

function hostOf(url: string): string {
  try {
    return new URL(url).host || url;
  } catch {
    return url;
  }
}

/** The SVG drawn twice its size into a PNG; null where the browser cannot. */
export async function exportPng(svg: string): Promise<Blob | null> {
  const m = /width="(\d+)" height="(\d+)"/.exec(svg);
  if (!m) return null;
  const scale = 2;
  const w = Number(m[1]) * scale;
  const h = Number(m[2]) * scale;
  if (w * h > 16384 * 16384 || w > 32767 || h > 32767) return null;
  const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
  try {
    const img = new Image();
    img.decoding = "async";
    img.src = url;
    await img.decode();
    const c = document.createElement("canvas");
    c.width = w;
    c.height = h;
    const g = c.getContext("2d");
    if (!g) return null;
    g.drawImage(img, 0, 0, w, h);
    return await new Promise<Blob | null>((ok) => c.toBlob((b) => ok(b), "image/png"));
  } catch {
    return null;
  } finally {
    URL.revokeObjectURL(url);
  }
}
