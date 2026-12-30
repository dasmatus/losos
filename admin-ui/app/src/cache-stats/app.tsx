/* The binary cache's page: what Nix asked the proxy since it began to count. */
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Card } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { useT } from "@/lib/i18n-react";
import { useLogo } from "@/lib/logo";
import { Group, PaneSection } from "@/screens/settings/rows";
import { MinuteChart } from "@/statistics/chart";
import { DASH, fmt } from "@/widgets/format";
import { Counts, type CountRow, Tone } from "./counts";
import { Count, shareFound } from "./totals";
import { useTotals } from "./use-totals";

const lookups: readonly CountRow[] = [
  { label: "cacheStats.hit", counts: [Count.Hit], tone: Tone.Good },
  { label: "cacheStats.upstream", counts: [Count.Upstream], tone: Tone.Pale },
  { label: "cacheStats.missing", counts: [Count.Miss], tone: Tone.Warn },
  { label: "cacheStats.error", counts: [Count.Error], tone: Tone.Bad },
];

const downloads: readonly CountRow[] = [
  { label: "cacheStats.served", counts: [Count.Served], tone: Tone.Good },
  { label: "cacheStats.missing", counts: [Count.NoDownload], tone: Tone.Warn },
  { label: "cacheStats.error", counts: [Count.FailedDownload], tone: Tone.Bad },
];

const registry: readonly CountRow[] = [
  { label: "cacheStats.answered", counts: [Count.Answered], tone: Tone.Good },
  { label: "cacheStats.failed", counts: [Count.Failed], tone: Tone.Bad },
  { label: "cacheStats.refused", counts: [Count.Refused], tone: Tone.Warn },
];

const mix: readonly CountRow[] = [
  { label: "cacheStats.lookups", counts: [Count.Hit, Count.Upstream, Count.Miss, Count.Error], tone: Tone.Plain },
  { label: "cacheStats.downloads", counts: [Count.Served, Count.NoDownload, Count.FailedDownload], tone: Tone.Good },
  { label: "cacheStats.info", counts: [Count.Info], tone: Tone.Pale },
  { label: "cacheStats.other", counts: [Count.Other], tone: Tone.Warn },
];

function Figure({ label, value }: { label: string; value: string }) {
  return (
    <Card className="flex flex-col gap-1 px-4 py-3.5">
      <span className="text-[13px]">{label}</span>
      <span className="numeric text-[24px] leading-tight font-semibold tracking-tight">{value}</span>
    </Card>
  );
}

export function CacheStats() {
  const t = useT();
  const logo = useLogo();
  const { totals, silent } = useTotals();
  const share = totals === null ? null : shareFound(totals);
  const count = (name: Count) => (totals === null ? DASH : fmt.number(totals.counts[name]));

  return (
    <main className="mx-auto flex w-full max-w-5xl flex-col gap-6 px-4 py-8 sm:px-6">
      <header className="flex items-center gap-3.5">
        <img src={logo.url} alt="" className="h-11 w-auto" />
        <div className="min-w-0">
          <h1 className="text-[22px] leading-tight font-semibold tracking-tight">{t("cacheStats.title")}</h1>
          <code className="block text-[13px] [overflow-wrap:anywhere]">{totals?.repository}</code>
          {totals?.since && <p className="text-[13px]">{t("cacheStats.since", { time: `${fmt.date(totals.since)}, ${fmt.time(totals.since)}` })}</p>}
        </div>
      </header>

      {silent && (
        <Alert variant="crit">
          <AlertDescription className="text-ink">
            {totals === null ? t("cacheStats.never") : t("cacheStats.silent", { time: fmt.time(totals.at) })}
          </AlertDescription>
        </Alert>
      )}

      <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <Card className="flex flex-col gap-1 px-4 py-3.5">
          <span className="text-[13px]">{t("cacheStats.found")}</span>
          <span className="numeric text-[24px] leading-tight font-semibold tracking-tight">
            {share === null ? DASH : fmt.percent(share)}
          </span>
          <Progress value={(share ?? 0) * 100} label={t("cacheStats.found")} />
        </Card>
        <Figure label={t("cacheStats.requests")} value={count(Count.Total)} />
        <Figure label={t("cacheStats.known")} value={count(Count.Known)} />
        <Figure
          label={t("cacheStats.uptime")}
          value={totals === null ? DASH : fmt.duration(totals.counts[Count.Uptime])}
        />
      </div>

      <PaneSection title={t("cacheStats.hour")} className="mb-0 [&>h2]:text-ink">
        <Group className="px-4 pt-4 pb-3">
          <MinuteChart minutes={totals?.minutes ?? []} height={96} className="h-32" />
          <div className="mt-2 flex justify-between text-[13px]">
            <span>{t("cacheStats.hour.start")}</span>
            <span>{t("cacheStats.hour.now")}</span>
          </div>
        </Group>
      </PaneSection>

      <div className="grid gap-6 md:grid-cols-2">
        <Counts title="cacheStats.lookups" rows={lookups} totals={totals} />
        <Counts title="cacheStats.downloads" rows={downloads} totals={totals} />
        <Counts title="cacheStats.registry" rows={registry} totals={totals} />
        <Counts title="cacheStats.mix" rows={mix} totals={totals} />
      </div>
    </main>
  );
}
