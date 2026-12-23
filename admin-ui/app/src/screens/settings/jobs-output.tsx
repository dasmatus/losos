import * as React from "react";

import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { isAbort } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { readJob, type Job } from "./jobs-api";
import { imageName } from "./jobs-parts";
import { said } from "./swarm-parts";

/* What a job wrote, read again every few seconds while it lives. */

enum Refresh {
  Millis = 3000,
}

export function JobOutput({ job, onClose }: { job: Job; onClose: () => void }) {
  const t = useT();
  const titleId = React.useId();
  const [text, setText] = React.useState<string | null>(null);
  const [tick, setTick] = React.useState(0);

  React.useEffect(() => {
    const ctl = new AbortController();
    let timer = 0;
    readJob(job, ctl.signal)
      .then((now) => {
        setText(now.logs ?? "");
        if (now.endedAt === null) timer = window.setTimeout(() => setTick((count) => count + 1), Refresh.Millis);
      })
      .catch((error: unknown) => {
        if (!isAbort(error)) setText(said(error));
      });
    return () => {
      ctl.abort();
      window.clearTimeout(timer);
    };
  }, [job, tick]);

  return (
    <Dialog open onOpenChange={(open) => { if (!open) onClose(); }} labelledBy={titleId}>
      <DialogHeader>
        <DialogTitle id={titleId}>{t("jobs.outputOf", { image: imageName(job.image) })}</DialogTitle>
      </DialogHeader>
      <DialogBody>
        <pre
          data-testid="job-output"
          className="max-h-[50vh] min-h-24 overflow-auto rounded-control bg-sunk p-3 font-mono text-[12.5px] whitespace-pre-wrap text-ink"
        >
          {text === null ? t("jobs.reading") : text === "" ? t("jobs.noOutput") : text}
        </pre>
      </DialogBody>
      <DialogFooter>
        <Button variant="secondary" onClick={onClose}>
          {t("jobs.close")}
        </Button>
      </DialogFooter>
    </Dialog>
  );
}
