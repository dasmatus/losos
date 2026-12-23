import * as React from "react";

import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { isAbort } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { getJobs, startJob, stopJob, type Job, type JobAsk, type JobPlace, type JobsView } from "./jobs-api";
import { JobRow } from "./jobs-parts";
import { JobOutput } from "./jobs-output";
import { StartDialog } from "./jobs-start";
import { Group, GroupCaption, PaneSection, Row, RowText } from "./rows";
import { said } from "./swarm-parts";

/* Settings › Mesh › Jobs: containers that run once, on one of this Swarm's
 * boxes or rented from the mesh, with their state, output and a stop. */

enum Refresh {
  Millis = 5000,
}

export function JobsSection({ locked }: { locked: boolean }) {
  const t = useT();
  const [view, setView] = React.useState<JobsView | null>(null);
  const [starting, setStarting] = React.useState(false);
  const [read, setRead] = React.useState<Job | null>(null);
  const [busy, setBusy] = React.useState<string | null>(null);
  const [tick, setTick] = React.useState(0);

  React.useEffect(() => {
    const ctl = new AbortController();
    getJobs(ctl.signal)
      .then(setView)
      .catch((error: unknown) => {
        if (!isAbort(error)) setView((last) => last ?? { boxes: null, own: [], rules: null, rented: [] });
      });
    const timer = window.setTimeout(() => setTick((count) => count + 1), Refresh.Millis);
    return () => {
      ctl.abort();
      window.clearTimeout(timer);
    };
  }, [tick]);

  const act = async (key: string, call: () => Promise<Job>, failed: string): Promise<boolean> => {
    setBusy(key);
    try {
      await call();
      setTick((count) => count + 1);
      return true;
    } catch (error: unknown) {
      toast.error(failed, said(error), { help: "index" });
      return false;
    } finally {
      setBusy(null);
    }
  };

  if (view === null) return null;
  const jobs = [...view.own, ...view.rented].sort((one, other) => other.createdAt - one.createdAt);
  const nowhere = (view.boxes ?? []).length === 0 && view.rules === null;
  const start = (place: JobPlace, ask: JobAsk) => act("start", () => startJob(place, ask), t("jobs.startFailed"));
  return (
    <PaneSection data-testid="mesh-jobs" title={t("jobs.title")} hint={t("jobs.caption")}>
      <Group>
        <Row>
          <RowText title={t(nowhere ? "jobs.nowhere" : jobs.length === 0 ? "jobs.empty" : "jobs.count")} />
          <Button size="sm" disabled={locked || nowhere || busy !== null} onClick={() => setStarting(true)}>
            {t("jobs.run")}
          </Button>
        </Row>
        {jobs.map((job, index) => (
          <JobRow
            key={job.id}
            job={job}
            boxes={view.boxes ?? []}
            last={index === jobs.length - 1}
            canStop={!locked && busy === null}
            onRead={() => setRead(job)}
            onStop={() => void act(job.id, () => stopJob(job), t("jobs.stopFailed"))}
          />
        ))}
      </Group>
      <GroupCaption>{t("jobs.caption")}</GroupCaption>
      <StartDialog
        open={starting}
        onOpenChange={setStarting}
        view={view}
        pending={busy === "start"}
        onStart={start}
      />
      {read !== null && <JobOutput job={read} onClose={() => setRead(null)} />}
    </PaneSection>
  );
}
