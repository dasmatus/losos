import { Button } from "@/components/ui/button";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { fmt } from "@/widgets/format";
import type { Job, JobBox } from "./jobs-api";
import { Row, RowText, RowValue } from "./rows";

/* One job in the list: its image, where it runs, how it stands, and the
 * buttons to read its output and stop it. */

export function stateWord(job: Job): MessageKey {
  if (job.outcome === "stopped") return "jobs.state.stopped";
  if (job.outcome === "timedout") return "jobs.state.timedOut";
  if (job.outcome === "expired") return "jobs.state.expired";
  return `jobs.state.${job.state}`;
}

export function toneOf(job: Job): string | undefined {
  if (job.state === "done") return "text-ok";
  if (job.state === "failed") return "text-danger";
  return job.state === "interrupted" ? "text-warn" : undefined;
}

/** The image's name without its registry's default parts and its digest. */
export function imageName(image: string): string {
  const name = image.split("@")[0] ?? image;
  return name.replace(/^docker\.io\/(library\/)?/, "");
}

export function JobRow({
  job,
  boxes,
  last,
  canStop,
  onRead,
  onStop,
}: {
  job: Job;
  boxes: JobBox[];
  last: boolean;
  canStop: boolean;
  onRead: () => void;
  onStop: () => void;
}) {
  const t = useT();
  const box = boxes.find((one) => one.node === job.node)?.name ?? job.node;
  const detail = [
    box ?? t("jobs.onMesh"),
    t("jobs.size", { vcpu: job.vcpu, memory: job.memoryMib }),
    fmt.time(job.createdAt * 1000),
    job.endedAt === null ? job.why : null,
    typeof job.vcpuHoursCharged === "number" ? t("jobs.charged", { hours: job.vcpuHoursCharged }) : null,
  ].filter((part): part is string => part !== null && part !== "");
  return (
    <Row last={last} data-testid="job" data-state={job.state}>
      <RowText title={imageName(job.image)} detail={detail.join(" · ")} />
      <div className="flex shrink-0 items-center gap-2">
        <RowValue className={toneOf(job)}>
          {t(stateWord(job))}
          {job.exitCode !== null && job.exitCode !== 0 ? ` (${job.exitCode})` : ""}
        </RowValue>
        <Button size="sm" variant="secondary" onClick={onRead}>
          {t("jobs.output")}
        </Button>
        {job.endedAt === null && (
          <Button size="sm" variant="destructive" disabled={!canStop} onClick={onStop}>
            {t("jobs.stop")}
          </Button>
        )}
      </div>
    </Row>
  );
}
