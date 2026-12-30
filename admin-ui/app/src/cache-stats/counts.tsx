/* A titled group of counts: one bar split between them, then a row each. */
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Group, PaneSection, Row, RowValue } from "@/screens/settings/rows";
import { SplitBar } from "@/statistics/split-bar";
import { DASH, fmt } from "@/widgets/format";
import type { Count, Totals } from "./totals";

export enum Tone {
  Good = "good",
  Plain = "plain",
  Pale = "pale",
  Warn = "warn",
  Bad = "bad",
}

const fills: Record<Tone, string> = {
  [Tone.Good]: "fill-ok",
  [Tone.Plain]: "fill-accent",
  [Tone.Pale]: "fill-accent/45",
  [Tone.Warn]: "fill-warn",
  [Tone.Bad]: "fill-crit",
};

const dots: Record<Tone, string> = {
  [Tone.Good]: "bg-ok",
  [Tone.Plain]: "bg-accent",
  [Tone.Pale]: "bg-accent/45",
  [Tone.Warn]: "bg-warn",
  [Tone.Bad]: "bg-crit",
};

export interface CountRow {
  label: MessageKey;
  counts: readonly Count[];
  tone: Tone;
}

export function Counts({
  title,
  rows,
  totals,
}: {
  title: MessageKey;
  rows: readonly CountRow[];
  totals: Totals | null;
}) {
  const t = useT();
  const valued = rows.map((row) => ({
    ...row,
    value: row.counts.reduce((sum, name) => sum + (totals?.counts[name] ?? 0), 0),
  }));
  const all = valued.reduce((sum, row) => sum + row.value, 0);
  return (
    <PaneSection title={t(title)} className="mb-0 [&>h2]:text-ink">
      <Group>
        <Row>
          <div className="w-full py-1.5">
            <SplitBar parts={valued.map((row) => ({ key: row.label, value: row.value, fill: fills[row.tone] }))} />
          </div>
        </Row>
        {valued.map((row) => (
          <Row key={row.label}>
            <span className="flex min-w-0 flex-1 items-center gap-2.5 text-sm">
              <span className={cn("size-2 shrink-0 rounded-full", dots[row.tone])} aria-hidden="true" />
              {t(row.label)}
            </span>
            <RowValue className="text-ink">
              {totals === null ? DASH : fmt.number(row.value)}
              {all > 0 && <span className="ml-3 inline-block w-12 text-right">{fmt.percent(row.value / all)}</span>}
            </RowValue>
          </Row>
        ))}
      </Group>
    </PaneSection>
  );
}
