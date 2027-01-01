/* The Office step: one document, two people typing in it at once. Same
 * rules as the other scenes (overview-scene.tsx). */

import { useT } from "@/lib/i18n-react";
import { FileText } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { BEAT, clamp, fd, hold } from "./motion";
import { Face, Panel, W, type SceneProps, typed } from "./parts";

export function TogetherScene({ frame: f }: SceneProps) {
  const t = useT();

  const mine = t("tour.scene.typedMine");
  const hers = t("tour.scene.typedHers");
  // Both type from beat 1; at the end of the loop both lines are taken back.
  const back = (text: string, at: number) => clamp(text.length - fd((f - at) / 2), 0, text.length);
  const mineNow = f < 10 * BEAT ? typed(f, BEAT, mine, 5) : mine.slice(0, back(mine, 10 * BEAT));
  const hersNow = f < 10 * BEAT ? typed(f, BEAT + 20, hers, 4) : hers.slice(0, back(hers, 10 * BEAT + 10));
  const blink = fd(f / 16) % 2 === 0;
  const flag = hold(f, BEAT + 10, 10 * BEAT + 30, 14);

  const page = { x: 60, y: 58, w: 340, h: 168 };
  const left = page.x + 28;
  const bars: { y: number; w: number }[] = [
    { y: 92, w: 250 },
    { y: 106, w: 210 },
    { y: 156, w: 236 },
    { y: 170, w: 190 },
  ];
  const mineY = 134;
  const hersY = 198;

  return (
    <>
      <g className="text-accent">
        <Glyph icon={FileText} x={0} y={2} size={14} />
      </g>
      <text x="20" y="14" fontSize="14" fontWeight="600" className="fill-ink">
        {t("tour.scene.docName")}
      </text>
      <Face cx={W - 34} cy={9} r={8} initial="M" />
      <Face cx={W - 14} cy={9} r={8} initial="E" tone="warn" />

      <Panel y={28} h={210} sunk />
      <rect x={page.x + 0.5} y={page.y + 0.5} width={page.w - 1} height={page.h - 1} rx="3" className="fill-surface stroke-line" />
      <text x={left} y="80" fontSize="11" fontWeight="600" className="fill-ink">
        {t("tour.scene.docHeading")}
      </text>
      {bars.map((bar) => (
        <rect key={bar.y} x={left} y={bar.y} width={bar.w} height="5" rx="2.5" className="fill-sunk" />
      ))}

      {/* Matus and Eva, each with a caret in their colour; her name rides
          at the start of her line. The carets are text, so they sit where
          the letters end in any language. */}
      <text x={left} y={mineY} fontSize="9.5" className="fill-ink">
        {mineNow}
        <tspan className="fill-accent" opacity={blink ? 1 : 0}>
          |
        </tspan>
      </text>
      <g opacity={flag}>
        <rect x={left - 2} y={hersY - 23} width="24" height="12" rx="3" className="fill-warn" />
        <text x={left + 2} y={hersY - 14.2} fontSize="8" className="fill-surface">
          Eva
        </text>
      </g>
      <text x={left} y={hersY} fontSize="9.5" className="fill-ink">
        {hersNow}
        <tspan className="fill-warn">|</tspan>
      </text>

    </>
  );
}
