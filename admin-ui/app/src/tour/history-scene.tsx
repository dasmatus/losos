/* The History step: at three in the morning an update lands as a change on
 * top of the list. Same rules as the other scenes (overview-scene.tsx). */

import * as React from "react";
import { INTL_TAG } from "@/lib/i18n";
import { useLocale, useT } from "@/lib/i18n-react";
import { ArrowDown } from "@keyline-icons/react";
import { Glyph } from "./glyph";
import { BEAT, E, hold, prog } from "./motion";
import { Heading, Panel, Section, W, type SceneProps } from "./parts";

interface Change {
  subject: string;
  at: number;
  sha: string;
}

/** Where the list of changes sits, in content units. */
enum List {
  Top = 129,
  Row = 34,
}

function changes(): readonly Change[] {
  return [
    { subject: "Change hostName, cluster.enable", at: Date.UTC(2026, 9, 13, 21, 40), sha: "b41f07c2" },
    { subject: "Change shareCompute", at: Date.UTC(2026, 9, 12, 18, 2), sha: "9e2a51d0" },
    { subject: "Update to dasmatus/losos channel/daily", at: Date.UTC(2026, 9, 12, 3, 0), sha: "a088a5cb" },
  ];
}

export function HistoryScene({ frame: f }: SceneProps) {
  const t = useT();
  const locale = useLocale();
  const when = React.useMemo(
    () =>
      new Intl.DateTimeFormat(INTL_TAG[locale], {
        day: "numeric",
        month: "short",
        year: "numeric",
        hour: "2-digit",
        minute: "2-digit",
        timeZone: "UTC",
      }),
    [locale],
  );

  // The clock ticks to 03:00 on beat 1.5; the update lands as a new change
  // on top, arriving in the accent and settling to plain over a beat.
  const clockFade = 1 - hold(f, 9 * BEAT + 26, 10 * BEAT + 26, 14);
  const clock = f < 20 ? "02:58" : f < 42 ? "02:59" : f < 10 * BEAT + 26 ? "03:00" : "02:58";
  const open = prog(f, 44, 84, E.glide) * (1 - prog(f, 9 * BEAT + 26, 11 * BEAT, E.glide));
  const arrive = prog(f, 54, 80, E.smooth) * (1 - prog(f, 9 * BEAT + 16, 9 * BEAT + 34, E.smooth));
  const wash = 1 - prog(f, 4 * BEAT, 5 * BEAT + 10, E.smooth);

  const top = List.Top;
  const older = changes();
  const update: Change = { subject: "Update to dasmatus/losos channel/daily", at: Date.UTC(2026, 9, 14, 3, 0), sha: "4c7e19ab" };
  const row = (change: Change, y: number, key: string, opacity = 1) => (
    <g key={key} opacity={opacity}>
      <text x="16" y={y + 15} fontSize="10" className="fill-ink">
        {change.subject}
      </text>
      <text x="16" y={y + 27} fontSize="8.5" className="fill-muted">
        {when.format(change.at)}
      </text>
      <text x={W - 16} y={y + 21} fontSize="9" textAnchor="end" className="fill-muted font-mono">
        {change.sha}
      </text>
    </g>
  );

  return (
    <>
      <Heading folds>{t("settings.panes.history.label")}</Heading>
      <Section y={36}>{t("history.update.title")}</Section>
      <Panel y={42} h={63} />
      <text x="16" y="61" fontSize="10" className="fill-ink">
        {t("history.update.channel")}
      </text>
      <rect x={W - 92.5} y="48.5" width="76" height="18" rx="5" className="fill-surface stroke-line" />
      <text x={W - 86} y="61" fontSize="9" className="fill-ink">
        {t("history.update.channel.daily")}
      </text>
      <g className="text-ink">
        <Glyph icon={ArrowDown} x={W - 29} y={53.5} size={8.5} />
      </g>
      <line x1="1" y1="73.5" x2={W - 1} y2="73.5" className="stroke-hair" />
      <text x="16" y="93" fontSize="10" className="fill-ink">
        {t("panes.about.updates")}
      </text>
      <text x={W - 16} y="93" fontSize="9" textAnchor="end" className="fill-muted font-mono">
        {t("panes.about.everyNightAt", { time: "03:00" })}
      </text>

      <Section y={122}>{t("history.commits.title")}</Section>
      <text x={W - 20} y="122" fontSize="10" textAnchor="end" className="fill-ink font-mono" opacity={clockFade}>
        {clock}
      </text>
      <rect x="0.5" y={top - 1.5} width={W - 1} height={older.length * List.Row + List.Row * open + 4} rx="8" className="fill-surface stroke-line" />
      <rect x="1" y={top - 1} width={W - 2} height={List.Row} rx="7.5" className="fill-accent-wash" opacity={arrive * wash} />
      {row(update, top, "new", arrive)}
      {older.map((change, i) => {
        const y = top + (i + open) * List.Row;
        return (
          <g key={change.sha}>
            <line x1="1" y1={y + 0.5} x2={W - 1} y2={y + 0.5} className="stroke-hair" opacity={i === 0 ? open : 1} />
            {row(change, y, change.sha)}
          </g>
        );
      })}
    </>
  );
}
