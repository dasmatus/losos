import * as React from "react";

import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { getOwnJobs, getRentedJobs, startJob, stopJob, type Job, type JobAsk, type JobPlace, type OwnJobs, type RentedJobs } from "./jobs-api";
import { partRead, usePartRead } from "./box-read";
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

export const ownJobsRead = partRead<OwnJobs>("own jobs", {
  ask: () => getOwnJobs(),
  refused: (_error, last) => ({ boxes: null, jobs: [], ...last }),
  next: () => Refresh.Millis,
});

export const rentedJobsRead = partRead<RentedJobs>("rented jobs", {
  ask: () => getRentedJobs(),
  refused: (_error, last) => ({ rules: null, jobs: [], ...last }),
  next: () => Refresh.Millis,
});

export function JobsSection({ locked }: { locked: boolean }) {
  const t = useT();
  const { state: own, refresh: askOwn } = usePartRead(ownJobsRead);
  const { state: rented, refresh: askRented } = usePartRead(rentedJobsRead);
  const [starting, setStarting] = React.useState(false);
  const [read, setRead] = React.useState<Job | null>(null);
  const [busy, setBusy] = React.useState<string | null>(null);
  const act = async (key: string, call: () => Promise<Job>, failed: string): Promise<boolean> => {
    setBusy(key);
    try {
      await call();
      askOwn();
      askRented();
      return true;
    } catch (error: unknown) {
      toast.error(failed, said(error), { help: "index" });
      return false;
    } finally {
      setBusy(null);
    }
  };

  if (own === null) return null;
  const view = { boxes: own.boxes, rules: rented?.rules ?? null };
  const jobs = [...(own.jobs ?? []), ...(rented?.jobs ?? [])].sort((one, other) => other.createdAt - one.createdAt);
  const none = (view.boxes ?? []).length === 0 && view.rules === null;
  // The edge may still be about to say that it runs jobs.
  const nowhere = none && rented !== null;
  const start = (place: JobPlace, ask: JobAsk) => act("start", () => startJob(place, ask), t("jobs.startFailed"));
  return (
    <PaneSection data-testid="mesh-jobs" title={t("jobs.title")} hint={t("jobs.caption")}>
      <Group>
        <Row>
          <RowText title={t(nowhere ? "jobs.nowhere" : jobs.length === 0 ? "jobs.empty" : "jobs.count")} />
          <Button size="sm" disabled={locked || none || busy !== null} onClick={() => setStarting(true)}>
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
