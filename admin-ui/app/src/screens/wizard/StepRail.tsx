/* The progress rail: one thin bar per step.
 *
 * Done is a full accent bar, the current step is the same bar at half opacity,
 * and the steps ahead are an empty track. One accent, no second hue — the
 * distinction is fill, exactly as it is everywhere else in this app.
 *
 * The bars are the only thing on screen, but they are not the only thing the
 * rail says: each carries a screen-reader-only label, and the line underneath
 * names the step in numbers and in words. A row of unlabelled rectangles
 * is decoration to a sighted user and nothing at all to anyone else.
 */

import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { STEPS, stepIndex, stepTitle, type StepId } from "./steps";

export function StepRail({ current, steps }: { current: StepId; steps: readonly StepId[] }) {
  const t = useT();
  const active = STEPS.filter((step) => steps.includes(step.id));
  const index = stepIndex(current, steps);

  return (
    <div className="flex flex-col gap-2">
      <ol aria-label={t("wizard.rail.label")} className="flex gap-1.5">
        {active.map((step, position) => (
          <li
            key={step.id}
            aria-current={position === index ? "step" : undefined}
            className="h-1 flex-1 overflow-hidden rounded-full bg-sunk"
          >
            <span
              className={cn(
                "block h-full rounded-full bg-accent",
                "transition-[width,opacity] duration-300 ease-out",
                position < index && "w-full",
                position === index && "w-full opacity-50",
                position > index && "w-0",
              )}
            />
            <span className="sr-only">
              {position < index
                ? t("wizard.rail.done", { step: t(step.rail) })
                : position === index
                  ? t("wizard.rail.current", { step: t(step.rail) })
                  : t(step.rail)}
            </span>
          </li>
        ))}
      </ol>

      <p className="text-[12.5px] leading-snug text-faint">
        <span className="numeric">
          {t("wizard.rail.position", { current: index + 1, total: active.length })}
        </span>
        <span aria-hidden="true"> &middot; </span>
        <span className="text-muted">{stepTitle(current)}</span>
      </p>
    </div>
  );
}
