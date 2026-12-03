/* The chart figure for a sheet range.
 *
 * This is the same drawing grammar as the statistics charts and the number
 * widget's sparkline: inline SVG, geometry in attributes (never a style
 * attribute, which the admin CSP refuses), colours from the app's own
 * tokens, and a <title> per mark for a screen reader. The four types are the
 * MDX chart node's vocabulary, so a sheet chart and a document chart are
 * named the same way; unlike the MDX node, the data comes from this
 * workbook's cells and needs no external `src`.
 *
 * A single `animate-*` class on a keyed group replays the entrance when the
 * chart appears and whenever the cell values change. The app's global
 * prefers-reduced-motion rule switches all animation off, so no component
 * here needs a second media-query guard.
 */

import type { ReactNode } from "react";
import { useLocale, useT } from "@/lib/i18n-react";
import { fmt } from "@/widgets/format";
import type { ChartType } from "./types";

export interface Series {
  name: string;
  values: readonly number[];
}

const W = 320;
const H = 150;
const TOP = 10;
const BASE = H - 14;

/* Literal classes, like the Sheets cell palette: Tailwind sees these strings
 * and the CSP never has to allow an inline colour. */
const FILLS = ["fill-accent", "fill-ok", "fill-warn", "fill-crit", "fill-ink", "fill-faint"] as const;
const STROKES = ["stroke-accent", "stroke-ok", "stroke-warn", "stroke-crit", "stroke-ink", "stroke-faint"] as const;
export const CHART_TYPE_KEYS: Record<ChartType, "sheets.chartBar" | "sheets.chartLine" | "sheets.chartArea" | "sheets.chartPie"> = {
  bar: "sheets.chartBar",
  line: "sheets.chartLine",
  area: "sheets.chartArea",
  pie: "sheets.chartPie",
};

const round = (value: number) => Number.isFinite(value) ? value.toFixed(2) : "0";

function arc(cx: number, cy: number, r: number, from: number, to: number): string {
  const point = (angle: number): [number, number] => [cx + r * Math.cos(angle - Math.PI / 2), cy + r * Math.sin(angle - Math.PI / 2)];
  const [x0, y0] = point(from);
  const [x1, y1] = point(to);
  const large = to - from > Math.PI ? 1 : 0;
  return `M ${round(cx)} ${round(cy)} L ${round(x0)} ${round(y0)} A ${round(r)} ${round(r)} 0 ${large} 1 ${round(x1)} ${round(y1)} Z`;
}

export function SheetChart({
  type,
  labels,
  series,
  title,
  emptyLabel,
  className,
}: {
  type: ChartType;
  labels: readonly string[];
  series: readonly Series[];
  title: string;
  emptyLabel: string;
  className?: string;
}) {
  const t = useT();
  useLocale();
  const values = series.flatMap((s) => [...s.values]);
  const finite = values.filter(Number.isFinite);
  const empty = finite.length === 0 || finite.every((v) => v === 0);
  const lo = Math.min(0, ...finite);
  const hi = Math.max(0, ...finite);
  const span = hi - lo || 1;
  const y = (value: number) => BASE - ((value - lo) / span) * (BASE - TOP);
  const zero = y(0);
  const signature = `${type}|${labels.join("\u0001")}|${series.map((s) => `${s.name}\u0002${s.values.join(",")}`).join("\u0003")}`;
  const label = `${title === "" ? t("sheets.chart") : title} · ${t(CHART_TYPE_KEYS[type])}`;
  const slices: ReactNode[] = [];
  if (type === "pie") {
    const parts = series[0]?.values ?? [];
    const total = parts.reduce((sum, value) => sum + (Number.isFinite(value) && value > 0 ? value : 0), 0);
    const positive = parts.filter((value) => Number.isFinite(value) && value > 0).length;
    const radius = Math.min(W, H) / 2 - 10;
    let at = 0;
    for (let index = 0; index < parts.length; index++) {
      const value = Number.isFinite(parts[index]) && (parts[index] ?? 0) > 0 ? (parts[index] ?? 0) : 0;
      if (value === 0) continue;
      const title = <title>{`${series[0]?.name ?? ""} · ${labels[index] ?? ""}: ${fmt.number(value)}`}</title>;
      // A 360-degree arc has the same start and end point and would draw
      // nothing; a whole circle is the honest picture of a single slice.
      slices.push(positive === 1 ? (
        <circle key={index} cx={W / 2} cy={H / 2} r={radius} className={FILLS[index % FILLS.length]}>{title}</circle>
      ) : (
        <path key={index} d={arc(W / 2, H / 2, radius, (at / total) * Math.PI * 2, ((at + value) / total) * Math.PI * 2)} className={FILLS[index % FILLS.length]}>{title}</path>
      ));
      at += value;
    }
  }

  return (
    <svg
      viewBox={`0 0 ${W} ${H}`}
      role="img"
      aria-label={label}
      className={className ?? "block h-36 w-full"}
      data-chart={type}
      data-chart-signature={signature}
    >
      {empty ? (
        <text x={W / 2} y={H / 2} textAnchor="middle" className="fill-faint text-[10px]">{emptyLabel}</text>
      ) : (
        <g key={signature} className={type === "pie" ? "animate-pop" : "animate-rise"} data-chart-anim>
          {type === "bar" && (
            <>
              <line x1={0} y1={round(zero)} x2={W} y2={round(zero)} className="stroke-hair" />
              {labels.map((name, index) => {
                const group = W / labels.length;
                const width = Math.max(2, Math.min(16, (group * 0.7) / Math.max(1, series.length)));
                return (
                  <g key={index}>
                    <title>{name}</title>
                    {series.map((s, sIndex) => {
                      const value = s.values[index] ?? 0;
                      const top = y(Number.isFinite(value) ? value : 0);
                      const x = index * group + (group - series.length * width) / 2 + sIndex * width;
                      return (
                        <rect key={sIndex} x={round(x)} y={round(Math.min(top, zero))} width={round(width)} height={round(Math.max(1, Math.abs(top - zero)))} className={FILLS[sIndex % FILLS.length]}>
                          <title>{`${s.name} · ${name}: ${fmt.number(value)}`}</title>
                        </rect>
                      );
                    })}
                  </g>
                );
              })}
            </>
          )}
          {(type === "line" || type === "area") && (
            <>
              <line x1={0} y1={round(zero)} x2={W} y2={round(zero)} className="stroke-hair" />
              {series.map((s, sIndex) => {
                const points = s.values
                  .map((value, index) => `${round(labels.length === 1 ? W / 2 : (index / (labels.length - 1)) * W)},${round(y(Number.isFinite(value) ? value : 0))}`)
                  .join(" ");
                return (
                  <g key={sIndex}>
                    {type === "area" && labels.length > 1 && (
                      <polygon points={`0,${round(zero)} ${points} ${W},${round(zero)}`} className={`${FILLS[sIndex % FILLS.length]} opacity-25`} />
                    )}
                    <polyline
                      points={points}
                      fill="none"
                      strokeWidth={1.5}
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      vectorEffect="non-scaling-stroke"
                      className={STROKES[sIndex % STROKES.length]}
                    />
                    {s.values.map((value, index) => (
                      <circle key={index} cx={round(labels.length === 1 ? W / 2 : (index / (labels.length - 1)) * W)} cy={round(y(Number.isFinite(value) ? value : 0))} r={2} className={FILLS[sIndex % FILLS.length]}>
                        <title>{`${s.name} · ${labels[index] ?? ""}: ${fmt.number(value)}`}</title>
                      </circle>
                    ))}
                  </g>
                );
              })}
            </>
          )}
          {type === "pie" && slices}
        </g>
      )}
    </svg>
  );
}
