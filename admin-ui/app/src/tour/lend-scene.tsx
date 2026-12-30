/* The Market step: four boxes lend memory until an AI model fits, it runs,
 * and this box is paid by the token. Same rules as the other scenes
 * (overview-scene.tsx). */

import { formatNumber } from "@/lib/i18n";
import { useLocale, useT } from "@/lib/i18n-react";
import { paneById } from "@/screens/settings/panes";
import { Hatch, useSvgId } from "./glyph";
import { BEAT, E, clamp, hold, prog } from "./motion";
import { Heading, Panel, Section, Switch, W, type SceneProps } from "./parts";

/** The model in the picture: the memory it needs and what each of its boxes lends, in GiB. */
enum Model {
  Needs = 45,
  Lent = 60,
  Boxes = 4,
}

export function LendScene({ frame: f }: SceneProps) {
  const t = useT();
  const locale = useLocale();
  const dollars = (n: number, digits: number): string =>
    formatNumber(n, locale, { style: "currency", currency: "USD", minimumFractionDigits: digits, maximumFractionDigits: digits });
  const hatch = useSvgId("tour-hatch");

  // The boxes lend a half-beat apart from beat 1, this one first, and the
  // bar fills with each; once the model fits it runs, and what this box is
  // paid counts up until the end of the loop puts everything back.
  const back = 1 - prog(f, 11 * BEAT, 11 * BEAT + 20, E.smooth);
  const lit = (i: number) => prog(f, BEAT + i * 15, BEAT + i * 15 + 12, E.ui) * back;
  const lent = [0, 1, 2, 3].reduce((sum, i) => sum + lit(i), 0) / Model.Boxes;
  const running = hold(f, 3 * BEAT, 11 * BEAT, 14, E.ui);
  const paid = 4.21 + clamp((f - 3 * BEAT) / (8 * BEAT)) * 0.0371 * back;
  const gib = (count: number) => t("panes.market.ai.gib", { count: Math.round(count) });
  const bar = { x: 16, y: 222, w: 190, h: 5 };

  const rows = [
    { title: t("panes.market.lend.amount"), value: "16" },
    { title: t("panes.market.lend.serving"), value: "Llama 3.3 70B", opacity: running },
    { title: t("panes.market.lend.paid"), value: dollars(paid, 4), strong: true },
  ];

  return (
    <>
      <defs>
        <Hatch id={hatch} />
      </defs>
      <Heading folds>{t(paneById("market").labelKey)}</Heading>

      <Section y={36}>{t("panes.market.lend.title")}</Section>
      <Panel y={42} h={117} />
      <text x="16" y="60.5" fontSize="10" className="fill-ink">
        {t("panes.market.lend.switch")}
      </text>
      <Switch y={49} />
      {rows.map((row, i) => (
        <g key={row.title}>
          <line x1="1" y1={71.5 + i * 29} x2={W - 1} y2={71.5 + i * 29} className="stroke-hair" />
          <text x="16" y={89.5 + i * 29} fontSize="10" className="fill-ink">
            {row.title}
          </text>
          <text x={W - 16} y={89.5 + i * 29} fontSize={row.strong ? 11 : 9.5} fontWeight={row.strong ? 600 : 400} textAnchor="end" className={row.strong ? "fill-accent font-mono" : "fill-ink font-mono"} opacity={row.opacity ?? 1}>
            {row.value}
          </text>
        </g>
      ))}

      <Section y={178}>{t("panes.market.ai.title")}</Section>
      <Panel y={184} h={58} />
      <text x="16" y="201" fontSize="10" fontWeight="500" className="fill-ink">
        Llama 3.3 70B
      </text>
      <text x="16" y="213.5" fontSize="8.5" className="fill-ink">
        {t("panes.market.ai.price", { in: dollars(0.6, 2), out: dollars(0.9, 2) })}
      </text>
      <State label={t("panes.market.ai.state.short")} opacity={1 - running} running={false} />
      <State label={t("panes.market.ai.state.ready", { count: Model.Boxes })} opacity={running} running />
      <rect x={bar.x} y={bar.y} width={bar.w} height={bar.h} rx="2.5" className="fill-sunk" />
      <rect x={bar.x} y={bar.y} width={bar.w * clamp((lent * Model.Lent) / Model.Needs)} height={bar.h} rx="2.5" className="fill-accent" />
      <text x={bar.x + bar.w + 10} y={bar.y + 5.5} fontSize="8.5" className="fill-ink">
        {t("panes.market.ai.memory", { need: gib(Model.Needs), lent: gib(lent * Model.Lent) })}
      </text>

      {/* The boxes that hold it, this one first. */}
      {["mattbox", "evabox", "tomasbox", "lucibox"].map((name, i) => {
        const x = i * 116;
        return (
          <g key={name}>
            <rect x={x + 0.5} y="254.5" width="111" height="24" rx="6" className="fill-surface stroke-line" />
            <rect x={x + 1} y="255" width="110" height="23" rx="5.5" fill={`url(#${hatch})`} opacity={lit(i) * 0.9} />
            <text x={x + 56} y="270" fontSize="9" textAnchor="middle" className={lit(i) > 0.5 ? "fill-surface" : "fill-ink"}>
              {name}
            </text>
          </g>
        );
      })}
    </>
  );
}

/** How the model stands, as the badge at the end of its row. */
function State({ label, opacity, running }: { label: string; opacity: number; running: boolean }) {
  const w = label.length * 4.6 + 18;
  return (
    <g opacity={opacity}>
      <rect x={W - 16 - w} y="191" width={w} height="16" rx="8" className={running ? "fill-ok" : "fill-sunk"} fillOpacity={running ? 0.14 : 1} />
      <text x={W - 16 - w / 2} y="202" fontSize="8.5" textAnchor="middle" className={running ? "fill-ok" : "fill-ink"}>
        {label}
      </text>
    </g>
  );
}
