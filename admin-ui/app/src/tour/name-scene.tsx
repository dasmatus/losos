/* The Paid by name step: a payment sent to the box's name lands in its
 * wallet. Same rules as the other scenes (overview-scene.tsx). */

import { formatNumber } from "@/lib/i18n";
import { useLocale, useT } from "@/lib/i18n-react";
import { paneById } from "@/screens/settings/panes";
import { BEAT, E, hitPulse, hold, mix, prog } from "./motion";
import { Heading, Panel, Pill, Section, W, type SceneProps, typed } from "./parts";

/** The wallet in the picture, in USDC. */
enum Balance {
  Before = 112.4,
  Paid = 25,
}

export function NameScene({ frame: f }: SceneProps) {
  const t = useT();
  const locale = useLocale();
  const usdc = (n: number): string => formatNumber(n, locale, { minimumFractionDigits: 2, maximumFractionDigits: 2 });

  // The name is typed into someone's wallet over the first beats, the
  // payment goes on beat 4, arrives on beat 6 and the balance counts up to
  // meet it; the end of the loop takes it all back.
  const name = "mattbox.boxes.losos.dasmat.us";
  const back = 1 - prog(f, 11 * BEAT, 11 * BEAT + 20, E.smooth);
  const sent = typed(f, BEAT, name, 2);
  const send = hitPulse(f - 4 * BEAT, 2, 5);
  const arrive = hold(f, 6 * BEAT, 11 * BEAT, 14);
  const rise = mix(8, 0, prog(f, 6 * BEAT, 6 * BEAT + 20, E.out));
  const count = prog(f, 6 * BEAT + 10, 7 * BEAT + 20, E.outSoft) * back;
  const balance = Balance.Before + Balance.Paid * count;

  return (
    <>
      <Heading folds>{t(paneById("network").labelKey)}</Heading>

      <Section y={36}>{t("tour.scene.theirWallet")}</Section>
      <Panel y={42} h={70} />
      <text x="16" y="62" fontSize="8.5" className="fill-muted">
        {t("tour.scene.payTo")}
      </text>
      <rect x="16.5" y="70.5" width={W - 120} height="26" rx="5" className="fill-surface stroke-line" />
      <text x="26" y="87.5" fontSize="9.5" className="fill-ink font-mono" opacity={back}>
        {sent}
      </text>
      <Pill cx={W - 50} cy={83.5} w={64} label={`${usdc(Balance.Paid)} USDC`} press={send} />

      <Section y={136}>{t("tour.scene.byName")}</Section>
      <Panel y={142} h={110} />
      <text x="16" y="164" fontSize="9.5" className="fill-ink font-mono">
        {name}
      </text>
      <text x={W - 16} y="164" fontSize="9" textAnchor="end" className="fill-muted">
        {t("tour.scene.balance")}
        <tspan dx="6" className="fill-ink font-mono">
          {usdc(balance)} USDC
        </tspan>
      </text>
      <line x1="16" y1="176.5" x2={W - 16} y2="176.5" className="stroke-hair" />
      <g opacity={arrive} transform={`translate(0 ${rise})`}>
        <rect x="8" y="186" width={W - 16} height="56" rx="6" className="fill-accent-wash" />
        <text x="18" y="208" fontSize="10" className="fill-ink">
          {t("tour.scene.received")}
        </text>
        <text x="18" y="223" fontSize="8.5" className="fill-muted">
          {t("tour.scene.toName", { name })}
        </text>
        <text x={W - 18} y="215" fontSize="12" textAnchor="end" className="fill-accent font-mono">
          +{usdc(Balance.Paid)} USDC
        </text>
      </g>
    </>
  );
}
