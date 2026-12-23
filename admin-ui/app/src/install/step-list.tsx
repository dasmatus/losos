import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Spinner } from "@/components/ui/spinner";
import { Circle, CircleCheck } from "@keyline-icons/react";
import { StepStatus, type WatchStep } from "./types";

export function StepList({ steps }: { steps: WatchStep[] }) {
  const t = useT();
  if (steps.length === 0) return null;
  return (
    <ol aria-label={t("installWatch.steps")} className="flex flex-col gap-2.5">
      {steps.map((step) => {
        const done = step.status === StepStatus.Done;
        const active = step.status === StepStatus.Active;
        const state = done
          ? t("installWatch.step.done")
          : active
            ? t("installWatch.step.active")
            : t("installWatch.step.pending");
        return (
          <li key={step.id} className="flex items-start gap-3">
            <span className="mt-0.5 flex size-5 shrink-0 items-center justify-center">
              {done ? (
                <KeylineIcon
                  icon={CircleCheck}
                  size={18}
                  strokeWidth={1.5}
                  color="currentColor"
                  className="text-ok"
                  aria-hidden="true"
                />
              ) : active ? (
                <Spinner size={16} label={state} />
              ) : (
                <KeylineIcon
                  icon={Circle}
                  size={18}
                  strokeWidth={1.5}
                  color="currentColor"
                  className="text-faint"
                  aria-hidden="true"
                />
              )}
            </span>
            <div className="min-w-0 flex-1">
              <p
                className={cn(
                  "text-[13px] leading-snug font-medium",
                  done ? "text-muted" : active ? "text-ink" : "text-faint",
                )}
              >
                {step.todo}
              </p>
              {active && step.doing !== "" && (
                <p className="mt-0.5 text-[12.5px] leading-snug text-muted">{step.doing}</p>
              )}
            </div>
            {!active && <span className="sr-only">{state}</span>}
          </li>
        );
      })}
    </ol>
  );
}
