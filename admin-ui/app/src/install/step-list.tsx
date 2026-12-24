import { formatBytes } from "@/lib/apps";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Progress } from "@/components/ui/progress";
import { Spinner } from "@/components/ui/spinner";
import { Circle, CircleCheck, CircleX } from "@keyline-icons/react";
import { formatElapsed } from "./elapsed";
import { MeasureUnit, StepStatus, type Measure, type WatchStep } from "./types";

/** How far the running step has come, in its command's own numbers. */
function StepMeasure({ measure, label }: { measure: Measure; label: string }) {
  const t = useT();
  const percent = Math.floor((measure.done * 100) / measure.total);
  return (
    <div className="mt-2 flex flex-col gap-1.5">
      <Progress value={percent} label={label} />
      <p className="text-[12.5px] tabular-nums">
        {measure.unit === MeasureUnit.Bytes
          ? t("installWatch.measure.copied", { done: formatBytes(measure.done), total: formatBytes(measure.total) })
          : t("installWatch.measure.downloaded", { percent })}
      </p>
    </div>
  );
}

function StepIcon({ status, failed }: { status: StepStatus; failed: boolean }) {
  const t = useT();
  if (status === StepStatus.Active && !failed) return <Spinner size={18} label={t("installWatch.step.active")} />;
  const done = status === StepStatus.Done;
  const icon = failed ? CircleX : done ? CircleCheck : Circle;
  const said = failed ? "installWatch.step.failed" : done ? "installWatch.step.done" : "installWatch.step.pending";
  return (
    <>
      <KeylineIcon icon={icon} size={18} strokeWidth={1.5} color="currentColor" className={failed ? "text-crit" : done ? "text-ok" : "text-faint"} aria-hidden="true" />
      <span className="sr-only">{t(said)}</span>
    </>
  );
}

/** The install's steps, each with the time it took; the running one counts
 *  on from the last snapshot by `sinceSnapshot` seconds. */
export function StepList({ steps, measure, sinceSnapshot, failed }: { steps: WatchStep[]; measure: Measure | null; sinceSnapshot: number; failed: boolean }) {
  const t = useT();
  if (steps.length === 0) return null;
  return (
    <ol aria-label={t("installWatch.steps")} className="flex flex-col gap-3.5">
      {steps.map((step) => {
        const active = step.status === StepStatus.Active;
        const running = active && !failed;
        return (
          <li key={step.id} data-step={step.status} className="flex items-start gap-3">
            <span className="flex size-5 shrink-0 items-center justify-center">
              <StepIcon status={step.status} failed={active && failed} />
            </span>
            <div className="min-w-0 flex-1">
              <div className={cn("flex items-baseline justify-between gap-3 text-[14px] leading-5", active && "font-semibold")}>
                <p className="min-w-0">{running ? step.doing : step.todo}</p>
                {step.elapsedSecs !== null && (
                  <span className="shrink-0 tabular-nums">{formatElapsed(step.elapsedSecs + (running ? sinceSnapshot : 0))}</span>
                )}
              </div>
              {running && measure !== null && measure.done < measure.total && <StepMeasure measure={measure} label={step.doing} />}
            </div>
          </li>
        );
      })}
    </ol>
  );
}
