/* The About step: the row that opens the tour, and the tour opening out of
 * it. Same rules as the other scenes (overview-scene.tsx). */

import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { useSvgId } from "./glyph";
import { BEAT, E, clamp, hitPulse, hold, lmix, mix, prog } from "./motion";
import { Heading, Section, W, type SceneProps } from "./parts";

export function AboutScene({ frame: f }: SceneProps) {
  const t = useT();
  const steps = React.useContext(TourLength);
  const logo = logoFor();

  // The Tour row is picked out on beat 1, pressed on beat 2, and the tour
  // grows out of it, holds for two bars' worth of beats, and folds back.
  const ring = hold(f, BEAT - 10, 7 * BEAT + 4, 14, E.ui);
  const press = hitPulse(f - 2 * BEAT, 2, 5);
  const grow = prog(f, 2 * BEAT + 4, 3 * BEAT + 14, E.inOut) * (1 - prog(f, 6 * BEAT - 6, 7 * BEAT - 2, E.inOut));
  // Its content shows whenever it is big enough to read, cut to its edge, as
  // in the Overview's Files window: no frame is an empty box.
  const inside = clamp((grow - 0.4) / 0.3, 0, 1);
  const clip = useSvgId("tour-again");

  const rows: { title: string; value: string; kind?: "link" | "mono" | "badge" }[] = [
    { title: t("panes.about.called"), value: "mattbox", kind: "mono" },
    { title: t("panes.about.reachedAt"), value: "http://mattbox.local", kind: "mono" },
    { title: t("panes.about.storage"), value: t("panes.about.storageLocal"), kind: "badge" },
  ];
  const tourY = 186;
  const from = { x: 4, y: tourY + 4, w: W - 8, h: 26 };
  const to = { x: 70, y: 28, w: W - 140, h: 232 };
  const box = {
    x: mix(from.x, to.x, grow),
    y: mix(from.y, to.y, grow),
    w: mix(from.w, to.w, grow),
    h: lmix(from.h, to.h, grow),
  };

  return (
    <>
      <Heading folds>{t("settings.panes.about.label")}</Heading>
      <Section y={36}>{t("panes.about.thisBox")}</Section>
      <rect x="0.5" y="42.5" width={W - 1} height={rows.length * 34} rx="8" className="fill-surface stroke-line" />
      {rows.map((row, i) => {
        const y = 43 + i * 34;
        return (
          <g key={row.title}>
            {i > 0 && <line x1="16" y1={y + 0.5} x2={W - 16} y2={y + 0.5} className="stroke-hair" />}
            <text x="16" y={y + 20.5} fontSize="10" className="fill-ink">
              {row.title}
            </text>
            {row.kind === "badge" && (
              <rect x={W - 26 - row.value.length * 5.3} y={y + 8} width={row.value.length * 5.3 + 18} height="18" rx="9" className="fill-accent-wash" />
            )}
            <text
              x={row.kind === "badge" ? W - 17 - 0 : W - 16}
              y={y + 20.5}
              fontSize="9.5"
              textAnchor="end"
              className={row.kind === "badge" ? "fill-accent" : "fill-ink font-mono"}
            >
              {row.value}
            </text>
          </g>
        );
      })}

      <Section y={tourY - 6}>{t("panes.about.tour")}</Section>
      <g transform={`translate(${W / 2} ${tourY + 17}) scale(${1 - 0.012 * press}) translate(${-W / 2} ${-(tourY + 17)})`}>
        <rect x="0.5" y={tourY + 0.5} width={W - 1} height="34" rx="8" className="fill-surface stroke-line" />
        <text x="16" y={tourY + 21} fontSize="10" className="fill-ink">
          {t("panes.about.tour")}
        </text>
        <text x={W - 16} y={tourY + 21} fontSize="9.5" textAnchor="end" className="fill-accent font-mono">
          {t("panes.about.tourLink")}
        </text>
      </g>
      <rect
        x="4.5"
        y={tourY + 4.5}
        width={W - 9}
        height="25"
        rx="6"
        fill="none"
        strokeWidth="1.5"
        className="stroke-accent"
        opacity={ring * (1 - grow)}
      />

      {/* The tour itself, opening out of the row: this very dialog, small. */}
      {grow > 0.001 && (
        <g data-part="tour-window">
          <defs>
            <clipPath id={clip}>
              <rect x={box.x} y={box.y} width={box.w} height={box.h} rx="8" />
            </clipPath>
          </defs>
          <rect x="-166" y="-30" width="640" height="360" className="fill-black" opacity={0.4 * grow} />
          {/* Its fill comes up over the first frames of the growth, so the row
              under it fades out instead of vanishing in one frame. */}
          <rect
            x={box.x + 0.5}
            y={box.y + 0.5}
            width={Math.max(0, box.w - 1)}
            height={Math.max(0, box.h - 1)}
            rx="8"
            className="fill-surface stroke-line"
            fillOpacity={clamp(grow * 3, 0, 1)}
          />
          <g opacity={inside} clipPath={`url(#${clip})`}>
            <rect x={to.x + 10.5} y={to.y + 10.5} width={to.w - 21} height="118" rx="5" className="fill-sunk stroke-line" />
            <image href={logo.url} x={to.x + to.w / 2 - 22} y={to.y + 47} width="44" height="44" />
            <text x={to.x + 12} y={to.y + 148} fontSize="8.5" className="fill-faint font-mono">
              {t("tour.count", { n: "1", total: String(steps) })}
            </text>
            <text x={to.x + 12} y={to.y + 164} fontSize="11" fontWeight="600" className="fill-ink">
              {t("tour.overview.title")}
            </text>
            <line x1={to.x + 1} y1={to.y + 186.5} x2={to.x + to.w - 1} y2={to.y + 186.5} className="stroke-hair" />
            {Array.from({ length: steps }, (_, i) => (
              <circle key={i} cx={to.x + 16 + i * 9} cy={to.y + 209} r="2.6" className={i === 0 ? "fill-accent" : "fill-line"} />
            ))}
            <rect x={to.x + to.w - 66} y={to.y + 198} width="54" height="22" rx="5" className="fill-accent" />
            <text x={to.x + to.w - 39} y={to.y + 212.5} fontSize="9" textAnchor="middle" className="fill-surface">
              {t("tour.next")}
            </text>
          </g>
        </g>
      )}
    </>
  );
}

/** How many steps the tour on screen has, for the About scene's picture of the tour itself. */
export const TourLength = React.createContext(14);
